// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of the books in `tests/fixtures/epub/`: `three-chapters.epub` (EPUB 3), `epub-2.epub` (its contents in
//! an NCX, its names of letters HTML's, one of its fonts obfuscated) and `drm.epub`, the first as a shop with DRM has
//! it; and of what a chapter may be made of.

use std::collections::HashSet;
use std::io::{Cursor, Write};

use gasho_gpui::file_text::decode_base64;
use gasho_gpui::markdown::{Block, Inline, List, ListItem, Table};

use super::super::formats::Contents;
use super::chapter::{Flow, flows};
use super::xml::parse;
use super::{BROKEN, Book, DRM, Image, Part, read};

const THREE_CHAPTERS: &[u8] = include_bytes!("../../../../tests/fixtures/epub/three-chapters.epub");
const EPUB_2: &[u8] = include_bytes!("../../../../tests/fixtures/epub/epub-2.epub");
const WITH_DRM: &[u8] = include_bytes!("../../../../tests/fixtures/epub/drm.epub");

#[track_caller]
fn book(bytes: &[u8], chapter: usize) -> Book {
    match read(bytes.to_vec(), chapter) {
        Contents::Book(book) => book,
        other => panic!("{other:?}"),
    }
}

fn refused(why: &str) -> Contents {
    Contents::Refused(why.into())
}

/// The contents of `book`: each entry's words, how deep it is, its chapter and the place in it.
fn contents(book: &Book) -> Vec<(&str, usize, usize, Option<&str>)> {
    (book.toc.iter())
        .map(|entry| (&*entry.label, entry.depth, entry.chapter, entry.anchor.as_deref()))
        .collect()
}

fn text(text: &str) -> Vec<Inline> {
    vec![Inline::Text(text.into())]
}

fn p(words: &str) -> Block {
    Block::Paragraph(text(words))
}

fn h(level: u8, words: &str) -> Block {
    Block::Heading {
        level,
        spans: text(words),
    }
}

/// How wide and high the picture sent for `image` is.
fn sent(image: &Image) -> (u32, u32) {
    let bytes = decode_base64(&image.data).unwrap();
    let picture = image::load_from_memory(&bytes).unwrap();
    (picture.width(), picture.height())
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A book of `chapters`, each a file in the order they are read in, and of `others`, with no contents of its own.
fn book_of(chapters: &[(&str, &[u8])], others: &[(&str, &[u8])]) -> Vec<u8> {
    let items: String = (chapters.iter().enumerate())
        .map(|(i, (name, _))| format!(r#"<item id="c{i}" href="{name}" media-type="application/xhtml+xml"/>"#))
        .collect();
    let spine: String = (0..chapters.len())
        .map(|i| format!(r#"<itemref idref="c{i}"/>"#))
        .collect();
    let package = format!("<package><manifest>{items}</manifest><spine>{spine}</spine></package>");
    let container = br#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
    let mut files: Vec<(&str, &[u8])> = vec![("META-INF/container.xml", container), ("book.opf", package.as_bytes())];
    files.extend(chapters);
    files.extend(others);
    zipped(&files)
}

// Condition 1 of 4rtofl/Gasho.GPUI#728.
#[test]
fn a_book_has_its_title_its_contents_and_the_chapter_asked_for() {
    let first = book(THREE_CHAPTERS, 0);
    assert_eq!((&*first.title, first.chapters), ("三つの章の本", 3));
    assert_eq!(
        contents(&first),
        [
            ("第一章　朝", 0, 0, None),
            ("第二章　昼", 0, 1, None),
            ("午後", 1, 1, Some("afternoon")),
            ("第三章　夜", 0, 2, None),
        ]
    );
    let item = |words: &str| ListItem {
        checked: None,
        blocks: vec![p(words)],
    };
    let list = Block::List(List {
        ordered: false,
        start: 1,
        loose: false,
        items: vec![item("顔を洗う"), item("パンを焼く")],
    });
    assert_eq!(
        first.chapter.parts,
        [
            Part::Text(h(1, "第一章　朝")),
            // The reading of its kanji after them.
            Part::Text(p("　朝（あさ）の光が、部屋に差しこんだ。")),
            Part::Text(list),
        ]
    );

    let second = book(THREE_CHAPTERS, 1);
    assert_eq!(contents(&second), contents(&first));
    assert_eq!(second.chapter.parts[0], Part::Text(h(1, "第二章　昼")));
    // Where an entry of the contents leads to within the chapter.
    let [(anchor, at)] = &second.chapter.anchors[..] else {
        panic!("{:?}", second.chapter.anchors)
    };
    assert_eq!(anchor, "afternoon");
    assert_eq!(second.chapter.parts[*at], Part::Text(h(2, "午後")));

    // The name of its file has a space, which the package writes as %20.
    let third = book(THREE_CHAPTERS, 2);
    let table = Block::Table(Table {
        aligns: vec![None, None],
        head: vec![text("星"), text("色")],
        rows: vec![vec![text("ベガ"), text("白")]],
    });
    assert_eq!(
        third.chapter.parts,
        [
            Part::Text(h(1, "第三章　夜")),
            Part::Text(table),
            Part::Text(Block::Quote(vec![p("おやすみなさい。")])),
        ]
    );
    // One past the last is the last.
    assert_eq!(book(THREE_CHAPTERS, 9).chapter, third.chapter);
}

#[test]
fn a_book_of_epub_2_is_read_as_well() {
    let cover = book(EPUB_2, 0);
    assert_eq!(cover.title, "An Older Book");
    assert_eq!(
        contents(&cover),
        [
            ("Cover", 0, 0, None),
            ("Chapter One", 0, 1, None),
            ("A Section", 1, 1, Some("section")),
        ]
    );
    // An SVG that a cover is laid out by.
    assert!(matches!(
        cover.chapter.parts[..],
        [Part::Picture { image: Some(0), .. }]
    ));
    assert_eq!(sent(&cover.chapter.images[0]), (60, 80));

    let chapter = book(EPUB_2, 1).chapter;
    assert_eq!(chapter.parts[1], Part::Text(p("Cafés & books—all day.")));
    assert_eq!(chapter.anchors, [("section".to_owned(), 2)]);
}

// Condition 2.
#[test]
fn a_picture_is_between_the_paragraphs_it_is_between_in_the_chapter() {
    let chapter = book(THREE_CHAPTERS, 1).chapter;
    assert_eq!(
        chapter.parts[1..4],
        [
            Part::Text(p("窓の外を見た。")),
            Part::Picture {
                alt: "窓の絵".into(),
                image: Some(0),
            },
            Part::Text(p("それから、昼ごはんを食べた。")),
        ]
    );
    let [image] = &chapter.images[..] else {
        panic!("{} images", chapter.images.len())
    };
    assert_eq!((image.width, image.height), (320, 200));
    assert_eq!(sent(image), (320, 200));
}

#[test]
fn a_picture_is_sent_once_and_no_larger_than_it_is_drawn_and_one_that_cannot_be_read_is_said_to_be_missing() {
    let mut wide = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(3200, 40)
        .write_to(&mut wide, image::ImageFormat::Png)
        .unwrap();
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="20"><rect width="30" height="20"/></svg>"#;
    let page = r#"<html><body><img src="wide.png"/><p>a</p><img src="wide.png"/><img src="mark.svg"/>
        <img src="broken.png" alt="broken"/><img src="gone.png" alt="gone"/></body></html>"#;
    let bytes = book_of(
        &[("a.xhtml", page.as_bytes())],
        &[
            ("wide.png", wide.get_ref()),
            ("mark.svg", svg),
            ("broken.png", b"\x89PNG\r\n\x1a\nno"),
        ],
    );
    let chapter = book(&bytes, 0).chapter;
    let pictures: Vec<_> = (chapter.parts.iter())
        .filter_map(|part| match part {
            Part::Picture { alt, image } => Some((&**alt, *image)),
            Part::Text(_) => None,
        })
        .collect();
    assert_eq!(
        pictures,
        [
            ("", Some(0)),
            ("", Some(0)),
            ("", Some(1)),
            ("broken", None),
            ("gone", None),
        ]
    );
    let sizes: Vec<_> = (chapter.images.iter())
        .map(|image| ((image.width, image.height), sent(image)))
        .collect();
    assert_eq!(sizes, [((3200, 40), (1600, 20)), ((30, 20), (60, 40))]);
}

// Condition 4.
#[test]
fn a_book_with_drm_is_refused_for_its_drm() {
    assert_eq!(read(WITH_DRM.to_vec(), 0), refused(DRM));
    assert!(DRM.contains("DRM が付いているので、開けません"), "{DRM}");
}

// Condition 5.
#[test]
fn what_is_no_book_or_a_broken_one_is_refused() {
    let half = &THREE_CHAPTERS[..THREE_CHAPTERS.len() / 2];
    let no_book = zipped(&[("a.txt", b"hello")]);
    let no_chapter = book_of(&[], &[]);
    for bytes in [&b""[..], b"PK\x03\x04", b"hello", half, &no_book, &no_chapter] {
        assert_eq!(read(bytes.to_vec(), 0), refused(BROKEN), "{} bytes", bytes.len());
    }
    // Whatever is broken in it, it is read or refused, and does not take the process down.
    for at in (0..THREE_CHAPTERS.len()).step_by(61) {
        let mut bytes = THREE_CHAPTERS.to_vec();
        bytes[at] ^= 0xff;
        let read = read(bytes, 1);
        assert!(
            matches!(read, Contents::Book(_) | Contents::Refused(_)),
            "at {at}: {read:?}"
        );
    }
}

#[test]
fn a_chapter_that_is_not_there_or_is_cut_says_so_and_the_others_are_read() {
    let bytes = book_of(&[("a.xhtml", b"<p>a</p>"), ("b.xhtml", b"<p>b</p><p <<")], &[]);
    let first = book(&bytes, 0);
    assert_eq!(first.chapter.note, None);
    // A book with no contents of its own has its chapters' numbers.
    assert_eq!(contents(&first), [("章 1", 0, 0, None), ("章 2", 0, 1, None)]);
    let broken = book(&bytes, 1).chapter;
    assert_eq!(broken.parts, [Part::Text(p("b"))]);
    assert!(broken.note.is_some());

    let package = r#"<package><manifest><item id="a" href="gone.xhtml"/></manifest><spine><itemref idref="a"/></spine></package>"#;
    // Nor is there a container, which says where the package is.
    let gone = book(&zipped(&[("book.opf", package.as_bytes())]), 0).chapter;
    assert!(gone.parts.is_empty() && gone.note.is_some());

    let long = format!("<p>{}</p><p>end</p>", "あ".repeat(400_000));
    let cut = book(&book_of(&[("a.xhtml", long.as_bytes())], &[]), 0).chapter;
    assert_eq!(cut.parts.len(), 1);
    assert!(cut.note.is_some());
}

/// What the body `html` of a chapter is read into.
fn read_body(html: &str) -> Vec<Flow> {
    flows(&parse(html.as_bytes()).root, &HashSet::new()).0
}

fn blocks(html: &str) -> Vec<Block> {
    (read_body(html).into_iter())
        .map(|flow| match flow {
            Flow::Block(block) => block,
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn the_text_is_put_together_as_a_browser_does() {
    for (html, read) in [
        // White space is one space, and none at the ends, nor where a line of Japanese is broken.
        (
            "<p> a\n  b <b> c</b> </p>",
            vec![Block::Paragraph(vec![
                Inline::Text("a b ".into()),
                Inline::Strong(text("c")),
            ])],
        ),
        ("<p>吾輩は\n    猫である。</p>", vec![p("吾輩は猫である。")]),
        // The readings of each of its characters are one reading.
        (
            "<p><ruby>漢<rt>かん</rt>字<rt>じ</rt></ruby>の<ruby>点<rt>﹅</rt></ruby></p>",
            vec![p("漢字（かんじ）の点")],
        ),
        ("<p>x<sup>2</sup> H<sub>2</sub>O <sup>*</sup></p>", vec![p("x² H₂O *")]),
        // What is not closed is, by what it is in.
        ("<div><p>a<p>b</div>c", vec![p("a"), p("b"), p("c")]),
        (
            "<p>a<br/>b<br/></p>",
            vec![Block::Paragraph(vec![
                Inline::Text("a".into()),
                Inline::Break,
                Inline::Text("b".into()),
            ])],
        ),
        // An empty line, as novels have between scenes, but no more than one.
        (
            "<p>a</p><p><br/></p><p>　</p><p>b</p>",
            vec![p("a"), p("\u{a0}"), p("b")],
        ),
        (
            "<pre>a\n  b</pre>",
            vec![Block::CodeBlock {
                lang: "text".into(),
                code: "a\n  b".into(),
                open: None,
            }],
        ),
        (
            "<title>t</title><script>s</script><p hidden=\"\">h</p><p>a</p>",
            vec![p("a")],
        ),
        ("<p>a &nope; b & c &#x3042;</p>", vec![p("a &nope; b & c あ")]),
    ] {
        assert_eq!(blocks(html), read, "{html}");
    }
}

#[test]
fn only_a_link_out_of_the_book_is_a_link() {
    let link = Inline::Link {
        label: text("web"),
        url: "https://example.com/".into(),
    };
    assert_eq!(
        blocks(
            r##"<p><a href="https://example.com/">web</a> <a href="b.xhtml#n1">note</a> <a href="file:///etc">f</a></p>"##
        ),
        [Block::Paragraph(vec![link, Inline::Text(" note f".into())])]
    );
}

#[test]
fn a_picture_in_a_list_parts_the_list_whose_numbers_go_on() {
    let list = |start: u32, items: &[&str]| {
        Flow::Block(Block::List(List {
            ordered: true,
            start,
            loose: false,
            items: (items.iter())
                .map(|words| ListItem {
                    checked: None,
                    blocks: vec![p(words)],
                })
                .collect(),
        }))
    };
    let picture = Flow::Picture {
        href: Some("x.png".into()),
        alt: String::new(),
    };
    assert_eq!(
        read_body(r#"<ol start="3"><li>a</li><li>b<img src="x.png"/>after</li><li>c</li></ol>"#),
        [list(3, &["a", "b"]), picture, Flow::Block(p("after")), list(5, &["c"]),]
    );
}

#[test]
fn the_cells_of_a_table_are_under_their_columns() {
    let row = |cells: [&str; 3]| {
        cells
            .map(|cell| if cell.is_empty() { Vec::new() } else { text(cell) })
            .to_vec()
    };
    assert_eq!(
        blocks(
            r#"<table><tr><th colspan="2">a</th><th>b</th></tr><tr><td rowspan="2">1</td><td>2</td><td>3</td></tr>
                <tr><td>4</td></tr></table>"#
        ),
        [Block::Table(Table {
            aligns: vec![None; 3],
            head: row(["a", "", "b"]),
            rows: vec![row(["1", "2", "3"]), row(["", "4", ""])],
        })]
    );
    // One that only lays the page out.
    assert_eq!(
        blocks("<table><tr><td><h2>a</h2><p>b</p></td></tr></table>"),
        [h(2, "a"), p("b")]
    );
}

// A file made to exhaust what reads it.
#[test]
fn elements_nested_without_end_are_read_as_far_as_their_text() {
    for tag in ["div", "ul", "blockquote", "b", "table"] {
        let html = format!("{}deep", format!("<{tag}>").repeat(100_000));
        let read = read_body(&html);
        assert!(format!("{read:?}").contains("deep"), "{tag}");
        assert!(serde_json::to_string(&read.iter().filter_map(block).collect::<Vec<_>>()).is_ok());
    }
}

fn block(flow: &Flow) -> Option<&Block> {
    match flow {
        Flow::Block(block) => Some(block),
        _ => None,
    }
}

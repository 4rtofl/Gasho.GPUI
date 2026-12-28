// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of the books in `tests/fixtures/epub/`: `three-chapters.epub` (EPUB 3), `epub-2.epub` (its contents in
//! an NCX, its names of letters HTML's, one of its fonts obfuscated) and `drm.epub`, the first as a shop with DRM has
//! it; and of what a chapter may be made of.

use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::markdown::{Block, Inline, List, ListItem, Table};

use super::super::formats::Contents;
use super::chapter::{Flow, flows, parted};
use super::drawing::alone;
use super::picture::{in_time, widest};
use super::xml::parse;
use super::{
    BROKEN, BROKEN_CHAPTER, Book, DRM, Files, Image, LONG_CHAPTER, MANY_PICTURES, NO_CHAPTER, PICTURES_WITHIN, Part,
    read, read_chapter,
};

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

fn picture(image: &Image) -> image::RgbImage {
    let bytes = decode_base64(&image.data).unwrap();
    image::load_from_memory(&bytes).unwrap().into_rgb8()
}

/// How wide and high the picture sent for `image` is.
fn sent(image: &Image) -> (u32, u32) {
    picture(image).dimensions()
}

/// A picture all red, as a PNG.
fn red(width: u32, height: u32) -> Vec<u8> {
    let mut png = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(width, height, image::Rgb([255, 0, 0]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

/// The chapter that `page` is, in a book with the files `others`.
fn chapter_of(page: &str, others: &[(&str, &[u8])]) -> super::Chapter {
    book(&book_of(&[("a.xhtml", page.as_bytes())], others), 0).chapter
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
        mark: None,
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
            Part::Text(_) | Part::Rest(_) => None,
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
    let said = i18n::text(DRM);
    assert!(said.contains("DRM が付いているので、開けません"), "{said}");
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
    // A book with no contents of its own has its chapters, which the window names by their numbers.
    assert_eq!(contents(&first), [("", 0, 0, None), ("", 0, 1, None)]);
    let broken = book(&bytes, 1).chapter;
    assert_eq!(broken.parts, [Part::Text(p("b"))]);
    assert_eq!(broken.note.as_deref(), Some(BROKEN_CHAPTER));
    // Of one with nothing before what is broken, there is nothing shown "as far as it could be read".
    let nothing = chapter_of("<p <<", &[]);
    assert_eq!((nothing.parts.len(), nothing.note.as_deref()), (0, Some(NO_CHAPTER)));

    let package = r#"<package><manifest><item id="a" href="gone.xhtml"/></manifest><spine><itemref idref="a"/></spine></package>"#;
    // Nor is there a container, which says where the package is.
    let gone = book(&zipped(&[("book.opf", package.as_bytes())]), 0).chapter;
    assert_eq!((gone.parts.len(), gone.note.as_deref()), (0, Some(NO_CHAPTER)));

    // A novel that is all in one file, and one that is too long for that.
    let long = |letters: usize| format!("<p>{}</p><p>end</p>", "あ".repeat(letters));
    let whole = chapter_of(&long(1_000_000), &[]);
    assert_eq!((whole.parts.len(), whole.note), (2, None));
    let cut = chapter_of(&long(1_500_000), &[]);
    assert_eq!((cut.parts.len(), cut.note.as_deref()), (1, Some(LONG_CHAPTER)));
}

/// What the body `html` of a chapter is read into.
fn read_body(html: &str) -> Vec<Flow> {
    flows(&parse(html.as_bytes()).root, &HashSet::new(), &mut |_| false).0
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
        // Where a word may be hyphenated, which gpui would break it at without a hyphen.
        ("<p>de&#173;vel\u{ad}op</p>", vec![p("develop")]),
        // The readings of each of its characters are one reading.
        (
            "<p><ruby>漢<rt>かん</rt>字<rt>じ</rt></ruby>の<ruby>点<rt>﹅</rt></ruby></p>",
            vec![p("漢字（かんじ）の点")],
        ),
        // But for one without a reading between them.
        (
            "<p><ruby>食<rt>た</rt>べ<rt></rt>物<rt>もの</rt></ruby></p>",
            vec![p("食（た）べ物（もの）")],
        ),
        (
            "<p><ruby>食<rt>た</rt>べ<rt>　</rt>物<rt>もの</rt></ruby></p>",
            vec![p("食（た）べ物（もの）")],
        ),
        (
            "<p><ruby>食<rt>た</rt>べる</ruby><ruby><rb>漢</rb><rt>かん</rt><rb>字</rb><rt>じ</rt></ruby></p>",
            vec![p("食（た）べる漢字（かんじ）")],
        ),
        (
            "<p><ruby>漢字<rt>かんじ</rt> </ruby>の</p>",
            vec![p("漢字（かんじ）の")],
        ),
        ("<p><ruby>漢字 <rt>かんじ</rt></ruby></p>", vec![p("漢字（かんじ）")]),
        ("<p>x<sup>2</sup> H<sub>2</sub>O <sup>*</sup></p>", vec![p("x² H₂O *")]),
        // Not read as one with what it is after: 10a+b, eT.
        (
            "<p>10<sup>a+b</sup> 2<sup>1/2</sup> x<sup>T</sup> a<sub>ij</sub> T<sub>c</sub></p>",
            vec![p("10ᵃ⁺ᵇ 2^(1/2) x^T aᵢⱼ T_c")],
        ),
        // Nor 102.5, or a note as 19901–3.
        (
            "<p>10<sup>2.5</sup> t<sub>0.025</sub> e<sup>−λt</sup> x<sub>αβ</sub> 1990<sup>1–3</sup></p>",
            vec![p("10^(2.5) t_(0.025) e^(−λt) x_(αβ) 1990¹⁻³")],
        ),
        (
            "<p>１０<sup>２</sup> 10<sup>\u{2011}3</sup> 10<sup>2N</sup> x<sub>1c</sub> a<sup>See 12</sup></p>",
            vec![p("１０² 10⁻³ 10^(2N) x_(1c) aSee 12")],
        ),
        // A formula as KaTeX draws it, beside its MathML or without.
        (
            r#"<p><span class="katex"><span class="katex-mathml"><math><mi>y</mi></math></span><span
                class="katex-html" aria-hidden="true">y</span></span>, <span class="katex"><span class="katex-html"
                aria-hidden="true">z</span></span></p>"#,
            vec![p("y, z")],
        ),
        // And as MathJax does.
        (
            r#"<p>a <mjx-container jax="SVG"><svg width="9" height="9"><path d="M0 0H9V9Z"/></svg><mjx-assistive-mml>
                <math><mi>x</mi></math></mjx-assistive-mml></mjx-container> b</p>"#,
            vec![p("a x b")],
        ),
        // And as Wikisource did, with a picture of it.
        (
            r#"<div class="mwe-math-element"><div class="mwe-math-mathml-display" style="display: none;"><math
                display="block"><mi>x</mi></math></div><img src="x.svg" aria-hidden="true" alt="x"/></div>"#,
            vec![p("x")],
        ),
        (
            "<p>1<sup>ère</sup> A<sup>TM</sup> b<sup>注</sup> c<sup>[1,2]</sup></p>",
            vec![p("1ère ATM b注 c[¹,²]")],
        ),
        // The number of a note, which pandoc and others have the styles of the book raise.
        (
            r##"<p>1990<a href="#n" class="footnote-ref" role="doc-noteref">1</a>
                1991<a href="n.xhtml#n" epub:type="noteref">12</a> 1992<a role="doc-noteref"><sup>3</sup></a>
                a<a epub:type="noteref">注一</a> b<a href="#c">4</a></p>"##,
            vec![p("1990¹ 1991¹² 1992³ a注一 b4")],
        ),
        // And InDesign, which says so by the class alone.
        (
            r##"<p>1990<span class="Superscript"><a class="_idFootnoteLink _idGenColorInherit" href="#n">1</a></span>
                1991<a class="_idEndnoteLink" href="#n">2</a></p>"##,
            vec![p("1990¹ 1991²")],
        ),
        // The type of what a link leads to is none of the book's own.
        (
            r##"<p>1990<a type="text/html" epub:type="noteref" href="#n">1</a></p>"##,
            vec![p("1990¹")],
        ),
        // It may have a place in it.
        (
            r##"<p>1990<a epub:type="noteref" href="#n"><a id="r1"/>1</a></p>"##,
            vec![p("1990¹")],
        ),
        // The words that a note is of are no number of it.
        (
            r##"<p>a <a epub:type="noteref" href="#n">tibble</a> b<a epub:type="noteref" href="#n">iv</a></p>"##,
            vec![p("a tibble bⁱᵛ")],
        ),
        // The numbers of the pages of the printed book.
        (
            r#"<p>a<span epub:type="pagebreak">12</span>b<span role="doc-pagebreak">13</span>c</p>"#,
            vec![p("abc")],
        ),
        ("<p><q>a <q>b</q></q> <q>朝だ</q></p>", vec![p("“a ‘b’” 「朝だ」")]),
        // For a reader that does not know what the first is in.
        (
            "<epub:switch><epub:case><p>a</p></epub:case><epub:default><p>b</p></epub:default></epub:switch>",
            vec![p("b")],
        ),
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
            "<pre>a\rb\r\nc</pre>",
            vec![Block::CodeBlock {
                lang: "text".into(),
                code: "a\nb\nc".into(),
                open: None,
            }],
        ),
        // As HTML reads what was written for Windows.
        ("<p>don&#146;t &#x93;x&#148;&#133;</p>", vec![p("don’t “x”…")]),
        // Word's own names for what is in a text are none of HTML's.
        (
            r#"<p>at <st1:address w:st="on">10 Main St</st1:address> then<o:p></o:p></p>"#,
            vec![p("at 10 Main St then")],
        ),
        // Its lines may be boxes.
        (
            "<pre>a<div>b</div><div><span>  c</span>\n</div><div>d</div>e<table><tr><td>1 </td><td>f</td></tr></table></pre>",
            vec![Block::CodeBlock {
                lang: "text".into(),
                code: "a\nb\n  c\nd\ne\n1 f".into(),
                open: None,
            }],
        ),
        (
            "<title>t</title><script>s</script><p hidden=\"\">h</p><p>a</p>",
            vec![p("a")],
        ),
        // Nor is what its own style has not drawn, but for a note, which a reader opens from the text.
        (
            r#"<p>a<a style="color: red; Display:none !important">h</a></p><aside style="display:none">1. b</aside>"#,
            vec![p("a"), p("1. b")],
        ),
        // Tabs, as sphinx-tabs writes them: nothing opens the others here.
        (
            r#"<div role="tablist"><button role="tab">A</button><button role="tab">B</button></div>
                <div role="tabpanel">a</div><div hidden="true" role="tabpanel">b</div>"#,
            vec![p("A"), p("B"), p("a"), p("b")],
        ),
        // Of what is in a code, too, there is what is seen: as sphinx-prompt writes its prompts, and a book its arrows.
        (
            "<pre><style>\nspan:before {\n}\n</style><span>a <math>\n  <mo>←</mo>\n</math> b</span></pre>",
            vec![Block::CodeBlock {
                lang: "text".into(),
                code: "a ← b".into(),
                open: None,
            }],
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
    // Wikisource says of all the links in a note that they lead to one.
    let link = Inline::Link {
        label: text("1865"),
        url: "https://example.com/".into(),
    };
    assert_eq!(
        blocks(r#"<p><a href="https://example.com/" epub:type="noteref">1865</a></p>"#),
        [Block::Paragraph(vec![link])]
    );
    // A place in it does not end it.
    let link = Inline::Link {
        label: text("see here"),
        url: "https://example.com/".into(),
    };
    assert_eq!(
        blocks(r#"<p><a href="https://example.com/">see <a id="p12"/>here</a></p>"#),
        [Block::Paragraph(vec![link])]
    );
    // One above the line, as pandoc writes `^[1](https://example.com/)^`.
    let link = Inline::Link {
        label: text("¹"),
        url: "https://example.com/".into(),
    };
    assert_eq!(
        blocks(
            r##"<p>a<sup><a href="https://example.com/">1</a></sup> b<sup>[<a href="https://example.com/">1</a>,<a
                href="#n">2</a>]</sup></p>"##
        ),
        [Block::Paragraph(vec![
            Inline::Text("a".into()),
            link.clone(),
            Inline::Text(" b[".into()),
            link,
            Inline::Text(",²]".into()),
        ])]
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
                    mark: None,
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
        [
            list(3, &["a", "b"]),
            picture.clone(),
            Flow::Block(p("after")),
            list(5, &["c"]),
        ]
    );
    // An item that begins with one has its number over it, on a line of its own.
    let number = |start: u32| {
        Flow::Block(Block::List(List {
            ordered: true,
            start,
            loose: false,
            items: vec![ListItem {
                checked: None,
                mark: None,
                blocks: vec![p("\u{a0}")],
            }],
        }))
    };
    assert_eq!(
        read_body(
            r#"<ol><li><img src="x.png"/><img src="x.png"/>after</li><li><img src="x.png"/></li><li>c</li></ol>"#
        ),
        [
            number(1),
            picture.clone(),
            picture.clone(),
            Flow::Block(p("after")),
            number(2),
            picture.clone(),
            list(3, &["c"]),
        ]
    );
    // What is between the items, as the number of a page of the printed book, is none of them.
    assert_eq!(
        read_body(r#"<ol><li>a</li><a id="page_12"/><li>b</li><img src="x.png"/><li></li><li>c</li></ol>"#),
        [
            list(1, &["a", "b"]),
            picture,
            Flow::Block(Block::List(List {
                ordered: true,
                start: 3,
                loose: false,
                items: [vec![p("\u{a0}")], vec![p("c")]]
                    .map(|blocks| ListItem {
                        checked: None,
                        mark: None,
                        blocks,
                    })
                    .into(),
            })),
        ]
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
    // Some say that a cell is over more columns than there are.
    assert_eq!(
        blocks(r#"<table><tr><th colspan="10">a</th></tr><tr><td>1</td><td>2</td><td>3</td></tr></table>"#),
        [Block::Table(Table {
            aligns: vec![None; 3],
            head: row(["a", "", ""]),
            rows: vec![row(["1", "2", "3"])],
        })]
    );
    // One that only lays the page out.
    assert_eq!(
        blocks("<table><tr><td><h2>a</h2><p>b</p></td></tr></table>"),
        [h(2, "a"), p("b")]
    );
    // What is right of the last column there may be is in that one.
    let cells: String = (0..102).map(|i| format!("<td>{i}</td>")).collect();
    let wide = blocks(&format!("<table><tr>{cells}</tr></table>"));
    let [Block::Table(table)] = &wide[..] else {
        panic!("{wide:?}")
    };
    let words = |i: usize| Inline::Text(i.to_string());
    assert_eq!((table.head.len(), table.rows[0].len()), (100, 100));
    assert_eq!(
        table.rows[0][99],
        [words(99), Inline::Break, words(100), Inline::Break, words(101)]
    );
}

#[test]
fn a_table_has_a_heading_where_the_book_says_so() {
    let row = |cells: [&str; 2]| cells.map(text).to_vec();
    let table = |head: Vec<Vec<Inline>>| {
        [Block::Table(Table {
            aligns: vec![None; 2],
            head,
            rows: vec![row(["a", "1"]), row(["b", "2"])],
        })]
    };
    let rows = "<tr><td>a</td><td>1</td></tr><tr><td>b</td><td>2</td></tr>";
    let none = vec![Vec::new(); 2];
    assert_eq!(blocks(&format!("<table>{rows}</table>")), table(none.clone()));
    let head = "<tr><th>h</th><th>i</th></tr>";
    assert_eq!(blocks(&format!("<table>{head}{rows}</table>")), table(row(["h", "i"])));
    // There may be nothing over the headings of the rows, or beside one of them.
    for corner in ["", "&#160;"] {
        let read = blocks(&format!("<table><tr><td>{corner}</td><th>i</th></tr>{rows}</table>"));
        let [Block::Table(cornered)] = &read[..] else {
            panic!("{read:?}")
        };
        assert_eq!(cornered.head.get(1), Some(&text("i")));
        assert_eq!(cornered.rows.len(), 2);
    }
    assert_eq!(
        blocks(&format!("<table><tr><th>h</th><td></td></tr>{rows}</table>")),
        [Block::Table(Table {
            aligns: vec![None; 2],
            head: none.clone(),
            rows: vec![vec![text("h"), Vec::new()], row(["a", "1"]), row(["b", "2"])],
        })]
    );
    // The lines between the rows, as TeX4ht writes them; and nothing.
    let line = r#"<tr class="hline"><td><hr/></td><td><hr/></td></tr>"#;
    let ruled = rows.replace("</tr><tr>", &format!("</tr>{line}<tr>"));
    assert_eq!(blocks(&format!("<table>{line}{ruled}{line}</table>")), table(none));
    for cell in ["", "&#160;"] {
        let empty = format!("<tr><td>{cell}</td><td>{cell}</td></tr>");
        assert_eq!(
            blocks(&format!("<table>{empty}{head}{rows}</table>")),
            table(row(["h", "i"]))
        );
        assert!(blocks(&format!("<table>{empty}</table>")).is_empty());
    }
}

// A file made to exhaust what reads it.
#[test]
fn elements_nested_without_end_are_read_as_far_as_their_text() {
    for tag in ["div", "ul", "blockquote", "b", "table", "svg", "math", "q"] {
        let html = format!("{}deep", format!("<{tag}>").repeat(100_000));
        let read = read(book_of(&[("a.xhtml", html.as_bytes())], &[]), 0);
        let answer = serde_json::to_string(&read).unwrap();
        assert!(answer.contains("deep") || matches!(tag, "svg" | "math"), "{tag}");
        // The app reads the answer only so deep.
        assert_eq!(serde_json::from_str::<Contents>(&answer).unwrap(), read, "{tag}");
    }
}

#[test]
fn a_formula_is_on_a_line_that_says_the_same() {
    for (math, line) in [
        ("<mfrac><mn>1</mn><mn>2</mn></mfrac>", "1/2"),
        (
            "<mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac>",
            "(a + b)/(2a)",
        ),
        (
            "<msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mn>10</mn><mrow><mi>a</mi><mo>+</mo><mi>Q</mi></mrow></msup>",
            "x² + 10^(a+Q)",
        ),
        (
            "<mi>x</mi><mo>=</mo><mo>-</mo><msqrt><msup><mi>b</mi><mn>2</mn></msup><mo>-</mo><mi>c</mi></msqrt>",
            "x = -√(b² - c)",
        ),
        ("<mroot><mi>x</mi><mn>3</mn></mroot>", "³√x"),
        (
            "<munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><msub><mi>a</mi><mi>i</mi></msub>",
            "∑ᵢ₌₁ⁿaᵢ",
        ),
        (
            "<mi>sin</mi><mo>\u{2061}</mo><mi>x</mi><mi>f</mi><mo>\u{2061}</mo><mfenced><mi>x</mi><mi>y</mi></mfenced>",
            "sin xf(x, y)",
        ),
        ("<mover><mi>x</mi><mo>¯</mo></mover>", "x\u{304}"),
        // As pandoc writes `\hat`.
        (r#"<mover><mi>β</mi><mo accent="true">&#x302;</mo></mover>"#, "β\u{302}"),
        // And KaTeX `\check`.
        (r#"<mover accent="true"><mi>x</mi><mo>ˇ</mo></mover>"#, "x\u{30c}"),
        (
            "<msup><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mn>2</mn></msup>",
            "(a + b)²",
        ),
        (
            "<mmultiscripts><mi>U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts>",
            "₉₂²³⁵U",
        ),
        // 2 and a third, half of x, and z times the root of x.
        ("<mn>2</mn><mfrac><mn>1</mn><mn>3</mn></mfrac>", "2 1/3"),
        (
            "<mstyle><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mo>\u{2062}</mo><mi>x</mi>",
            "(1/2)x",
        ),
        (
            "<mi>y</mi><mo>=</mo><msqrt><mi>x</mi></msqrt><mi>z</mi><mo>+</mo><mfrac><mi>a</mi><mi>b</mi></mfrac>",
            "y = (√x)z + a/b",
        ),
        // n over k, with no line between them.
        (
            r#"<mrow><mo>(</mo><mfrac linethickness="0"><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></mrow>"#,
            "(n; k)",
        ),
        // Over a thin line.
        (r#"<mfrac linethickness="0.5pt"><mn>1</mn><mn>2</mn></mfrac>"#, "1/2"),
        // Names among letters, which a book has upright.
        (
            "<mi>i</mi><mi>sin</mi><mo>(</mo><mi>θ</mi><mo>)</mo><mo>+</mo><mi>r</mi><mi>cos</mi><mn>2</mn>",
            "i sin(θ) + r cos 2",
        ),
        // Equations under each other: the cells of a row are apart, but for those of an equation.
        (
            "<mtable><mtr><mtd><mi>x</mi></mtd><mtd><mo>=</mo><mo>-</mo><mn>1</mn></mtd><mtd/><mtd><mi>A</mi></mtd></mtr>
                <mtr><mtd/><mtd><mo>=</mo></mtd><mtd><mi>y</mi><mo>,</mo></mtd></mtr>
                <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr></mtable>",
            "x = -1\u{2003}A; = y, y = 1",
        ),
        (
            "<mi>f</mi><mo>=</mo><mo>{</mo><mtable><mtr><mtd><mi>x</mi></mtd><mtd><mi>x</mi><mo>≥</mo><mn>0</mn></mtd></mtr>
                <mtr><mtd><mo>-</mo><mi>x</mi></mtd><mtd><mtext>otherwise</mtext></mtd></mtr></mtable>",
            "f = {x\u{2003}x ≥ 0; -x\u{2003}otherwise",
        ),
        (
            r#"<mfenced open="[" close="]"><mrow><mtable><mtr><mtd><mn>1</mn></mtd><mtd/></mtr>
                <mtr><mtd><mn>3</mn></mtd><mtd><mo>-</mo><mn>4</mn></mtd></mtr></mtable></mrow></mfenced>"#,
            "[1, ; 3, -4]",
        ),
        // Not its TeX as well.
        (
            r#"<semantics><mi>y</mi><annotation encoding="application/x-tex">y_0</annotation></semantics>"#,
            "y",
        ),
    ] {
        assert_eq!(blocks(&format!("<p><math>{math}</math></p>")), [p(line)], "{math}");
    }
    // What stands in rows is in the TeX the book has of it, or else in rows by signs.
    let matrix = "<mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>)</mo></mrow>";
    assert_eq!(blocks(&format!("<math>{matrix}</math>")), [p("(1, 2; 3, 4)")]);
    let tex = format!(
        r#"a<math display="block"><semantics>{matrix}<annotation encoding="application/x-tex">\pmatrix{{1}}</annotation></semantics></math>b"#
    );
    let source = Block::Paragraph(vec![Inline::Code(r"\pmatrix{1}".into())]);
    assert_eq!(blocks(&tex), [p("a"), source.clone(), p("b")]);
    // So is what it is called; but not where that is to be read aloud, or says nothing of it.
    let called = |name: &str| blocks(&format!(r#"<math alttext="{name}">{matrix}</math>"#));
    assert_eq!(called(r"\pmatrix{1}"), [source]);
    assert_eq!(called("Alternative text not available"), [p("(1, 2; 3, 4)")]);
}

#[test]
fn a_page_in_no_unicode_is_read_as_it_says_it_is_in() {
    let encoded = |head: &str, encoding: &'static encoding_rs::Encoding, words: &str| {
        encoding.encode(&format!("{head}<p>{words}</p>")).0.into_owned()
    };
    let utf_16 =
        |bytes: fn(u16) -> [u8; 2]| -> Vec<u8> { "\u{feff}<p>吾輩</p>".encode_utf16().flat_map(bytes).collect() };
    for (page, words) in [
        (
            encoded(
                r#"<?xml version="1.0" encoding="Shift_JIS"?>"#,
                encoding_rs::SHIFT_JIS,
                "吾輩",
            ),
            "吾輩",
        ),
        (
            encoded("<?xml version='1.0' encoding='EUC-JP' ?>", encoding_rs::EUC_JP, "吾輩"),
            "吾輩",
        ),
        (
            encoded(
                r#"<meta http-equiv="Content-Type" content="text/html; charset=windows-1252"/>"#,
                encoding_rs::WINDOWS_1252,
                "“café”",
            ),
            "“café”",
        ),
        // It says what it was before it was put in a book.
        (
            r#"<?xml version="1.0" encoding="Shift_JIS"?><p>吾輩</p>"#.into(),
            "吾輩",
        ),
        (utf_16(u16::to_be_bytes), "吾輩"),
        (utf_16(u16::to_le_bytes), "吾輩"),
    ] {
        let chapter = book(&book_of(&[("a.xhtml", &page)], &[]), 0).chapter;
        assert_eq!(chapter.parts, [Part::Text(p(words))]);
    }
}

// A letter that the fonts do not have, as many Japanese books have them.
#[test]
fn a_small_picture_in_a_text_is_what_it_stands_for() {
    let (letter, large) = (red(24, 24), red(200, 200));
    let others: [(&str, &[u8]); 2] = [("letter.png", &letter), ("large.png", &large)];
    let read = |page| chapter_of(page, &others).parts;
    let picture = |alt: &str| Part::Picture {
        alt: alt.into(),
        image: Some(0),
    };
    assert_eq!(
        read(r#"<p>森<img src="letter.png" alt="鷗"/>外</p><p><img src="letter.png" alt="鷗"/>が飛ぶ</p>"#),
        [Part::Text(p("森鷗外")), Part::Text(p("鷗が飛ぶ"))]
    );
    assert_eq!(
        read(r#"<p>森<span class="gaiji"><img src="large.png" alt="鷗"/></span>外</p>"#),
        [Part::Text(p("森鷗外"))]
    );
    // Nothing says what it is; it is no letter; it is a picture of its own; or too large for a letter.
    assert_eq!(
        read(r#"<p>a<img src="letter.png"/>b</p>"#),
        [Part::Text(p("a")), picture(""), Part::Text(p("b"))]
    );
    assert_eq!(
        read(r#"<p><img src="letter.png" alt="image"/>を押す</p>"#),
        [picture("image"), Part::Text(p("を押す"))]
    );
    assert_eq!(read(r#"<p><img src="letter.png" alt="印"/></p>"#), [picture("印")]);
    assert_eq!(
        read(r#"<p>a<img src="large.png" alt="map"/></p>"#),
        [Part::Text(p("a")), picture("map")]
    );
}

// Books on programming number the lines that they speak of by small pictures.
#[test]
fn a_picture_in_code_is_its_name_or_between_the_lines_around_it() {
    let (small, large) = (red(12, 12), red(200, 200));
    let page = r#"<pre>a; <a class="co"><img src="1.png" alt="1"/></a>
b<img src="large.png" alt="map"/>
c</pre>"#;
    let code = |code: &str| {
        Part::Text(Block::CodeBlock {
            lang: "text".into(),
            code: code.into(),
            open: None,
        })
    };
    let map = Part::Picture {
        alt: "map".into(),
        image: Some(0),
    };
    assert_eq!(
        chapter_of(page, &[("1.png", &small), ("large.png", &large)]).parts,
        [code("a; (1)\nb"), map, code("c")]
    );
}

#[test]
fn a_picture_above_the_line_is_shown_too() {
    let picture = Flow::Picture {
        href: Some("x.png".into()),
        alt: String::new(),
    };
    let link = |label: &str| Inline::Link {
        label: text(label),
        url: "https://example.com/".into(),
    };
    for (html, before) in [
        (r#"<p>a<sup>2<img src="x.png"/></sup></p>"#, p("a²")),
        (
            r#"<p><sup><a href="https://example.com/">1</a><img src="x.png"/></sup></p>"#,
            Block::Paragraph(vec![link("¹")]),
        ),
    ] {
        assert_eq!(read_body(html), [Flow::Block(before), picture.clone()]);
    }
}

#[test]
fn a_picture_in_a_table_is_where_its_row_is() {
    let picture = |href: &str| Flow::Picture {
        href: Some(href.into()),
        alt: String::new(),
    };
    let table = |rows: &[[&str; 2]]| {
        Flow::Block(Block::Table(Table {
            aligns: vec![None; 2],
            head: vec![text("名"), text("絵")],
            rows: rows.iter().map(|row| row.map(text).to_vec()).collect(),
        }))
    };
    let head = "<tr><th>名</th><th>絵</th></tr>";
    let plain = |n: u8| format!("<tr><td>{n}</td><td>無</td></tr>");
    let drawn = |n: u8| format!(r#"<tr><td>{n}</td><td><img src="{n}.png"/></td></tr>"#);
    let (one, two, three, four) = (plain(1), drawn(2), drawn(3), plain(4));
    assert_eq!(
        read_body(&format!("<table>{head}{one}{two}{three}{four}</table>")),
        [
            table(&[["1", "無"]]),
            Flow::Block(p("2")),
            picture("2.png"),
            Flow::Block(p("3")),
            picture("3.png"),
            table(&[["4", "無"]]),
        ]
    );
    // Pictures side by side, with what they are called under them.
    assert_eq!(
        read_body(&format!(
            r#"<table><tr><td><img src="a.png"/></td><td><img src="b.png"/></td></tr>{head}</table>"#
        )),
        [picture("a.png"), picture("b.png"), table(&[])]
    );
    // One that is not seen parts nothing, as those of the modules Sphinx lists.
    assert_eq!(
        blocks(
            r#"<table><tr><td><img src="minus.png" style="display: none" alt="-"/></td><td>json</td><td>読む</td></tr></table>"#
        ),
        [Block::Table(Table {
            aligns: vec![None; 3],
            head: vec![Vec::new(); 3],
            rows: vec![vec![Vec::new(), text("json"), text("読む")]],
        })]
    );
    // What is under them is no heading.
    let read = read_body(&format!("<table>{two}{four}</table>"));
    let Some(Flow::Block(Block::Table(under))) = read.last() else {
        panic!("{read:?}")
    };
    assert_eq!(under.rows, [vec![text("4"), text("無")]]);
}

#[test]
fn the_foot_of_a_table_is_under_its_body_wherever_it_is_written() {
    let row = |cell: &str| format!("<tr><td>{cell}</td><td>x</td></tr>");
    let html = format!(
        "<table><thead>{}</thead><tfoot>{}</tfoot><tbody>{}</tbody></table>",
        row("head"),
        row("foot"),
        row("body")
    );
    let line = |cell: &str| vec![text(cell), text("x")];
    assert_eq!(
        blocks(&html),
        [Block::Table(Table {
            aligns: vec![None; 2],
            head: line("head"),
            rows: vec![line("body"), line("foot")],
        })]
    );
}

#[test]
fn the_items_of_a_list_have_the_numbers_the_book_gives_them() {
    let list = |ordered: bool, items: Vec<Vec<Block>>| {
        Block::List(List {
            ordered,
            start: 1,
            loose: false,
            items: (items.into_iter())
                .map(|blocks| ListItem {
                    checked: None,
                    mark: None,
                    blocks,
                })
                .collect(),
        })
    };
    // A list right in a list is no item of it.
    assert_eq!(
        blocks("<ol><li>a</li><ol><li>b</li></ol><li>c</li></ol>"),
        [list(
            true,
            vec![vec![p("a"), list(true, vec![vec![p("b")]])], vec![p("c")]]
        )]
    );
    let from = |start: u32, item: &str| {
        let Block::List(numbered) = list(true, vec![vec![p(item)]]) else {
            unreachable!()
        };
        Block::List(List { start, ..numbered })
    };
    assert_eq!(
        blocks(r#"<ol><li>a</li><li value="5">b</li><li value="9">c</li></ol>"#),
        [from(1, "a"), from(5, "b"), from(9, "c")]
    );
    // Those of the app only go up.
    assert_eq!(
        blocks(r#"<ol reversed=""><li>a</li><li>b</li><li value="9">c</li><li>d</li></ol>"#),
        [from(4, "a"), from(3, "b"), from(9, "c"), from(8, "d")]
    );
    // The app's lists have no letters, which the text around them may speak of.
    let lettered = |start: u32, items: &[[&str; 2]]| {
        let item = |words: &[&str; 2]| ListItem {
            checked: None,
            mark: None,
            blocks: vec![Block::Paragraph(words.map(|words| Inline::Text(words.into())).into())],
        };
        Block::List(List {
            ordered: false,
            start,
            loose: false,
            items: items.iter().map(item).collect(),
        })
    };
    assert_eq!(
        blocks(r#"<ol type="A"><li>x</li><li>y</li></ol><p>a</p><ol type="i" start="4"><li>z</li></ol>"#),
        [
            lettered(1, &[["A. ", "x"], ["B. ", "y"]]),
            p("a"),
            lettered(4, &[["iv. ", "z"]])
        ]
    );
    assert_eq!(
        blocks(r#"<ol epub:type="list" type="a"><li>x</li></ol>"#),
        [lettered(1, &[["a. ", "x"]])]
    );
    // One that is hidden is none, and has no number.
    assert_eq!(
        blocks(r#"<ol><li>a</li><li hidden="">b</li><li>c</li></ol>"#),
        [list(true, vec![vec![p("a")], vec![p("c")]])]
    );
    // The lines of a table of contents have their numbers in them.
    assert_eq!(
        blocks(r#"<nav><ol><li><a href="b.xhtml">1. b</a></li></ol></nav>"#),
        [list(false, vec![vec![p("1. b")]])]
    );
}

#[test]
fn the_tasks_of_a_list_are_said_to_be_done_or_not() {
    let item = |checked, blocks| ListItem {
        checked,
        mark: None,
        blocks,
    };
    let list = |items| {
        Block::List(List {
            ordered: false,
            start: 1,
            loose: false,
            items,
        })
    };
    // As pandoc writes them, and as GitHub does.
    assert_eq!(
        blocks(
            r#"<ul><li><label><input type="checkbox" checked=""/>a</label></li><ul><li>b</li></ul>
                <li><input type="checkbox"/> c</li><li>d <input type="checkbox"/></li></ul>"#
        ),
        [list(vec![
            item(Some(true), vec![p("a"), list(vec![item(None, vec![p("b")])])]),
            item(Some(false), vec![p("c")]),
            item(None, vec![p("d")]),
        ])]
    );
}

// The window's thread lays out each part in view.
#[test]
fn a_long_paragraph_or_list_is_in_parts() {
    let lines: Vec<String> = (0..100).map(|i| format!("{i}")).collect();
    let chapter = chapter_of(&format!("<p>{}</p><p>end</p>", lines.join("<br/>")), &[]);
    let [
        Part::Text(first),
        Part::Rest(second),
        Part::Rest(third),
        Part::Text(end),
    ] = &chapter.parts[..]
    else {
        panic!("{:?}", chapter.parts)
    };
    let mut read = Vec::new();
    for part in [first, second, third] {
        let Block::Paragraph(spans) = part else {
            panic!("{part:?}")
        };
        read.extend(spans.iter().filter_map(|span| match span {
            Inline::Text(text) => Some(text.clone()),
            _ => None,
        }));
    }
    assert_eq!(read, lines);
    assert_eq!(*end, p("end"));

    let item = |i: usize| ListItem {
        checked: None,
        mark: None,
        blocks: vec![p(&i.to_string())],
    };
    let list = |start: u32, items: std::ops::Range<usize>| {
        Block::List(List {
            ordered: true,
            start,
            loose: false,
            items: items.map(item).collect(),
        })
    };
    assert_eq!(
        parted(list(5, 0..90)),
        [list(5, 0..40), list(45, 40..80), list(85, 80..90)]
    );
    assert_eq!(parted(list(1, 0..40)), [list(1, 0..40)]);
    // A chapter that is a quotation, for its margins.
    let quote = |blocks: std::ops::Range<usize>| Block::Quote(blocks.map(|i| p(&i.to_string())).collect());
    assert_eq!(parted(quote(0..50)), [quote(0..40), quote(40..50)]);
}

// What draws an SVG opens the files it leads to.
#[test]
fn a_drawing_has_the_pictures_of_the_book_and_no_file_of_this_computer() {
    let own = std::env::temp_dir().join(format!("gasho-epub-test-{}.png", std::process::id()));
    std::fs::write(&own, red(20, 20)).unwrap();
    let path = own.to_str().unwrap();
    let svg = |image: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="40" height="20">{image}<rect x="20" width="20" height="20" fill="blue"/></svg>"#
        )
    };
    let image = |href: &str| svg(&format!(r#"<image xlink:href="{href}" width="20" height="20"/>"#));
    let inner = image(path);
    let nested = format!(
        "data:image/svg+xml,{}",
        inner.replace('%', "%25").replace('"', "&quot;").replace('<', "&lt;")
    );
    let entity = format!(
        r#"<!DOCTYPE svg [<!ENTITY f '<image href="{path}" width="20" height="20"/>'><!ENTITY g "{path}">]>{}"#,
        svg(r#"&f;<image href="&g;" width="20" height="20"/>"#)
    );
    let red_one = red(20, 20);
    let colors = |file: &str| {
        let page = r#"<img src="images/a.svg"/>"#;
        let chapter = chapter_of(page, &[("images/a.svg", file.as_bytes()), ("images/b.png", &red_one)]);
        let drawn = picture(chapter.images.first().unwrap_or_else(|| panic!("{file} is not drawn")));
        assert_eq!(drawn.dimensions(), (80, 40));
        // As a JPEG has them, about.
        [20, 60].map(|x| drawn.get_pixel(x, 20).0.map(|color| color > 127))
    };
    const WHITE: [bool; 3] = [true; 3];
    const RED: [bool; 3] = [true, false, false];
    const BLUE: [bool; 3] = [false, false, true];
    assert_eq!(colors(&image("b.png")), [RED, BLUE], "the book's own");
    for file in [image(path), image(&format!("file://{path}")), image(&nested), entity] {
        assert_eq!(colors(&file), [WHITE, BLUE], "{file}");
    }
    std::fs::remove_file(own).unwrap();
}

#[test]
fn a_drawing_in_a_page_is_drawn_and_an_object_is_what_it_leads_to() {
    // Its prefix is said by the page alone.
    let page = r##"<html xmlns:xlink="http://www.w3.org/1999/xlink"><body><p>a</p>
        <svg viewBox="0 0 40 20" width="40" height="20"><title>図&nbsp;1</title><defs><linearGradient id="g">
        <stop stop-color="red"/></linearGradient></defs><rect width="40" height="20" fill="url(#g)"/>
        <image xlink:href="b.png" width="1" height="1"/></svg>
        <svg><defs><path id="p" d="M0 0"/></defs></svg>
        <object data="c.svg" type="image/svg+xml">c</object><object data="d.mp4"><p>no film</p></object>
        <embed src="c.svg" type="image/svg+xml"/></body></html>"##;
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10"/></svg>"#;
    let chapter = chapter_of(page, &[("b.png", &red(1, 1)), ("c.svg", svg)]);
    let picture_of = |alt: &str, image: usize| Part::Picture {
        alt: alt.into(),
        image: Some(image),
    };
    assert_eq!(
        chapter.parts,
        [
            Part::Text(p("a")),
            picture_of("図\u{a0}1", 0),
            picture_of("c", 1),
            Part::Text(p("no film")),
            picture_of("", 1),
        ]
    );
    let drawn = picture(&chapter.images[0]);
    assert_eq!(drawn.dimensions(), (80, 40));
    assert_eq!(drawn.get_pixel(40, 20).0.map(|color| color > 127), [true, false, false]);
    // Whatever the page calls them.
    let page = r#"<html xmlns:s="http://www.w3.org/2000/svg" xmlns:x="http://www.w3.org/1999/xlink"><s:svg width="40"
        height="20" xml:space="preserve"><s:rect width="1" height="1"/><s:image x:type="simple" x:href="b.png"
        width="40" height="20"/></s:svg></html>"#;
    let chapter = chapter_of(page, &[("b.png", &red(40, 20))]);
    let drawn = picture(chapter.images.first().expect("it is drawn"));
    assert_eq!(drawn.get_pixel(40, 20).0.map(|color| color > 127), [true, false, false]);
}

// What draws an SVG leaves out the HTML in it, which has the words of a diagram as Mermaid writes it.
#[test]
fn the_words_in_the_boxes_of_a_drawing_are_drawn() {
    let svg = |label: &str| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="80"><path d="M0 0H120V80H0Z" fill="white"/><g transform="translate(10,10)">{label}</g></svg>"#
        )
    };
    let label_in = |width: &str, height: &str, html: &str| {
        svg(&format!(
            r#"<foreignObject width="{width}" height="{height}"><div xmlns="http://www.w3.org/1999/xhtml">{html}</div></foreignObject>"#
        ))
    };
    let label = |html: &str| label_in("100", "60", html);
    let words = |svg: &str| {
        let alone = alone(svg, &mut |_| None);
        let parts: Vec<String> = (alone.split("<text ").skip(1))
            .map(|text| {
                let (start, rest) = text.split_once('>').unwrap();
                let (words, _) = rest.split_once("</text>").unwrap();
                format!("{start}: {words}")
            })
            .collect();
        assert!(!alone.contains("<div"), "{alone}");
        parts
    };
    let at = |y: &str, words: &str| format!(r#"x="50" y="{y}" dy="0.35em" text-anchor="middle": {words}"#);
    assert_eq!(words(&label("<span><p>a &lt; b</p></span>")), [at("30", "a &lt; b")]);
    assert_eq!(words(&label("<p>a<br/>b</p>")), [at("18", "a"), at("42", "b")]);
    // As wide as its box: six letters of 16px there.
    assert_eq!(
        words(&label("一二三四五六七八")),
        [at("18", "一二三四五六"), at("42", "七八")]
    );
    assert!(words(&label(" ")).is_empty());
    // On no more lines than its box is high, which is as wide as the words are in its font; nor for how it is written.
    assert_eq!(
        words(&label_in("76", "24", "<p>\n    Start\n    state\n</p>")),
        [r#"x="38" y="12" dy="0.35em" text-anchor="middle": Start state"#]
    );
    assert_eq!(
        words(&label_in("100", "48", "illi till lilt illi till lilt")),
        [at("12", "illi till lilt"), at("36", "illi till lilt")]
    );
    // What a drawing has for those that do not know HTML is drawn already.
    let other = r#"<switch><foreignObject width="9" height="9"><p>a</p></foreignObject><text x="1">a</text></switch>"#;
    assert_eq!(words(&svg(other)), [r#"x="1": a"#]);

    // Also where there is nothing else.
    let page = r#"<svg width="100" height="60"><foreignObject width="100" height="60"><p>a</p></foreignObject></svg>"#;
    assert_eq!(chapter_of(page, &[]).images.len(), 1);
}

// draw.io ends its drawings with words for what does not know HTML, and has others for the HTML in them.
#[test]
fn a_drawing_does_not_say_that_it_cannot_be_drawn() {
    const HTML: &str = r#"requiredFeatures="http://www.w3.org/TR/SVG11/feature#Extensibility""#;
    let is_red = |first: String| {
        let page = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="white"/>
            <switch>{first}<a><rect width="40" height="20" fill="red"/></a></switch></svg>"#
        );
        let chapter = chapter_of(&page, &[]);
        let drawn = picture(chapter.images.first().expect("it is drawn"));
        drawn.get_pixel(40, 20).0.map(|color| color > 127) == [true, false, false]
    };
    assert!(!is_red(format!("<g {HTML}/>")));
    assert!(is_red(format!(
        r#"<foreignObject width="100%" height="100%" {HTML}><p>a</p></foreignObject>"#
    )));
}

#[test]
fn a_file_is_found_by_the_names_that_books_write() {
    let picture = red(50, 50);
    let data = format!(
        "data:image/png;base64,{}",
        gasho_gpui::attachment::base64_encode(&picture)
    );
    // 「が」 as macOS has it in the names of files.
    let others: [(&str, &[u8]); 2] = [("か\u{3099}.png", &picture), ("a%20b.png", &picture)];
    for href in ["が.png", "%E3%81%8C.png", "a%20b.png", &data] {
        let chapter = chapter_of(&format!(r#"<img src="{href}"/>"#), &others);
        assert_eq!(chapter.images.len(), 1, "{href}");
    }
}

#[test]
fn the_contents_are_those_of_epub_2_where_those_of_epub_3_lead_nowhere() {
    let package = r#"<package><manifest><item id="a" href="a.xhtml"/><item id="b" href="b.xhtml"/>
        <item id="nav" href="nav.xhtml" properties="nav"/><item id="ncx" href="toc.ncx"/></manifest>
        <spine toc="ncx"><itemref idref="a"/><itemref idref="b"/></spine></package>"#;
    let ncx = r#"<ncx><navMap><navPoint><navLabel><text>From the NCX</text></navLabel><content src="b.xhtml"/></navPoint>
        </navMap></ncx>"#;
    let contents_of = |nav: &str| {
        let bytes = zipped(&[
            ("book.opf", package.as_bytes()),
            ("nav.xhtml", nav.as_bytes()),
            ("toc.ncx", ncx.as_bytes()),
            ("a.xhtml", b"<p>a</p>"),
            ("b.xhtml", b"<p>b</p>"),
        ]);
        let book = book(&bytes, 0);
        let contents = contents(&book).into_iter();
        contents
            .map(|(label, depth, chapter, _)| (label.to_owned(), depth, chapter))
            .collect::<Vec<_>>()
    };
    let nowhere = r#"<nav epub:type="toc"><ol><li><a href="gone.xhtml">x</a></li></ol></nav>"#;
    assert_eq!(contents_of(nowhere), [("From the NCX".to_owned(), 0, 1)]);
    // A heading that leads nowhere itself is where what is under it is.
    let part =
        r#"<nav epub:type="toc"><ol><li><span>第一部</span><ol><li><a href="b.xhtml">章</a></li></ol></li></ol></nav>"#;
    assert_eq!(
        contents_of(part),
        [("第一部".to_owned(), 0, 1), ("章".to_owned(), 1, 1)]
    );
    // A picture is named as the book names it.
    let picture = r#"<nav epub:type="toc"><ol><li><a href="b.xhtml"><img src="b.png" alt="表紙"/></a></li></ol></nav>"#;
    assert_eq!(contents_of(picture), [("表紙".to_owned(), 0, 1)]);
    // Once, where its name is beside it.
    let named =
        r#"<nav epub:type="toc"><ol><li><a href="b.xhtml"><img src="b.png" alt="第一章"/>第一章</a></li></ol></nav>"#;
    assert_eq!(contents_of(named), [("第一章".to_owned(), 0, 1)]);
}

#[test]
fn the_pictures_of_a_chapter_are_sent_smaller_only_as_far_as_they_have_to() {
    let large = Some((4000, 3000));
    assert_eq!(widest(&[large; 20]), 1600);
    // Many small ones take little from a large one.
    let mut sizes = vec![Some((60, 60)); 500];
    sizes.push(large);
    assert_eq!(widest(&sizes), 1600);
    let wide = widest(&[large; 100]);
    assert!((750..=850).contains(&wide), "{wide}");
    assert_eq!(widest(&vec![None; 100_000]), 50);
}

// It is drawn as wide as the text, and read there.
#[test]
fn a_picture_much_higher_than_wide_is_not_sent_narrower_for_its_height() {
    let page = r#"<img src="tall.png"/><img src="higher.png"/>"#;
    let (tall, higher) = (red(100, 4000), red(100, 10_000));
    let images = chapter_of(page, &[("tall.png", &tall), ("higher.png", &higher)]).images;
    assert_eq!(
        images.iter().map(sent).collect::<Vec<_>>(),
        [(100, 4000), (82, 8192)],
        "no higher than what draws it takes"
    );
}

// Each of its layers takes as many pixels as it is drawn with.
#[test]
fn a_very_large_drawing_is_drawn_no_larger_than_it_is_sent() {
    let svg =
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12000 6000"><rect width="12000" height="6000"/></svg>"#;
    let images = chapter_of(r#"<img src="a.svg"/>"#, &[("a.svg", svg.as_bytes())]).images;
    let [image] = &images[..] else {
        panic!("{} images", images.len())
    };
    assert!(
        image.width.abs_diff(12_000) < 100 && image.height.abs_diff(6000) < 100,
        "{image:?}"
    );
    let (width, height) = sent(image);
    assert!(
        (1550..=1600).contains(&width) && (770..=800).contains(&height),
        "{width}×{height}"
    );
}

#[test]
fn a_chapter_with_more_pictures_than_there_is_room_for_says_so() {
    let picture = red(20, 20);
    let page = r#"<img src="a.png"/><p>a</p>"#;
    let whole = chapter_of(page, &[("a.png", &picture)]);
    assert_eq!((whole.images.len(), whole.note), (1, None));
    // One that is not there is said to be in its place alone.
    assert_eq!(chapter_of(page, &[]).note, None);
    let bytes = book_of(&[("a.xhtml", page.as_bytes())], &[("a.png", &picture)]);
    let mut files = Files::open(bytes).unwrap();
    let short = read_chapter(&mut files, "a.xhtml", &HashSet::new(), 10, PICTURES_WITHIN);
    assert_eq!((short.images.len(), short.parts.len()), (0, 2));
    assert_eq!(short.note.as_deref(), Some(MANY_PICTURES));
}

// It would be ended with the process that reads the book, and the text and the other pictures with it.
#[test]
fn a_drawing_that_takes_too_long_to_draw_is_left_out_alone() {
    // Each pixel of a filter over all of it is made of so many waves.
    let slow = br#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200">
        <filter id="f"><feTurbulence numOctaves="100"/></filter><rect width="200" height="200" filter="url(#f)"/></svg>"#;
    let page = r#"<p>a</p><img src="slow.svg" alt="slow"/><p>b</p><img src="b.png" alt="quick"/>"#;
    let bytes = book_of(
        &[("a.xhtml", page.as_bytes())],
        &[("slow.svg", slow), ("b.png", &red(20, 20))],
    );
    let mut files = Files::open(bytes).unwrap();
    let within = Duration::from_secs(2);
    let chapter = read_chapter(&mut files, "a.xhtml", &HashSet::new(), usize::MAX, within);
    let picture = |alt: &str, image| Part::Picture { alt: alt.into(), image };
    assert_eq!(
        chapter.parts,
        [
            Part::Text(p("a")),
            picture("slow", None),
            Part::Text(p("b")),
            picture("quick", Some(0)),
        ]
    );
    assert_eq!(chapter.note.as_deref(), Some(MANY_PICTURES));
    // Those that take too long go on, side by side, with all they take of the process's memory: two at most.
    let page = r#"<img src="slow.svg"/><img src="too.svg"/><img src="b.png"/><p>a</p>"#;
    let bytes = book_of(
        &[("a.xhtml", page.as_bytes())],
        &[("slow.svg", slow), ("too.svg", slow), ("b.png", &red(20, 20))],
    );
    let mut files = Files::open(bytes).unwrap();
    let chapter = read_chapter(&mut files, "a.xhtml", &HashSet::new(), usize::MAX, within);
    assert_eq!((chapter.images.len(), chapter.parts.len()), (0, 4));
    assert_eq!(chapter.note.as_deref(), Some(MANY_PICTURES));
    // Nor is one that what draws it panics at.
    let panicked = in_time(Duration::from_secs(60), || -> u8 {
        panic!("a drawing that cannot be drawn")
    });
    assert_eq!(panicked, Err(RecvTimeoutError::Disconnected));
}

/// The parts of the chapter `page`, and at which of them the place `#here` in it is, which the table of contents leads
/// to.
fn place_in(page: &str) -> (Vec<Part>, usize) {
    let package = r#"<package><manifest><item id="a" href="a.xhtml"/><item id="nav" href="nav.xhtml" properties="nav"/>
        </manifest><spine><itemref idref="a"/></spine></package>"#;
    let nav = r##"<nav><ol><li><a href="a.xhtml#here">x</a></li></ol></nav>"##;
    let bytes = zipped(&[
        ("book.opf", package.as_bytes()),
        ("nav.xhtml", nav.as_bytes()),
        ("a.xhtml", page.as_bytes()),
    ]);
    let chapter = book(&bytes, 0).chapter;
    let [(_, place)] = &chapter.anchors[..] else {
        panic!("{:?}", chapter.anchors)
    };
    (chapter.parts, *place)
}

#[test]
fn an_entry_of_the_contents_leads_to_its_own_line_whatever_it_is_in() {
    let line = Inline::Break;
    let words = |text: &str| Inline::Text(text.into());
    // A chapter in quotations, for their margins; a paragraph whose lines are parted by `br`; a list; a table.
    let quote = |text: &str| Part::Text(Block::Quote(vec![p(text)]));
    assert_eq!(
        place_in(r#"<blockquote><p>a</p><p id="here">b</p></blockquote>"#),
        (vec![quote("a"), quote("b")], 1)
    );
    let lines = Block::Paragraph(vec![words("a"), line.clone(), words("b")]);
    let rest = Block::Paragraph(vec![words("第二章"), line, words("c")]);
    assert_eq!(
        place_in(r#"<p>a<br/>b<br/>第<a id="here"></a>二章<br/>c</p>"#),
        (vec![Part::Text(lines), Part::Text(rest)], 1)
    );
    // What is before it is nothing that is seen.
    assert_eq!(
        place_in(r#"<p>x</p><p><br/><a id="here"></a>a</p>"#),
        (vec![Part::Text(p("x")), Part::Text(p("a"))], 1)
    );
    // Nor is a heading that is there for the contents alone.
    assert_eq!(
        place_in(r#"<p>x</p><h2 id="here" style="display: none">b</h2><p>a</p>"#),
        (vec![Part::Text(p("x")), Part::Text(p("a"))], 1)
    );
    let list = |start: u32, item: &str| {
        let blocks = vec![p(item)];
        Part::Text(Block::List(List {
            ordered: true,
            start,
            loose: false,
            items: vec![ListItem {
                checked: None,
                mark: None,
                blocks,
            }],
        }))
    };
    assert_eq!(
        place_in(r#"<ol><li>a</li><li><p id="here">b</p></li></ol>"#),
        (vec![list(1, "a"), list(2, "b")], 1)
    );
    let table = |rows: &[&str]| {
        Part::Text(Block::Table(Table {
            aligns: vec![None; 2],
            head: vec![text("h"), text("h")],
            rows: rows.iter().map(|row| vec![text(row), text(row)]).collect(),
        }))
    };
    let row = |id: &str, cell: &str| format!("<tr{id}><td>{cell}</td><td>{cell}</td></tr>");
    let head = "<tr><th>h</th><th>h</th></tr>";
    let rows = [head, &row("", "a"), &row(r#" id="here""#, "b")].concat();
    assert_eq!(
        place_in(&format!("<table>{rows}</table>")),
        (vec![table(&["a"]), table(&["b"])], 1)
    );
}

// Pages that were HTML before, which XML would have refused.
#[test]
fn what_html_lets_a_page_leave_out_does_not_lose_its_text() {
    let many: String = (0..300).map(|i| format!("<p>{i}")).collect();
    let read: Vec<Block> = (0..300).map(|i| p(&i.to_string())).collect();
    assert_eq!(blocks(&many), read);
    let item = |words: &str| ListItem {
        checked: None,
        mark: None,
        blocks: vec![p(words)],
    };
    let list = List {
        ordered: false,
        start: 1,
        loose: false,
        items: vec![item("a"), item("b")],
    };
    assert_eq!(blocks("<ul><li>a<li>b</ul>c"), [Block::List(list), p("c")]);
    assert_eq!(
        blocks("<html><head><title>x</title><body><p>a</p></body></html>"),
        [p("a")]
    );
    // Places that are not closed, more of them than elements are read in each other.
    let places: String = (0..300).map(|i| format!(r#"<a name="p{i}"><p>{i}</p>"#)).collect();
    assert_eq!(blocks(&places), read);
    // As Word writes it.
    let word = r#"<p>a</p><![if !supportLists]><p>b<o:p></o:p>c</p><![endif]><?xml:namespace prefix="o" /><p>d</p>"#;
    assert_eq!(blocks(word), [p("a"), p("bc"), p("d")]);
    assert!(parse(word.as_bytes()).whole);
    assert_eq!(blocks("<p>a</p><!x><p>b</p>"), [p("a"), p("b")]);
    // A mark of the encoding that something was put before.
    assert_eq!(
        blocks("<?xml version=\"1.0\"?>\u{feff}<p>éé</p><p>b</p>"),
        [p("éé"), p("b")]
    );
    // The name of an entry of the contents, without the TeX of a formula in it.
    let label = "<a>x <math><semantics><mi>y</mi><annotation>y_0</annotation></semantics></math></a>";
    assert_eq!(parse(label.as_bytes()).root.text(), "x y");
    assert_eq!(
        blocks("<p>x < y のとき、<注意>1<2 と <b>a</b></p><p>z</p>"),
        [
            Block::Paragraph(vec![
                Inline::Text("x < y のとき、<注意>1<2 と ".into()),
                Inline::Strong(text("a")),
            ]),
            p("z"),
        ]
    );
}

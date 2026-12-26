// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An electronic book (EPUB 2 and 3): a ZIP of the pages it is made of, in the order its package says, with a table of
//! contents. It is read a chapter at a time, in the process that reads a file (`reader.rs`); `book.rs` draws it.

mod chapter;
mod drawing;
mod math;
mod picture;
#[cfg(test)]
mod tests;
mod xml;

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use gasho_gpui::file_text::decode_base64;
use gasho_gpui::markdown::Block;
use icu_normalizer::ComposingNormalizerBorrowed;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use self::chapter::Flow;
use self::xml::{Document, Element};
use super::formats::{Contents, extension};

/// The largest file of a book that is read, out of its ZIP.
const MAX_FILE: u64 = 64 * 1024 * 1024;
/// The most the pictures of a chapter take in the answer, whose length is limited (`reader.rs`).
const MAX_PICTURES: usize = 40 * 1024 * 1024;
/// How long the pictures of a chapter are read, of the time the process is given: the text is not lost for them.
const PICTURES_WITHIN: Duration = Duration::from_secs(20);
/// How many pictures of a chapter may take too long before no other is read: each is still being read then, with all it
/// takes of the memory the process is given.
const MAX_LATE: usize = 2;

const BROKEN: &str = "ファイルを開けませんでした。壊れているか、EPUB のファイルではありません。";
const DRM: &str = "この電子書籍には DRM が付いているので、開けません。DRM は、コピーを防ぐ仕組みです。";
const NO_CHAPTER: &str = "この章のファイルを読み取れないので、本文を表示できません。";
const BROKEN_CHAPTER: &str = "この章のファイルが壊れているので、読み取れたところまでを表示しています。";
const LONG_CHAPTER: &str = "この章は長いので、途中までを表示しています。";
const MANY_PICTURES: &str = "この章は画像が多いか、描くのに時間がかかるので、一部の画像を表示していません。";

/// A book, with one of its chapters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Book {
    /// Empty when it has none.
    pub(super) title: String,
    pub(super) toc: Vec<TocEntry>,
    /// How many chapters it has: one at least.
    pub(super) chapters: usize,
    pub(super) chapter: Chapter,
}

/// An entry of the table of contents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TocEntry {
    pub(super) label: String,
    /// How many entries it is under.
    pub(super) depth: usize,
    /// The chapter it leads to, and the name of a place in it.
    pub(super) chapter: usize,
    pub(super) anchor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Chapter {
    pub(super) parts: Vec<Part>,
    /// The pictures in it, each once.
    pub(super) images: Vec<Image>,
    /// The places the table of contents leads to, each at one of the parts, or after the last.
    pub(super) anchors: Vec<(String, usize)>,
    /// What is said under it: why it is not all there.
    pub(super) note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Part {
    Text(Block),
    /// More of the text before it, right under it: a long one is in parts, for only those in view to be drawn.
    Rest(Block),
    /// One of the chapter's `images`; none when it cannot be drawn.
    Picture {
        alt: String,
        image: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Image {
    /// Whether `data` is a JPEG, and not a PNG.
    pub(super) jpeg: bool,
    /// In Base64, no larger than it is drawn.
    pub(super) data: String,
    /// The size it has in the book.
    pub(super) width: u32,
    pub(super) height: u32,
}

/// Reads the book `bytes` with its chapter `chapter`, from 0, or its last when it has fewer.
pub(super) fn read(bytes: Vec<u8>, chapter: usize) -> Contents {
    match book(bytes, chapter) {
        Ok(book) => Contents::Book(book),
        Err(why) => Contents::Refused(why.to_owned()),
    }
}

fn book(bytes: Vec<u8>, chapter: usize) -> Result<Book, &'static str> {
    let mut files = Files::open(bytes).ok_or(BROKEN)?;
    if files.have_drm() {
        return Err(DRM);
    }
    let package = Package::read(&mut files).ok_or(BROKEN)?;
    let toc = package.contents(&mut files);
    let number = chapter.min(package.chapters.len() - 1);
    let wanted = (toc.iter())
        .filter(|entry| entry.chapter == number)
        .filter_map(|entry| entry.anchor.clone())
        .collect();
    Ok(Book {
        title: package.title,
        toc,
        chapters: package.chapters.len(),
        chapter: read_chapter(
            &mut files,
            &package.chapters[number],
            &wanted,
            MAX_PICTURES,
            PICTURES_WITHIN,
        ),
    })
}

/// The files in the ZIP of a book.
struct Files {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    /// The path of each, [`folded`].
    paths: Vec<String>,
}

/// `path` as some books write it otherwise than it is in the ZIP: in lower case, and its letters each as one, where macOS
/// parts 「が」 into 「か」 and its mark.
fn folded(path: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc().normalize(path).to_lowercase()
}

/// Where a picture of a chapter is.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Source {
    File(String),
    /// In the page, as a `data:` address.
    Data(String),
    /// In the page, as an SVG.
    Drawing(String),
}

impl Files {
    fn open(bytes: Vec<u8>) -> Option<Self> {
        let zip = ZipArchive::new(Cursor::new(bytes)).ok()?;
        let paths = (zip.file_names())
            .map(|path| path.map(|path| folded(&path)).unwrap_or_default())
            .collect();
        Some(Self { zip, paths })
    }

    fn index(&self, path: &str) -> Option<usize> {
        self.zip.index_for_name(path).or_else(|| {
            let path = folded(path);
            self.paths.iter().position(|other| *other == path)
        })
    }

    /// Where `href` in the file at `from` leads to in the book: the path of a file, and the name of a place in it.
    fn find(&self, from: &str, href: &str) -> Option<(String, Option<String>)> {
        // Some books have `%20` in the name of the file itself.
        (resolved(from, href, str::to_owned).filter(|(path, _)| self.index(path).is_some()))
            .or_else(|| resolved(from, href, unescaped))
    }

    /// Where the picture `href` in the file at `from` is.
    fn source(&self, from: &str, href: &str) -> Option<Source> {
        let href = href.trim();
        if href.get(..5).is_some_and(|start| start.eq_ignore_ascii_case("data:")) {
            return Some(Source::Data(href.to_owned()));
        }
        self.find(from, href).map(|(path, _)| Source::File(path))
    }

    /// What `source` is as the book has it.
    fn written(&mut self, source: &Source) -> Option<Vec<u8>> {
        match source {
            Source::File(path) => self.read(path),
            Source::Data(address) => data(address),
            Source::Drawing(svg) => Some(svg.clone().into_bytes()),
        }
    }

    /// The picture `href` in the file at `from`, unless it is an SVG.
    fn picture(&mut self, from: &str, href: &str) -> Option<Vec<u8>> {
        let source = self.source(from, href)?;
        self.written(&source).filter(|bytes| picture::is_picture(bytes))
    }

    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        let index = self.index(path)?;
        self.read_at(index)
    }

    fn read_at(&mut self, index: usize) -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        let file = self.zip.by_index(index).ok()?;
        // Not what the ZIP says its size is: one can be made to say less.
        file.take(MAX_FILE + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() as u64 <= MAX_FILE).then_some(bytes)
    }

    fn xml(&mut self, path: &str) -> Option<Document> {
        self.read(path).map(|bytes| xml::parse(&bytes))
    }

    /// Whether some of the files are encrypted. Its fonts may be obfuscated as the EPUB format has it, which is said in
    /// the same place, and keeps nobody from reading it.
    fn have_drm(&mut self) -> bool {
        let Some(encryption) = self.xml("META-INF/encryption.xml") else {
            return false;
        };
        (encryption.root.all("encryptionmethod").iter()).any(|method| {
            !matches!(
                method.attribute("algorithm"),
                Some("http://www.idpf.org/2008/embedding" | "http://ns.adobe.com/pdf/enc#RC")
            )
        })
    }
}

/// What the package of a book says of it.
struct Package {
    title: String,
    /// The files of the chapters, in their order: one at least.
    chapters: Vec<String>,
    /// The table of contents, of EPUB 3 and of EPUB 2.
    nav: Option<String>,
    ncx: Option<String>,
}

impl Package {
    fn read(files: &mut Files) -> Option<Self> {
        let container = files.xml("META-INF/container.xml");
        let named = (container.as_ref())
            .and_then(|container| container.root.find("rootfile")?.attribute("full-path"))
            .filter(|path| files.index(path).is_some())
            .map(str::to_owned);
        let path = named.or_else(|| {
            let path = files.paths.iter().find(|path| path.ends_with(".opf"))?;
            Some(path.clone())
        })?;
        let package = files.xml(&path)?.root;
        let manifest = package.find("manifest")?.all("item");
        let items: HashMap<&str, &Element> = (manifest.iter())
            .filter_map(|item| Some((item.attribute("id")?, *item)))
            .collect();
        let file = |item: &Element| Some(files.find(&path, item.attribute("href")?)?.0);
        let spine = package.find("spine")?;
        let chapters: Vec<String> = (spine.all("itemref").iter())
            .filter_map(|chapter| file(items.get(chapter.attribute("idref")?)?))
            .collect();
        if chapters.is_empty() {
            return None;
        }
        let title = package.find("metadata").and_then(|metadata| {
            let titles = metadata.all("title");
            titles.iter().map(|title| title.text()).find(|title| !title.is_empty())
        });
        let nav = manifest.iter().find(|item| item.has_word("properties", "nav"));
        let ncx = spine.attribute("toc").and_then(|id| items.get(id)).or_else(|| {
            (manifest.iter()).find(|item| item.attribute("media-type") == Some("application/x-dtbncx+xml"))
        });
        Some(Self {
            title: title.unwrap_or_default(),
            nav: nav.and_then(|item| file(item)),
            ncx: ncx.and_then(|item| file(item)),
            chapters,
        })
    }

    /// The table of contents. Of a book without one, its chapters by their numbers.
    fn contents(&self, files: &mut Files) -> Vec<TocEntry> {
        if let Some(path) = &self.nav
            && let Some(document) = files.xml(path)
        {
            let navs = document.root.all("nav");
            let toc = navs.iter().find(|nav| nav.has_word("type", "toc")).or(navs.first());
            let mut links = Vec::new();
            if let Some(list) = toc.and_then(|nav| nav.find("ol")) {
                nav_links(list, 0, &mut links);
            }
            let entries = self.entries(files, path, links);
            if !entries.is_empty() {
                return entries;
            }
        }
        if let Some(path) = &self.ncx
            && let Some(document) = files.xml(path)
            && let Some(map) = document.root.find("navmap")
        {
            let mut links = Vec::new();
            ncx_links(map, 0, &mut links);
            let entries = self.entries(files, path, links);
            if !entries.is_empty() {
                return entries;
            }
        }
        (0..self.chapters.len())
            .map(|chapter| TocEntry {
                label: numbered(chapter),
                depth: 0,
                chapter,
                anchor: None,
            })
            .collect()
    }

    /// The entries of `links`, which are in the file at `path`, that lead to a chapter.
    fn entries(&self, files: &Files, path: &str, links: Vec<Link>) -> Vec<TocEntry> {
        let mut chapters = HashMap::new();
        for (number, chapter) in self.chapters.iter().enumerate() {
            chapters.entry(folded(chapter)).or_insert(number);
        }
        let mut entries: Vec<TocEntry> = Vec::with_capacity(links.len());
        // From the last: a heading that leads nowhere itself goes where the first entry under it does.
        for link in links.into_iter().rev() {
            let to = (link.href.as_deref())
                .and_then(|href| files.find(path, href))
                .and_then(|(file, anchor)| Some((*chapters.get(&folded(&file))?, anchor)))
                .or_else(|| {
                    let under = entries.last().filter(|entry| entry.depth > link.depth)?;
                    Some((under.chapter, under.anchor.clone()))
                });
            if let Some((chapter, anchor)) = to {
                entries.push(TocEntry {
                    label: if link.label.is_empty() {
                        numbered(chapter)
                    } else {
                        link.label
                    },
                    depth: link.depth,
                    chapter,
                    anchor,
                });
            }
        }
        entries.reverse();
        entries
    }
}

/// What a chapter that has no name is called.
fn numbered(chapter: usize) -> String {
    format!("章 {}", chapter + 1)
}

/// A line of a table of contents as it is written.
struct Link {
    label: String,
    depth: usize,
    href: Option<String>,
}

/// The lines of `list`, of the table of contents of EPUB 3: each `li` has a link or a heading, and the list under it.
fn nav_links(list: &Element, depth: usize, links: &mut Vec<Link>) {
    for item in list.elements().filter(|element| element.name == "li") {
        let (lists, own): (Vec<&Element>, Vec<&Element>) = item.elements().partition(|element| element.name == "ol");
        let link = own.iter().find_map(|element| {
            if element.name == "a" {
                Some(*element)
            } else {
                element.find("a")
            }
        });
        let words: Vec<String> = own.iter().map(|element| element.label()).collect();
        links.push(Link {
            label: words.join(" ").trim().to_owned(),
            depth,
            href: link.and_then(|link| link.attribute("href")).map(str::to_owned),
        });
        for list in lists {
            nav_links(list, depth + 1, links);
        }
    }
}

/// The lines in `map`, of the table of contents of EPUB 2.
fn ncx_links(map: &Element, depth: usize, links: &mut Vec<Link>) {
    for point in map.elements().filter(|element| element.name == "navpoint") {
        let own = |name: &str| point.elements().find(|element| element.name == name);
        links.push(Link {
            label: own("navlabel").map(Element::text).unwrap_or_default(),
            depth,
            href: (own("content"))
                .and_then(|content| content.attribute("src"))
                .map(str::to_owned),
        });
        ncx_links(point, depth + 1, links);
    }
}

/// Where `href` in the file at `from` leads to in the book, the path in it as `read` reads it.
fn resolved(from: &str, href: &str, read: fn(&str) -> String) -> Option<(String, Option<String>)> {
    let (path, anchor) = match href.trim().split_once('#') {
        Some((path, anchor)) => (path, Some(unescaped(anchor)).filter(|anchor| !anchor.is_empty())),
        None => (href.trim(), None),
    };
    let path = path.split('?').next().unwrap_or_default();
    // `https:` and the like.
    if path.split('/').next().is_some_and(|first| first.contains(':')) {
        return None;
    }
    if path.is_empty() {
        return Some((from.to_owned(), anchor));
    }
    let path = read(path);
    let mut parts: Vec<&str> = Vec::new();
    if !path.starts_with('/') {
        parts.extend(from.split('/'));
        parts.pop();
    }
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    Some((parts.join("/"), anchor))
}

/// What the `data:` address `address` has in it.
fn data(address: &str) -> Option<Vec<u8>> {
    let (kind, data) = address.split_once(',')?;
    let mut data = unescaped(data);
    if !kind.trim_end().to_ascii_lowercase().ends_with("base64") {
        return Some(data.into_bytes());
    }
    data.retain(|c| !c.is_ascii_whitespace());
    decode_base64(&data)
}

/// `text` with the bytes it writes as `%20`.
fn unescaped(text: &str) -> String {
    let hex = |digit: u8| (digit as char).to_digit(16);
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let [byte, after @ ..] = rest {
        rest = after;
        if let (b'%', [high, low, after @ ..]) = (*byte, after)
            && let (Some(high), Some(low)) = (hex(*high), hex(*low))
        {
            bytes.push((high * 16 + low) as u8);
            rest = after;
        } else {
            bytes.push(*byte);
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The chapter in the file at `path`, with those of its places whose names are in `wanted`. Its pictures take `room` at
/// most in the answer, and are read `within` that time.
fn read_chapter(files: &mut Files, path: &str, wanted: &HashSet<String>, room: usize, within: Duration) -> Chapter {
    let Some(bytes) = files.read(path) else {
        return Chapter {
            note: Some(NO_CHAPTER.into()),
            ..Chapter::default()
        };
    };
    let mut chapter = Chapter::default();
    let is_drawing = extension(path).is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
    if is_drawing || picture::is_picture(&bytes) {
        // Its file is the picture.
        let own = Source::File(path.to_owned());
        let mut album = Album::new(files, path, &[&own], room, within);
        let image = album.number(&own, &mut chapter.images);
        chapter.note = album.is_short.then(|| MANY_PICTURES.to_owned());
        chapter.parts.push(Part::Picture {
            alt: String::new(),
            image,
        });
        return chapter;
    }
    let document = xml::parse(&bytes);
    let mut letters: HashMap<String, bool> = HashMap::new();
    let (flows, cut) = chapter::flows(&document.root, wanted, &mut |href| {
        *letters.entry(href.to_owned()).or_insert_with(|| {
            files
                .picture(path, href)
                .is_some_and(|bytes| picture::is_letter(&bytes))
        })
    });
    let sources: Vec<Option<Source>> = (flows.iter())
        .map(|flow| match flow {
            Flow::Picture { href, .. } => files.source(path, href.as_deref()?),
            Flow::Drawing { svg, .. } => Some(Source::Drawing(svg.clone())),
            Flow::Block(_) | Flow::Anchor(_) => None,
        })
        .collect();
    let unique: HashSet<&Source> = sources.iter().flatten().collect();
    let mut album = Album::new(files, path, &unique.into_iter().collect::<Vec<_>>(), room, within);
    for (flow, source) in flows.into_iter().zip(&sources) {
        match flow {
            Flow::Block(block) => {
                let mut parts = chapter::parted(block).into_iter();
                chapter.parts.extend(parts.next().map(Part::Text));
                chapter.parts.extend(parts.map(Part::Rest));
            }
            Flow::Anchor(name) => chapter.anchors.push((name, chapter.parts.len())),
            Flow::Picture { alt, .. } | Flow::Drawing { alt, .. } => {
                let image = (source.as_ref()).and_then(|source| album.number(source, &mut chapter.images));
                chapter.parts.push(Part::Picture { alt, image });
            }
        }
    }
    let is_short = album.is_short;
    let note = if cut {
        Some(LONG_CHAPTER)
    } else if !document.whole {
        Some(if chapter.parts.is_empty() {
            NO_CHAPTER
        } else {
            BROKEN_CHAPTER
        })
    } else {
        is_short.then_some(MANY_PICTURES)
    };
    chapter.note = note.map(str::to_owned);
    chapter
}

/// The pictures of a chapter, as they are read.
struct Album<'a> {
    files: &'a mut Files,
    /// The file of the chapter, which what its drawings lead to is said from.
    page: &'a str,
    /// How wide each is sent at most.
    widest: u32,
    started: Instant,
    /// How long they are read, from then.
    within: Duration,
    /// How much more they may take in the answer.
    room: usize,
    /// Whether there was no time or no room for some.
    is_short: bool,
    /// How many there are, and how many took too long.
    count: usize,
    late: usize,
    /// Which of the chapter's images each is.
    numbers: HashMap<Source, Option<usize>>,
}

impl<'a> Album<'a> {
    /// The pictures `sources`, each once, of the chapter in the file `page`.
    fn new(files: &'a mut Files, page: &'a str, sources: &[&Source], room: usize, within: Duration) -> Self {
        let started = Instant::now();
        let mut size = |source: &Source| {
            let is_file = !matches!(source, Source::Drawing(_));
            (is_file && started.elapsed() < within / 2)
                .then(|| picture::size(&files.written(source)?))
                .flatten()
        };
        let sizes: Vec<Option<(u32, u32)>> = if sources.len() <= picture::ALWAYS_IN_FULL {
            Vec::new()
        } else {
            sources.iter().map(|source| size(source)).collect()
        };
        Self {
            files,
            page,
            widest: picture::widest(&sizes),
            started,
            within,
            room,
            is_short: false,
            count: sources.len(),
            late: 0,
            numbers: HashMap::new(),
        }
    }

    /// Which of `images` the picture `source` is, which it is added to when it is not one yet.
    fn number(&mut self, source: &Source, images: &mut Vec<Image>) -> Option<usize> {
        if let Some(number) = self.numbers.get(source) {
            return *number;
        }
        let left = self.within.saturating_sub(self.started.elapsed());
        let image = if left.is_zero() || self.late == MAX_LATE {
            self.is_short = true;
            None
        } else {
            // One that takes long, as an SVG can, leaves some to those after it.
            let is_last = self.numbers.len() + 1 == self.count;
            let within = if is_last { left } else { left / 2 };
            self.drawable(source).and_then(|bytes| self.picture(bytes, within))
        };
        let number = image.and_then(|image| {
            let Some(room) = self.room.checked_sub(image.data.len()) else {
                self.is_short = true;
                return None;
            };
            self.room = room;
            images.push(image);
            Some(images.len() - 1)
        });
        self.numbers.insert(source.clone(), number);
        number
    }

    /// The picture `bytes`, read `within` that time.
    fn picture(&mut self, bytes: Vec<u8>, within: Duration) -> Option<Image> {
        let widest = self.widest;
        match picture::in_time(within, move || picture::read(&bytes, widest)) {
            Ok(image) => image,
            Err(RecvTimeoutError::Timeout) => {
                self.is_short = true;
                self.late += 1;
                None
            }
            Err(RecvTimeoutError::Disconnected) => None,
        }
    }

    /// What `source` is, an SVG with its own pictures in it.
    fn drawable(&mut self, source: &Source) -> Option<Vec<u8>> {
        let bytes = self.files.written(source)?;
        if picture::is_picture(&bytes) {
            return Some(bytes);
        }
        let from: &str = match source {
            Source::File(path) => path,
            Source::Data(_) | Source::Drawing(_) => self.page,
        };
        // One too large to be decoded would take the chapter with it.
        let svg = drawing::alone(&xml::decoded(&bytes), &mut |href| {
            (self.files.picture(from, href)).filter(|bytes| picture::has_room(bytes))
        });
        Some(svg.into_bytes())
    }
}

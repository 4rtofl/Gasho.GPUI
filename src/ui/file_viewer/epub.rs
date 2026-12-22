// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An electronic book (EPUB 2 and 3): a ZIP of the pages it is made of, in the order its package says, with a table of
//! contents. It is read a chapter at a time, in the process that reads a file (`reader.rs`); `book.rs` draws it.

mod chapter;
mod picture;
#[cfg(test)]
mod tests;
mod xml;

use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};
use std::time::{Duration, Instant};

use gasho_gpui::markdown::Block;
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

const BROKEN: &str = "ファイルを開けませんでした。壊れているか、EPUB のファイルではありません。";
const DRM: &str = "この電子書籍には DRM が付いているので、開けません。DRM は、コピーを防ぐ仕組みです。";
const NO_CHAPTER: &str = "この章のファイルを読み取れないので、本文を表示できません。";
const BROKEN_CHAPTER: &str = "この章のファイルが壊れているので、読み取れたところまでを表示しています。";
const LONG_CHAPTER: &str = "この章は長いので、途中までを表示しています。";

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
        chapter: read_chapter(&mut files, &package.chapters[number], &wanted),
    })
}

/// The files in the ZIP of a book.
struct Files {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    /// The path of each in lower case: some books write one otherwise than it is.
    paths: Vec<String>,
}

impl Files {
    fn open(bytes: Vec<u8>) -> Option<Self> {
        let zip = ZipArchive::new(Cursor::new(bytes)).ok()?;
        let paths = (zip.file_names())
            .map(|path| path.map(|path| path.to_lowercase()).unwrap_or_default())
            .collect();
        Some(Self { zip, paths })
    }

    fn index(&self, path: &str) -> Option<usize> {
        self.zip.index_for_name(path).or_else(|| {
            let path = path.to_lowercase();
            self.paths.iter().position(|other| *other == path)
        })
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
    /// Where it is, which the paths in it are from.
    path: String,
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
        let file = |item: &Element| Some(resolved(&path, item.attribute("href")?)?.0);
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
            path,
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
            let entries = self.entries(path, links);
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
            let entries = self.entries(path, links);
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
    fn entries(&self, path: &str, links: Vec<Link>) -> Vec<TocEntry> {
        let mut chapters = HashMap::new();
        for (number, chapter) in self.chapters.iter().enumerate() {
            chapters.entry(chapter.to_lowercase()).or_insert(number);
        }
        let mut entries: Vec<TocEntry> = Vec::with_capacity(links.len());
        // From the last: a heading that leads nowhere itself goes where the first entry under it does.
        for link in links.into_iter().rev() {
            let to = (link.href.as_deref())
                .and_then(|href| resolved(path, href))
                .and_then(|(file, anchor)| Some((*chapters.get(&file.to_lowercase())?, anchor)))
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
        let words: Vec<String> = own.iter().map(|element| element.text()).collect();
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

/// Where `href` in the file at `from` leads to in the book: the path of a file, and the name of a place in it.
fn resolved(from: &str, href: &str) -> Option<(String, Option<String>)> {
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
    let path = unescaped(path);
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

/// The chapter in the file at `path`, with those of its places whose names are in `wanted`.
fn read_chapter(files: &mut Files, path: &str, wanted: &HashSet<String>) -> Chapter {
    let Some(bytes) = files.read(path) else {
        return Chapter {
            note: Some(NO_CHAPTER.into()),
            ..Chapter::default()
        };
    };
    let is_drawing = extension(path).is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
    let mut chapter = Chapter::default();
    let flows = if is_drawing || picture::is_picture(&bytes) {
        // Its file is the picture.
        vec![Flow::Picture {
            href: Some(path.to_owned()),
            alt: String::new(),
        }]
    } else {
        let document = xml::parse(&bytes);
        let (mut flows, cut) = chapter::flows(&document.root, wanted);
        if cut {
            chapter.note = Some(LONG_CHAPTER.into());
        } else if !document.whole {
            chapter.note = Some(BROKEN_CHAPTER.into());
        }
        for flow in &mut flows {
            if let Flow::Picture { href, .. } = flow {
                *href = href.take().and_then(|href| resolved(path, &href)).map(|(file, _)| file);
            }
        }
        flows
    };
    let pictures: HashSet<String> = (flows.iter())
        .filter_map(|flow| match flow {
            Flow::Picture { href, .. } => href.clone(),
            _ => None,
        })
        .collect();
    let mut album = Album {
        files,
        side: picture::longest_side(pictures.len()),
        started: Instant::now(),
        room: MAX_PICTURES,
        numbers: HashMap::new(),
    };
    for flow in flows {
        match flow {
            Flow::Block(block) => chapter.parts.push(Part::Text(block)),
            Flow::Anchor(name) => chapter.anchors.push((name, chapter.parts.len())),
            Flow::Picture { href, alt } => {
                let image = href.and_then(|href| album.number(href, &mut chapter.images));
                chapter.parts.push(Part::Picture { alt, image });
            }
        }
    }
    chapter
}

/// The pictures of a chapter, as they are read.
struct Album<'a> {
    files: &'a mut Files,
    /// The longest side of each.
    side: u32,
    started: Instant,
    /// How much more they may take in the answer.
    room: usize,
    /// Which of the chapter's images each file is.
    numbers: HashMap<String, Option<usize>>,
}

impl Album<'_> {
    /// Which of `images` the picture in the file at `path` is, which it is added to when it is not one yet.
    fn number(&mut self, path: String, images: &mut Vec<Image>) -> Option<usize> {
        if let Some(number) = self.numbers.get(&path) {
            return *number;
        }
        let image = (self.started.elapsed() < PICTURES_WITHIN)
            .then(|| self.files.read(&path))
            .flatten()
            .and_then(|bytes| picture::read(&bytes, self.side))
            .filter(|image| image.data.len() <= self.room);
        let number = image.map(|image| {
            self.room -= image.data.len();
            images.push(image);
            images.len() - 1
        });
        self.numbers.insert(path, number);
        number
    }
}

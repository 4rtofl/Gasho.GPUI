// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures of a pptx, kept from rpptx until it has laid out where they are (`powerpoint.rs`). On the way it
//! draws each one at its full size, over again for each slide it is on, which takes minutes for a deck of photographs;
//! and it leaves those its PDF cannot have out of it, without a word: a GIF, or a JPEG in greys, say. It shows each in
//! the colors of its file, whatever PowerPoint has done to them, and opens no file with many small ones side by side. Those
//! that tell what to draw are drawn here (`metafiles.rs`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage, Rgba, RgbaImage};
use oxml_layout::output::walk;
use oxml_layout::{Color, GroupElement, LayoutResult, Point, PositionedElement, Rect, Transform};
use oxml_pdf::{ImageDrawClass, classify_image_draw};
use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::colors::Colors;
use super::metafiles::{self, Letters};
use super::xml::{Edits, IMAGE, R, SLIDES, at, called, child, edit, is, number, parts_of, prefix, text};

/// The most pixels of a picture in the PDF: a larger one is made smaller.
const MOST_PIXELS: u64 = 4096 * 4096;
/// The most of all those that go in the PDF as anything but a JPEG: it is written with every pixel of these in the memory.
const MOST_PIXELS_KEPT: u64 = 8 * MOST_PIXELS;
/// From how many pixels on a picture that cannot be seen through goes in the PDF as a JPEG: from fewer where there are so
/// many that they do not all have the room for that.
const JPEG_FROM: u64 = 1024 * 1024;
/// The most points in the PDF of all that is drawn of those that tell what to draw.
const MOST_POINTS: usize = 2_000_000;

/// The largest number that rpptx reads.
const MOST_SCALE: f64 = i32::MAX as f64;

/// The least that a side of one laid side by side is, in points.
const LEAST_TILE: f64 = 45.;
/// The most pixels that some of those made into one are across or down.
const MOST_TILED: u32 = 4096;

/// The pictures of a pptx, by the file of one pixel that is in the place of each.
#[derive(Default)]
pub(super) struct Pictures(HashMap<Vec<u8>, Picture>);

struct Picture {
    file: Arc<Vec<u8>>,
    changes: Changes,
    /// The file that goes in the PDF, or none for a picture that nothing here reads.
    drawable: OnceLock<Option<Arc<[u8]>>>,
}

/// What is made of a picture where it is on a slide.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
struct Changes {
    colors: Vec<Change>,
    tile: Option<Tile>,
}

/// What PowerPoint does to the colors of a picture.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Change {
    Grey,
    /// White where it is as light as this, and black where it is not.
    BlackAndWhite(u8),
    /// Between two colors, from the first where it is black to the second where it is white.
    Between([[u8; 3]; 2]),
    /// Clear where it is of this color.
    Without([u8; 3]),
    /// How much lighter, and with how much more contrast, in thousandths.
    Lighter([i32; 2]),
}

/// A small picture of which many are laid side by side, made into a larger one with some of them in it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Tile {
    /// What is cut off at its left, top, right and bottom, in thousandths of a percent.
    cut: [i32; 4],
    /// The most pixels that one is across and down.
    most: [u32; 2],
    /// How many there are across and down.
    count: [u32; 2],
    /// Whether every other one is the other way around, across and down.
    flips: [bool; 2],
}

impl Pictures {
    /// Takes the pictures out of `package`, each of which has one of a pixel in its place from then on.
    pub(super) fn taken_from(package: &mut OpcPackage) -> Self {
        let mut pictures = Self::default();
        let slides = parts_of(package, &SLIDES);
        let least = least_tile(slide_size(package).unwrap_or([960., 540.]));
        // Those that are not as in their files, by the part and what is made of it.
        let mut changed = HashMap::new();
        for part in &slides {
            edit(package, part, |package, xml, document| {
                let mut edits = Edits::new();
                let mut colors = None;
                for blip in document.descendants().filter(|node| is(*node, "blip")) {
                    let colors = &mut colors;
                    let _ = pictures.take_one(package, part, xml, blip, least, colors, &mut changed, &mut edits);
                }
                edits
            });
        }

        let mut parts = BTreeSet::new();
        for (from, relationships) in &package.part_rels {
            let its = relationships
                .items
                .iter()
                .filter(|its| its.rel_type.ends_with("/image"));
            parts.extend(its.map(|its| OpcPackage::resolve_rel_target(from, &its.target)));
        }
        for part in parts {
            if let Some(file) = package.get_part_shared(&part).cloned()
                && !pictures.0.contains_key(&file[..])
                && let Some(pixel) = pictures.pixel_for(file, Changes::default())
            {
                package.set_part(&part, pixel);
                package.content_types.add_override(&part, "image/png");
            }
        }
        pictures
    }

    /// Takes the picture of `blip`, on the slide `part` of `xml`, if it is not there as it is in its file.
    #[expect(
        clippy::too_many_arguments,
        reason = "all of it is what `taken_from` goes over the slides with"
    )]
    fn take_one(
        &mut self,
        package: &mut OpcPackage,
        part: &str,
        xml: &str,
        blip: Node,
        least: f64,
        colors: &mut Option<Colors>,
        changed: &mut HashMap<(String, Changes), String>,
        edits: &mut Edits,
    ) -> Option<()> {
        let id = blip.attribute_node((R, "embed"))?;
        let picture = called(package, part, id.value())?;
        let file = package.get_part_shared(&picture)?.clone();
        let fill = blip.parent()?;
        let mut changes = Changes::default();
        if blip.has_children() {
            let colors = colors.get_or_insert_with(|| Colors::of(package, part));
            changes.colors = blip.children().filter_map(|its| Change::of(its, colors)).collect();
        }
        if let Some(tile) = child(fill, "tile") {
            // In a shape larger than the slide, there would be more of them than on one.
            let of_shape = fill.parent().and_then(|its| at(its, &["xfrm", "ext"]));
            let size = of_shape.and_then(|its| Some([number(its, "cx")?, number(its, "cy")?]));
            let least = size.map_or(least, |size| least.max(least_tile(size.map(|side| side / 12_700.))));
            let (made, scale) = tiled(&file, fill, tile, least).unzip();
            changes.tile = made.flatten();
            edits.push((tile.range(), laid_out(prefix(xml, tile), tile, changes.tile, scale)));
            // It is the size of a pixel that goes by this, and what is cut off is in `changes`.
            edits.extend(fill.attribute_node("dpi").map(|its| (its.range(), String::new())));
            let cut = child(fill, "srcRect").filter(|its| changes.tile.is_some() || is_all(*its));
            edits.extend(cut.map(|its| (its.range(), String::new())));
        } else {
            edits.extend(stretched(prefix(xml, blip), fill));
            if changes.colors.is_empty() {
                return None;
            }
        }

        let its = match changed.get(&(picture.clone(), changes.clone())) {
            Some(its) => its.clone(),
            None => {
                let its = format!("/ppt/media/changed{}.png", self.0.len());
                package.set_part(&its, self.pixel_for(file, changes.clone())?);
                package.content_types.add_override(&its, "image/png");
                changed.insert((picture, changes), its.clone());
                its
            }
        };
        let its = package.get_or_create_part_rels(part).add(IMAGE, &its);
        edits.push((id.range_value(), its));
        Some(())
    }

    /// A picture of one pixel, in the place of which the one in `file` is put after `changes`.
    fn pixel_for(&mut self, file: Arc<Vec<u8>>, changes: Changes) -> Option<Vec<u8>> {
        let [_, red, green, blue] = (self.0.len() as u32).to_be_bytes();
        let pixel = RgbImage::from_pixel(1, 1, Rgb([red, green, blue]));
        let pixel = written(&pixel.into(), ImageFormat::Png)?;
        self.0.insert(pixel.clone(), Picture::of(file, changes));
        Some(pixel)
    }

    /// Adds the fonts that the text in them is in to `fonts`, and what it is written with to `characters`.
    pub(super) fn said(&self, fonts: &mut BTreeSet<String>, characters: &mut BTreeSet<char>) {
        for picture in self.0.values().filter(|its| its.tells_what_to_draw()) {
            metafiles::said(&picture.file, fonts, characters);
        }
    }

    /// Puts them where `layout` has what was in their place, with the text in them in `fonts`.
    pub(super) fn put_back(&self, layout: &mut LayoutResult, fonts: &[(&str, &[u8])]) {
        // Each with how large it is, in points, and on how many places.
        let mut drawn = BTreeMap::new();
        for page in &layout.pages {
            walk(&page.elements, &mut |element, way| {
                if let PositionedElement::Image { rect, data, .. } = element
                    && let Some((pixel, picture)) = self.0.get_key_value(&data[..])
                {
                    let scale = (way.a * way.d - way.b * way.c).abs().sqrt();
                    let size = rect.width.max(rect.height) * scale;
                    let (_, _, places) = drawn.entry(&pixel[..]).or_insert((picture, size, 0_usize));
                    *places += 1;
                }
            });
        }
        let kept = drawn.values().map(|(picture, ..)| picture.pixels_kept()).collect();
        let most = most_each(kept, MOST_PIXELS_KEPT).min(MOST_PIXELS);

        let first = layout.fonts.iter().map(|font| font.id.0 + 1).max().unwrap_or(0);
        let mut letters = None;
        let mut points = 0;
        let mut told = HashMap::new();
        for (pixel, (picture, size, places)) in &drawn {
            if !picture.tells_what_to_draw() {
                continue;
            }
            let Some(letters) = letters.get_or_insert_with(|| Letters::of(fonts, first)) else {
                break;
            };
            if let Some(its) = picture.told(*size, letters, most)
                && points + its.points * places <= MOST_POINTS
            {
                points += its.points * places;
                told.insert(*pixel, its);
            }
        }
        layout
            .fonts
            .extend(letters.flatten().into_iter().flat_map(Letters::used));

        drawn.retain(|pixel, _| !told.contains_key(pixel));
        let waiting = Mutex::new(drawn.into_values().map(|(picture, ..)| picture));
        // One that takes much memory at a time.
        let large = Mutex::new(());
        thread::scope(|scope| {
            for _ in 0..thread::available_parallelism().map_or(1, usize::from).min(4) {
                scope.spawn(|| {
                    loop {
                        let Some(picture) = waiting.lock().unwrap().next() else {
                            break;
                        };
                        picture
                            .drawable
                            .get_or_init(|| picture.drawn(most, &large).map(Arc::from));
                    }
                });
            }
        });
        for page in &mut layout.pages {
            self.put_back_among(&mut Arc::make_mut(page).elements, &told);
        }
    }

    fn put_back_among(&self, elements: &mut [PositionedElement], told: &HashMap<&[u8], metafiles::Drawn>) {
        for element in elements {
            match element {
                PositionedElement::Group(group) => self.put_back_among(&mut group.children, told),
                PositionedElement::MarkedContent { children, .. } => self.put_back_among(children, told),
                PositionedElement::Image { rect, data, .. } => {
                    let Some(picture) = self.0.get(&data[..]) else {
                        continue;
                    };
                    match (told.get(&data[..]), picture.drawable.get()) {
                        (Some(its), _) => *element = its.placed(*rect),
                        (_, Some(Some(file))) => *data = file.clone(),
                        _ => *element = crossed_out(*rect),
                    }
                }
                _ => {}
            }
        }
    }
}

impl Picture {
    fn of(file: Arc<Vec<u8>>, changes: Changes) -> Self {
        let drawable = OnceLock::new();
        Self {
            file,
            changes,
            drawable,
        }
    }

    /// Whether it is no picture of pixels, but one that `metafiles.rs` draws.
    fn tells_what_to_draw(&self) -> bool {
        self.changes.tile.is_none() && metafiles::is_one(&self.file)
    }

    /// What is drawn of it where it is `size` points large, with the text in `letters`, and with no more pixels than `most`
    /// in a picture in it.
    fn told(&self, size: f64, letters: &mut Letters, most: u64) -> Option<metafiles::Drawn> {
        let change = |color| self.changes.on(color);
        let kept = |picture| {
            let (picture, goes_as_jpeg) = made_smaller(self.changes.of(picture), most);
            in_file(&picture, goes_as_jpeg)
        };
        metafiles::drawn(&self.file, size, letters, &change, &kept)
    }

    /// How many of its pixels are kept as the PDF is written, were it to go in it as large as it is.
    fn pixels_kept(&self) -> u64 {
        if let Some(tile) = self.changes.tile {
            return tile.count.into_iter().chain(tile.most).map(u64::from).product();
        }
        let is_changed = !self.changes.colors.is_empty();
        if !is_changed && goes_as_it_is(&self.file) {
            return 0;
        }
        let reader = ImageReader::new(Cursor::new(&self.file[..])).with_guessed_format().ok();
        let Some(picture) = reader.and_then(|reader| reader.into_decoder().ok()) else {
            return 0;
        };
        let pixels = of(picture.dimensions());
        let is_clear = picture.color_type().has_alpha()
            || self
                .changes
                .colors
                .iter()
                .any(|change| matches!(change, Change::Without(_)));
        if pixels >= JPEG_FROM && !is_clear { 0 } else { pixels }
    }

    /// It as the PDF can have it, with no more pixels than `most` but in a JPEG. `large` is held while one of more pixels
    /// than [`MOST_PIXELS`] is read.
    fn drawn(&self, most: u64, large: &Mutex<()>) -> Option<Vec<u8>> {
        let file = &self.file[..];
        if self.changes == Changes::default() && goes_as_it_is(file) {
            return Some(file.to_vec());
        }
        let reader = || ImageReader::new(Cursor::new(file)).with_guessed_format().ok();
        let is_large = reader()?.into_dimensions().is_ok_and(|size| of(size) > MOST_PIXELS);
        let held = is_large.then(|| large.lock());
        let Ok(mut picture) = reader()?.decode() else {
            // Some of the EMF, and of the TIFF. Not one too large to be read, which is as large there.
            let is_drawn = !is_large && classify_image_draw(file, "") == ImageDrawClass::Drawn;
            return is_drawn.then(|| file.to_vec());
        };
        if let Some(tile) = self.changes.tile {
            picture = tile.of(&picture);
        }
        let (picture, goes_as_jpeg) = made_smaller(self.changes.of(picture), most);
        drop(held);
        in_file(&picture, goes_as_jpeg)
    }
}

/// `picture` with no more pixels than the PDF has room for, `most` but in a JPEG, and whether it goes there as one.
fn made_smaller(picture: DynamicImage, most: u64) -> (DynamicImage, bool) {
    let mut picture: DynamicImage = if picture.color().has_alpha() {
        let picture = picture.into_rgba8();
        if picture.pixels().all(|pixel| pixel[3] == u8::MAX) {
            DynamicImage::from(picture).into_rgb8().into()
        } else {
            picture.into()
        }
    } else {
        picture.into_rgb8().into()
    };
    let is_clear = picture.color().has_alpha();
    let pixels = of((picture.width(), picture.height()));
    let goes_as_jpeg = !is_clear && pixels >= JPEG_FROM.min(most);
    let room = if goes_as_jpeg { MOST_PIXELS } else { most };
    if pixels > room {
        let scale = (room as f64 / pixels as f64).sqrt();
        let [width, height] = [picture.width(), picture.height()].map(|side| (f64::from(side) * scale) as u32);
        picture = picture.thumbnail_exact(width.max(1), height.max(1));
    }
    (picture, goes_as_jpeg)
}

/// The file of `picture` that goes in the PDF.
fn in_file(picture: &DynamicImage, goes_as_jpeg: bool) -> Option<Vec<u8>> {
    let jpeg = goes_as_jpeg.then(|| {
        let mut file = Vec::new();
        let made = picture.write_with_encoder(JpegEncoder::new_with_quality(&mut file, 95));
        made.is_ok().then_some(file)
    });
    // A JPEG cannot be as long as any picture.
    jpeg.flatten().or_else(|| written(picture, ImageFormat::Png))
}

impl Changes {
    /// `picture` with its colors changed.
    fn of(&self, picture: DynamicImage) -> DynamicImage {
        if self.colors.is_empty() {
            return picture;
        }
        let mut its = picture.into_rgba8();
        for pixel in its.pixels_mut() {
            pixel.0 = self.on(pixel.0);
        }
        its.into()
    }

    fn on(&self, color: [u8; 4]) -> [u8; 4] {
        self.colors.iter().fold(color, |color, change| change.on(color))
    }
}

impl Change {
    /// What `node`, in a picture's blip, does to it.
    fn of(node: Node, colors: &Colors) -> Option<Self> {
        let color = |node: Node| Some(colors.color(node, None)?.components());
        let part = |name: &str| (number(node, name).unwrap_or(0.) / 100.) as i32;
        match node.tag_name().name() {
            "grayscl" => Some(Self::Grey),
            "biLevel" => Some(Self::BlackAndWhite((number(node, "thresh")? / 100_000. * 255.) as u8)),
            "duotone" => {
                let mut its = node.children().filter(Node::is_element);
                Some(Self::Between([color(its.next()?)?, color(its.next()?)?]))
            }
            "clrChange" => {
                let [from, to] = ["clrFrom", "clrTo"].map(|its| child(node, its)?.first_element_child());
                let is_clear = child(to?, "alpha").and_then(|its| number(its, "val")) == Some(0.);
                is_clear.then_some(Self::Without(color(from?)?))
            }
            "lum" => Some(Self::Lighter([part("bright"), part("contrast")])),
            _ => None,
        }
    }

    fn on(self, [red, green, blue, alpha]: [u8; 4]) -> [u8; 4] {
        let light = [(red, 299), (green, 587), (blue, 114)].map(|(its, part)| u32::from(its) * part);
        let light = (light.into_iter().sum::<u32>() / 1000) as u8;
        let its = match self {
            Self::Grey => [light; 3],
            Self::BlackAndWhite(from) => [if light >= from { u8::MAX } else { 0 }; 3],
            Self::Between([dark, bright]) => [0, 1, 2].map(|at| {
                let [dark, bright] = [dark[at], bright[at]].map(f64::from);
                (dark + (bright - dark) * f64::from(light) / 255.).round() as u8
            }),
            Self::Without(color) if color == [red, green, blue] => return [red, green, blue, 0],
            Self::Without(_) => [red, green, blue],
            Self::Lighter([bright, contrast]) => {
                // What PowerPoint calls a washout: a watermark, still seen behind the text.
                let bright = if [bright, contrast] == [700, -700] { 500 } else { bright };
                let [bright, contrast] = [bright, contrast].map(|its| f64::from(its) / 1000.);
                let slope = if contrast < 0. {
                    1. + contrast
                } else {
                    1. / (1. - contrast).max(0.01)
                };
                [red, green, blue].map(|its| {
                    let its = (f64::from(its) / 255. - 0.5) * slope + 0.5 + bright;
                    (its.clamp(0., 1.) * 255.).round() as u8
                })
            }
        };
        let [red, green, blue] = its;
        [red, green, blue, alpha]
    }
}

impl Tile {
    /// The larger picture of `count` of these.
    fn of(self, picture: &DynamicImage) -> DynamicImage {
        let size = [picture.width(), picture.height()];
        let [left, top, right, bottom] = self.cut.map(|its| f64::from(its) / 100_000.);
        let [(x, width), (y, height)] = [(0, left, right), (1, top, bottom)].map(|(at, before, after)| {
            let whole = f64::from(size[at]);
            let from = ((whole * before) as u32).min(size[at] - 1);
            let long = (whole * (1. - before - after)).round() as u32;
            (from, long.clamp(1, size[at] - from))
        });
        let one = picture.crop_imm(x, y, width, height);
        let [width, height] =
            [(width, 0), (height, 1)].map(|(side, at)| side.min(self.most[at]).min(MOST_TILED / self.count[at]));
        let one = one.resize_exact(width, height, FilterType::Triangle).into_rgba8();
        let [across, down] = self.count;
        let on = |at: u32, side: u32, flips: bool| {
            let its = at % side;
            if flips && at / side % 2 == 1 {
                side - 1 - its
            } else {
                its
            }
        };
        RgbaImage::from_fn(width * across, height * down, |x, y| -> Rgba<u8> {
            *one.get_pixel(on(x, width, self.flips[0]), on(y, height, self.flips[1]))
        })
        .into()
    }
}

/// How large a slide is, in points.
fn slide_size(package: &OpcPackage) -> Option<[f64; 2]> {
    let deck = text(package, &package.main_document_part()?)?;
    let deck = Document::parse(&deck).ok()?;
    let size = at(deck.root_element(), &["sldSz"])?;
    Some([number(size, "cx")?, number(size, "cy")?].map(|side| side / 12_700.))
}

/// The least that a side of a picture is where many are laid over a place of `size`: as large as leaves no more than some
/// 2000 there. rpptx has room for 4096.
fn least_tile(size: [f64; 2]) -> f64 {
    (size[0] * size[1] / 2000.).sqrt().max(LEAST_TILE)
}

/// How far in `rect` tells to begin at the left, the top, the right and the bottom, in parts of the whole.
pub(super) fn edges(rect: Option<Node>) -> [f64; 4] {
    ["l", "t", "r", "b"].map(|side| rect.and_then(|its| number(its, side)).unwrap_or(0.) / 100_000.)
}

/// Whether nothing is left of a picture after what `cut` cuts off it. rpptx draws no slide at all of a deck with one.
fn is_all(cut: Node) -> bool {
    let [left, top, right, bottom] = edges(Some(cut)).map(|its| its.max(0.));
    left + right >= 1. || top + bottom >= 1.
}

/// Tells where the picture of `fill` is, if it is larger than its place or smaller, by the part of it that is seen: rpptx
/// takes what is less than nothing for nothing, and so draws one of another shape as wide and as high as its place.
fn stretched(prefix: &str, fill: Node) -> Edits {
    let [cut, stretch] = ["srcRect", "stretch"].map(|name| child(fill, name));
    let told = [cut, stretch.and_then(|its| child(its, "fillRect"))].map(edges);
    let [across, down] = [0, 1].map(|at| seen(told.map(|its| [its[at], its[at + 2]])));
    let its = [0, 1].map(|at| [across[at][0], down[at][0], across[at][1], down[at][1]]);
    let Some(place) = stretch.or(cut).filter(|_| its != told) else {
        return Edits::new();
    };
    let [cut_off, inside] = its.map(|its| {
        let [left, top, right, bottom] = its.map(|its| (its * 100_000.).round());
        format!(r#"l="{left}" t="{top}" r="{right}" b="{bottom}""#)
    });
    let made = format!("<{prefix}srcRect {cut_off}/><{prefix}stretch><{prefix}fillRect {inside}/></{prefix}stretch>");
    let mut edits = vec![(place.range(), made)];
    if stretch.is_some() {
        edits.extend(cut.map(|its| (its.range(), String::new())));
    }
    edits
}

/// How much of a picture is cut off along a side, before and after, and how much of its place it leaves there: neither
/// less than nothing, but with the same of it seen where it was.
fn seen([cut, place]: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    let left = |[before, after]: [f64; 2]| 1. - before - after;
    // How much of the picture there is in as much of the place.
    let each = left(cut) / left(place);
    let more = [0, 1].map(|at| (-place[at]).max(-cut[at] / each).max(0.));
    let its = [
        [0, 1].map(|at| cut[at] + more[at] * each),
        [0, 1].map(|at| place[at] + more[at]),
    ];
    // Nothing of it would be seen: all of it is, then.
    let is_seen = its.iter().all(|its| left(*its) > 0.0001);
    if is_seen { its } else { [[0.; 2]; 2] }
}

/// How the picture in `file` is laid side by side in `fill` as `tile` tells: as many together, if one is less than
/// `least` on a side, and how many times what it takes the place of, a pixel, that is across and down. None if it has no
/// size.
fn tiled(file: &[u8], fill: Node, tile: Node, least: f64) -> Option<(Option<Tile>, [f64; 2])> {
    let mut picture = oxml_media::probe(file)?;
    if let Some(dpi) = number(fill, "dpi").filter(|dpi| *dpi > 0.) {
        (picture.dpi_x, picture.dpi_y) = (Some(dpi), Some(dpi));
    }
    let size = picture.native_size(96.)?;
    let size = [(size.width_emu, "sx"), (size.height_emu, "sy")]
        .map(|(side, scale)| side as f64 / 12_700. * number(tile, scale).unwrap_or(100_000.) / 100_000.);
    // Less than this is a color, to the eye.
    if size.iter().any(|side| *side < 0.1) {
        return None;
    }
    // A pixel is 3/4 of a point.
    if size.iter().all(|side| *side >= least) {
        return Some((None, size.map(|side| side / 0.75)));
    }
    let flip = tile.attribute("flip").unwrap_or_default();
    let flips = ["x", "y"].map(|way| flip.contains(way));
    let count = [0, 1].map(|at| {
        let count = (least / size[at]).ceil().clamp(1., 1e9) as u32;
        match (count, flips[at]) {
            (_, true) => count.next_multiple_of(2),
            // With one of them in the middle, where they are laid from there.
            (_, false) => count | 1,
        }
    });
    let cut = child(fill, "srcRect");
    let cut = ["l", "t", "r", "b"].map(|side| cut.and_then(|its| number(its, side)).unwrap_or(0.).max(0.) as i32);
    let most = size.map(|side| (side * 4.).ceil() as u32);
    let scale = [0, 1].map(|at| size[at] * f64::from(count[at]) / 0.75);
    // In a place so large, fewer of them that are each larger look the same.
    let count = count.map(|its| its.min(MOST_TILED / 2 - its % 2));
    Some((
        Some(Tile {
            cut,
            most,
            count,
            flips,
        }),
        scale,
    ))
}

/// The XML for `tile` after [`tiled`]: over the whole of its place if that gave nothing.
fn laid_out(prefix: &str, tile: Node, together: Option<Tile>, scale: Option<[f64; 2]>) -> String {
    let Some([across, down]) = scale.map(|scale| scale.map(|its| (its * 100_000.).min(MOST_SCALE))) else {
        return format!("<{prefix}stretch><{prefix}fillRect/></{prefix}stretch>");
    };
    let its = |name: &str, or: &'static str| tile.attribute(name).unwrap_or(or).to_owned();
    let flip = if together.is_some() {
        "none".to_owned()
    } else {
        its("flip", "none")
    };
    let [x, y, align] = [its("tx", "0"), its("ty", "0"), its("algn", "tl")];
    format!(r#"<{prefix}tile tx="{x}" ty="{y}" sx="{across:.0}" sy="{down:.0}" flip="{flip}" algn="{align}"/>"#)
}

/// The most that each of `sizes` can be for all of them together to be `room` at the most.
fn most_each(mut sizes: Vec<u64>, mut room: u64) -> u64 {
    sizes.sort_unstable();
    for (at, size) in sizes.iter().enumerate() {
        let each = room / (sizes.len() - at) as u64;
        if *size > each {
            return each;
        }
        room -= size;
    }
    u64::MAX
}

fn of((width, height): (u32, u32)) -> u64 {
    u64::from(width) * u64::from(height)
}

pub(super) fn written(picture: &DynamicImage, format: ImageFormat) -> Option<Vec<u8>> {
    let mut file = Cursor::new(Vec::new());
    picture.write_to(&mut file, format).ok()?;
    Some(file.into_inner())
}

/// Whether `file` is a JPEG that the PDF can have as it is, where each has 3 colors of 8 bits.
fn goes_as_it_is(file: &[u8]) -> bool {
    if !file.starts_with(&[0xFF, 0xD8]) {
        return false;
    }
    let mut at = 2;
    while let Some(&[0xFF, marker, high, low, ..]) = file.get(at..) {
        match marker {
            // How many bits each color has, the height and the width in 2 bytes each, and how many colors there are.
            0xC0..=0xC2 => {
                let Some(&[bits, y1, y0, x1, x0, colors]) = file.get(at + 4..at + 10) else {
                    return false;
                };
                let [height, width] = [[y1, y0], [x1, x0]].map(|side| u64::from(u16::from_be_bytes(side)));
                return bits == 8 && colors == 3 && (1..=MOST_PIXELS).contains(&(height * width));
            }
            // Those of the kinds few read.
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => return false,
            0xFF => at += 1,
            _ => at += 2 + usize::from(u16::from_be_bytes([high, low])),
        }
    }
    false
}

/// What is in the place of a picture that nothing here reads, as an SVG: its frame, crossed out.
fn crossed_out(place: Rect) -> PositionedElement {
    let [left, right] = [place.x, place.x + place.width];
    let [top, bottom] = [place.y, place.y + place.height];
    let line = |[x, y, to_x, to_y]: [f64; 4]| PositionedElement::Line {
        start: Point { x, y },
        end: Point { x: to_x, y: to_y },
        width: 1.,
        // Seen on a light slide and on a dark one.
        color: Color {
            r: 0.5,
            g: 0.5,
            b: 0.5,
            a: 1.,
        },
        dash_pattern: None,
    };
    let lines = [
        [left, top, right, top],
        [right, top, right, bottom],
        [right, bottom, left, bottom],
        [left, bottom, left, top],
        [left, top, right, bottom],
        [right, top, left, bottom],
    ];
    PositionedElement::Group(GroupElement {
        transform: Transform::IDENTITY,
        clip: None,
        opacity: 1.,
        effects: Vec::new(),
        children: lines.map(line).into(),
    })
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const PICTURE: &str = "/ppt/media/image1.png";

    fn deck() -> OpcPackage {
        let deck = include_bytes!("../../../../tests/fixtures/slides/deck.pptx");
        OpcPackage::from_reader(Cursor::new(&deck[..])).unwrap()
    }

    fn as_it_is(file: Vec<u8>) -> Picture {
        Picture::of(Arc::new(file), Changes::default())
    }

    // It would be drawn at its full size, over and over, before its slide is.
    #[test]
    fn rpptx_has_one_pixel_in_the_place_of_a_picture() {
        let mut package = deck();
        let pictures = Pictures::taken_from(&mut package);
        let pixel = image::load_from_memory(package.get_part(PICTURE).unwrap()).unwrap();
        assert_eq!((pixel.width(), pixel.height()), (1, 1));
        let file = deck().get_part_shared(PICTURE).cloned();
        assert_eq!(pictures.0.into_values().map(|picture| picture.file).next(), file);
    }

    #[test]
    fn a_picture_goes_in_the_pdf_as_large_as_it_can() {
        let of = |picture: DynamicImage, most_clear: u64| {
            let file = written(&picture, ImageFormat::Png).unwrap();
            let file = as_it_is(file).drawn(most_clear, &Mutex::new(())).unwrap();
            let format = image::guess_format(&file).unwrap();
            (format, image::load_from_memory(&file).unwrap())
        };
        let clear = |alpha: u8| DynamicImage::from(RgbaImage::from_pixel(200, 50, Rgba([255, 0, 0, alpha])));

        let (format, picture) = of(clear(128), 2500);
        assert_eq!((format, picture.width(), picture.height()), (ImageFormat::Png, 100, 25));
        assert_eq!(picture.into_rgba8().get_pixel(50, 12), &Rgba([255, 0, 0, 128]));
        // Nothing can be seen through this one.
        let (_, picture) = of(clear(255), 2500);
        assert_eq!((picture.width(), picture.color().has_alpha()), (200, false));

        let (format, picture) = of(RgbImage::new(2048, 512).into(), 2500);
        assert_eq!(
            (format, picture.width(), picture.height()),
            (ImageFormat::Jpeg, 2048, 512)
        );
        // Longer than a JPEG can be.
        let (format, picture) = of(RgbImage::new(70_000, 16).into(), 2500);
        assert_eq!((format, picture.width()), (ImageFormat::Png, 70_000));
    }

    // The PDF is written with the pixels of all those that are no JPEG in the memory.
    #[test]
    fn the_many_pictures_of_a_deck_take_no_more_memory_together_than_the_few_of_another() {
        assert_eq!(most_each(vec![5, 5, 5], 20), u64::MAX, "there is room for all");
        assert_eq!(most_each(vec![100, 1, 100, 3], 24), 10, "the small ones leave theirs");
        assert_eq!(most_each(Vec::new(), 24), u64::MAX);

        let file = |picture: DynamicImage, format| written(&picture, format).unwrap();
        let clear = file(RgbaImage::new(2000, 1000).into(), ImageFormat::Png);
        let screenshot = file(RgbImage::new(1000, 1000).into(), ImageFormat::Png);
        let photo = file(RgbImage::new(2000, 1000).into(), ImageFormat::Png);
        let jpeg = file(RgbImage::new(1000, 1000).into(), ImageFormat::Jpeg);
        let kept = [&clear, &screenshot, &photo, &jpeg].map(|file| as_it_is(file.clone()).pixels_kept());
        assert_eq!(kept, [2_000_000, 1_000_000, 0, 0]);
        // Of a manual of hundreds of screenshots, each with less of its own than it has pixels.
        let its = as_it_is(screenshot).drawn(400_000, &Mutex::new(())).unwrap();
        assert_eq!(image::guess_format(&its).unwrap(), ImageFormat::Jpeg);
    }

    // As many of it as cover that would be a picture of hundreds of millions of pixels.
    #[test]
    fn a_small_picture_over_a_place_that_is_miles_wide_is_not_made_into_one_as_large() {
        let picture = DynamicImage::from(RgbImage::new(4, 4));
        let file = written(&picture, ImageFormat::Png).unwrap();
        let document = Document::parse(r#"<blipFill><tile flip="x"/></blipFill>"#).unwrap();
        let fill = document.root_element();
        let (tile, scale) = tiled(&file, fill, child(fill, "tile").unwrap(), 16_000.).unwrap();
        // It is over as much of that place.
        assert!(scale.iter().all(|pixels| pixels * 0.75 >= 16_000.), "{scale:?}");
        let picture = tile.unwrap().of(&picture);
        assert!(picture.width() <= 4096 && picture.height() <= 4096);
    }

    // It would take all the memory there is as its slide is drawn.
    #[test]
    fn a_picture_too_large_to_be_read_is_not_put_in_the_pdf() {
        let mut file = written(&RgbImage::new(40, 20).into(), ImageFormat::Jpeg).unwrap();
        let size = file.windows(4).position(|size| size == [0, 20, 0, 40]).unwrap();
        file[size..size + 4].fill(0xFF);
        assert!(as_it_is(file).drawn(MOST_PIXELS, &Mutex::new(())).is_none());
    }

    #[test]
    fn a_jpeg_goes_in_the_pdf_as_it_is() {
        let picture = DynamicImage::from(RgbImage::new(40, 20));
        let file = written(&picture, ImageFormat::Jpeg).unwrap();
        // As a camera leaves it, with what it knows of the picture before the picture.
        let of_camera = [&file[..2], &[0xFF, 0xE1, 0, 8, 0xFF, 0xC0, 0, 0, 0, 0], &file[2..]].concat();
        assert!(goes_as_it_is(&file) && goes_as_it_is(&of_camera));

        let grey = written(&picture.to_luma8().into(), ImageFormat::Jpeg).unwrap();
        assert!(!goes_as_it_is(&grey));
        for end in 0..=file.len() {
            goes_as_it_is(&file[..end]);
        }
    }
}

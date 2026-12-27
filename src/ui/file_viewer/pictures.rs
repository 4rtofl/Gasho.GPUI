// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures of a pptx, kept from rpptx until it has laid out where they are (`powerpoint.rs`). On the way it
//! draws each one at its full size, over again for each slide it is on, which takes minutes for a deck of photographs;
//! and it leaves those its PDF cannot have out of it, without a word: a GIF, or a JPEG in greys, say.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage};
use oxml_layout::output::walk;
use oxml_layout::{Color, GroupElement, LayoutResult, Point, PositionedElement, Rect, Transform};
use oxml_pdf::{ImageDrawClass, classify_image_draw};
use rpptx::OpcPackage;

/// The most pixels of a picture in the PDF: a larger one is made smaller.
const MOST_PIXELS: u64 = 4096 * 4096;
/// The most of all those that go in the PDF as anything but a JPEG: it is written with every pixel of these in the memory.
const MOST_PIXELS_KEPT: u64 = 8 * MOST_PIXELS;
/// From how many pixels on a picture that cannot be seen through goes in the PDF as a JPEG: from fewer where there are so
/// many that they do not all have the room for that.
const JPEG_FROM: u64 = 1024 * 1024;

/// The pictures of a pptx, by the file of one pixel that is in the place of each.
#[derive(Default)]
pub(super) struct Pictures(HashMap<Vec<u8>, Picture>);

struct Picture {
    file: Arc<Vec<u8>>,
    /// The file that goes in the PDF, or none for a picture that nothing here reads.
    drawable: OnceLock<Option<Arc<[u8]>>>,
}

impl Pictures {
    /// Takes the pictures out of `package`, each of which has one of a pixel in its place from then on.
    pub(super) fn taken_from(package: &mut OpcPackage) -> Self {
        // How many times one laid side by side is there goes by its size: these are left.
        let (mut parts, mut tiles) = (BTreeSet::new(), BTreeSet::new());
        for (from, relationships) in &package.part_rels {
            let tiled = package.get_part(from).map(tiled).unwrap_or_default();
            for picture in &relationships.items {
                if picture.rel_type.ends_with("/image") {
                    let part = OpcPackage::resolve_rel_target(from, &picture.target);
                    let of = if tiled.contains(&picture.id) {
                        &mut tiles
                    } else {
                        &mut parts
                    };
                    of.insert(part);
                }
            }
        }
        let mut pictures = HashMap::new();
        for (at, part) in parts.difference(&tiles).enumerate() {
            let Some(file) = package.get_part_shared(part).cloned() else {
                continue;
            };
            let [_, red, green, blue] = (at as u32).to_be_bytes();
            let pixel = RgbImage::from_pixel(1, 1, Rgb([red, green, blue]));
            let Some(pixel) = written(&pixel.into(), ImageFormat::Png) else {
                continue;
            };
            package.set_part(part, pixel.clone());
            package.content_types.add_override(part, "image/png");
            let drawable = OnceLock::new();
            pictures.insert(pixel, Picture { file, drawable });
        }
        Self(pictures)
    }

    /// Puts them where `layout` has what was in their place.
    pub(super) fn put_back(&self, layout: &mut LayoutResult) {
        let mut drawn = BTreeMap::new();
        for page in &layout.pages {
            walk(&page.elements, &mut |element, _| {
                if let PositionedElement::Image { data, .. } = element
                    && let Some((pixel, picture)) = self.0.get_key_value(&data[..])
                {
                    drawn.insert(pixel, picture);
                }
            });
        }
        let kept = drawn.values().map(|picture| pixels_kept(&picture.file)).collect();
        let most = most_each(kept, MOST_PIXELS_KEPT).min(MOST_PIXELS);
        let waiting = Mutex::new(drawn.into_values());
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
                            .get_or_init(|| drawable(&picture.file, most, &large).map(Arc::from));
                    }
                });
            }
        });
        for page in &mut layout.pages {
            self.put_back_among(&mut Arc::make_mut(page).elements);
        }
    }

    fn put_back_among(&self, elements: &mut [PositionedElement]) {
        for element in elements {
            match element {
                PositionedElement::Group(group) => self.put_back_among(&mut group.children),
                PositionedElement::MarkedContent { children, .. } => self.put_back_among(children),
                PositionedElement::Image { rect, data, .. } => {
                    let Some(picture) = self.0.get(&data[..]) else {
                        continue;
                    };
                    match picture.drawable.get() {
                        Some(Some(file)) => *data = file.clone(),
                        _ => *element = crossed_out(*rect),
                    }
                }
                _ => {}
            }
        }
    }
}

/// The ids of the pictures that the part `xml` lays side by side.
fn tiled(xml: &[u8]) -> BTreeSet<String> {
    let mut tiled = BTreeSet::new();
    let mut last = None;
    for tag in String::from_utf8_lossy(xml).split('<') {
        // Without what is before its 「:」, which a file may call as it likes.
        let name = tag.split([' ', '/', '>', '\n', '\r', '\t']).next().unwrap_or_default();
        match name.rsplit(':').next() {
            Some("blip") => {
                last = (tag.split_once(":embed=\"")).and_then(|(_, id)| Some(id.split('"').next()?.to_owned()));
            }
            Some("tile") => tiled.extend(last.take()),
            _ => {}
        }
    }
    tiled
}

/// How many pixels of the picture in `file` are kept as the PDF is written, were it to go in it as large as it is.
fn pixels_kept(file: &[u8]) -> u64 {
    if goes_as_it_is(file) {
        return 0;
    }
    let reader = ImageReader::new(Cursor::new(file)).with_guessed_format().ok();
    let Some(picture) = reader.and_then(|reader| reader.into_decoder().ok()) else {
        return 0;
    };
    let pixels = of(picture.dimensions());
    let is_jpeg = pixels >= JPEG_FROM && !picture.color_type().has_alpha();
    if is_jpeg { 0 } else { pixels }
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

/// The picture in `file` as the PDF can have it, with no more pixels than `most` but in a JPEG. `large` is held while one
/// of more pixels than [`MOST_PIXELS`] is read.
fn drawable(file: &[u8], most: u64, large: &Mutex<()>) -> Option<Vec<u8>> {
    if goes_as_it_is(file) {
        return Some(file.to_vec());
    }
    let reader = || ImageReader::new(Cursor::new(file)).with_guessed_format().ok();
    let is_large = reader()?.into_dimensions().is_ok_and(|size| of(size) > MOST_PIXELS);
    let held = is_large.then(|| large.lock());
    let Ok(picture) = reader()?.decode() else {
        // Some of the EMF, and of the TIFF. Not one too large to be read, which is as large there.
        let is_drawn = !is_large && classify_image_draw(file, "") == ImageDrawClass::Drawn;
        return is_drawn.then(|| file.to_vec());
    };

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
    drop(held);

    let jpeg = goes_as_jpeg.then(|| {
        let mut file = Vec::new();
        let made = picture.write_with_encoder(JpegEncoder::new_with_quality(&mut file, 95));
        made.is_ok().then_some(file)
    });
    // A JPEG cannot be as long as any picture.
    jpeg.flatten().or_else(|| written(&picture, ImageFormat::Png))
}

fn written(picture: &DynamicImage, format: ImageFormat) -> Option<Vec<u8>> {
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

/// What is in the place of a picture that nothing here reads, as a WMF: its frame, crossed out.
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
        let deck = include_bytes!("../../../tests/fixtures/slides/deck.pptx");
        OpcPackage::from_reader(Cursor::new(&deck[..])).unwrap()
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
    fn a_picture_laid_side_by_side_is_told_from_the_others() {
        let xml = r#"<p:bg><a:blipFill><a:blip r:embed="rId2"><a:lum/></a:blip><a:tile tx="0"/></a:blipFill></p:bg>
            <p:pic><p:blipFill><a:blip r:embed="rId3"/><a:stretch/></p:blipFill></p:pic>
            <x:blipFill><x:blip
                y:embed="rId4"/><x:tile/></x:blipFill>"#;
        assert_eq!(
            tiled(xml.as_bytes()),
            BTreeSet::from(["rId2", "rId4"].map(String::from))
        );
    }

    #[test]
    fn a_picture_goes_in_the_pdf_as_large_as_it_can() {
        let of = |picture: DynamicImage, most_clear: u64| {
            let file = written(&picture, ImageFormat::Png).unwrap();
            let file = drawable(&file, most_clear, &Mutex::new(())).unwrap();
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
        let kept = [&clear, &screenshot, &photo, &jpeg].map(|file| pixels_kept(file));
        assert_eq!(kept, [2_000_000, 1_000_000, 0, 0]);
        // Of a manual of hundreds of screenshots, each with less of its own than it has pixels.
        let its = drawable(&screenshot, 400_000, &Mutex::new(())).unwrap();
        assert_eq!(image::guess_format(&its).unwrap(), ImageFormat::Jpeg);
    }

    // It would take all the memory there is as its slide is drawn.
    #[test]
    fn a_picture_too_large_to_be_read_is_not_put_in_the_pdf() {
        let mut file = written(&RgbImage::new(40, 20).into(), ImageFormat::Jpeg).unwrap();
        let size = file.windows(4).position(|size| size == [0, 20, 0, 40]).unwrap();
        file[size..size + 4].fill(0xFF);
        assert!(drawable(&file, MOST_PIXELS, &Mutex::new(())).is_none());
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

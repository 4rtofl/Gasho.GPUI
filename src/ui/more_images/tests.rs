// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 of 4rtofl/Gasho.GPUI#695, for what is read of a file. The pictures are of four colors: red and green
//! over blue and yellow.

use super::*;

const CROPPED_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/cropped.avif");
const DEEP_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/deep.avif");
const GRAY_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/gray.avif");
const PLAIN_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/plain.avif");
const TILES_CLEAR_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/tiles-clear.avif");
const PNG_ICO: &[u8] = include_bytes!("../../../tests/fixtures/images/png.ico");
const CLEAR_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/clear.avif");
const TILES_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/tiles.avif");
const TURNED_AVIF: &[u8] = include_bytes!("../../../tests/fixtures/images/turned.avif");
const UPRIGHT_HEIC: &[u8] = include_bytes!("../../../tests/fixtures/images/upright.heic");
const SIZES_ICO: &[u8] = include_bytes!("../../../tests/fixtures/images/sizes.ico");
const TWO_PAGES_TIFF: &[u8] = include_bytes!("../../../tests/fixtures/images/two-pages.tiff");

const RED: [u8; 4] = [0, 0, 255, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [255, 0, 0, 255];
const YELLOW: [u8; 4] = [0, 255, 255, 255];

fn read_as(mime: &str, bytes: &[u8]) -> Option<MediaEntry> {
    read(mime, bytes, &SvgRenderer::new(Arc::new(())))
}

fn image(mime: &str, bytes: &[u8]) -> Arc<RenderImage> {
    match read_as(mime, bytes) {
        Some(MediaEntry::Loaded(image)) => image,
        _ => panic!("not read"),
    }
}

/// How large it is, and its colors near its corners: at the left and the right of its top, then of its bottom.
fn seen(image: &RenderImage) -> ((i32, i32), [[u8; 4]; 4]) {
    let size = image.size(0);
    let (width, height) = (size.width.0 as usize, size.height.0 as usize);
    let bytes = image.as_bytes(0).expect("a frame");
    let at = |x: usize, y: usize| {
        let at = (y * width + x) * 4;
        [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
    };
    let (right, bottom) = (width - 3, height - 3);
    (
        (size.width.0, size.height.0),
        [at(2, 2), at(right, 2), at(2, bottom), at(right, bottom)],
    )
}

/// Within what is lost of a color as it is written.
fn assert_seen(image: &RenderImage, size: (i32, i32), corners: [[u8; 4]; 4]) {
    let (is, colors) = seen(image);
    assert_eq!(is, size);
    for (color, corner) in colors.iter().zip(&corners) {
        let close = color.iter().zip(corner).all(|(a, b)| a.abs_diff(*b) <= 6);
        assert!(close, "{colors:?} for {corners:?}");
    }
}

/// 完了の条件 1: an AVIF, see-through where it is, turned and mirrored as it says, and in tiles.
#[test]
fn an_avif_is_drawn_as_it_is_to_be_seen() {
    let clear = |color: [u8; 4]| [color[0], color[1], color[2], 64];
    let corners = [RED, clear(GREEN), BLUE, clear(YELLOW)];
    assert_seen(&image("image/avif", CLEAR_AVIF), (48, 32), corners);
    // A quarter to the left, then its left at its right.
    let corners = [YELLOW, GREEN, BLUE, RED];
    assert_seen(&image("image/avif", TURNED_AVIF), (32, 48), corners);
    assert_seen(&image("image/avif", TILES_AVIF), (128, 128), [RED, GREEN, BLUE, YELLOW]);
}

/// Written as most are: its colors kept for every 2 by 2 pixels (4:2:0), or for every 2 across at 10 bits (4:2:2), by the
/// shares of BT.709 and of BT.2020, neither from end to end; and one of no colors. The first is cropped before it is
/// turned.
#[test]
fn an_avif_is_drawn_in_its_colors_however_they_are_kept() {
    let corners = [GREEN, YELLOW, RED, BLUE];
    assert_seen(&image("image/avif", CROPPED_AVIF), (32, 48), corners);
    assert_seen(&image("image/avif", DEEP_AVIF), (48, 32), [RED, GREEN, BLUE, YELLOW]);
    let [dark, light] = [[64, 64, 64, 255], [200, 200, 200, 255]];
    assert_seen(&image("image/avif", GRAY_AVIF), (48, 32), [dark, light, dark, light]);
}

/// Where neither the file nor its picture says how its colors were made, they are of BT.601; the picture alone says that
/// they do not go from end to end.
#[test]
fn an_avif_that_does_not_say_how_its_colors_were_made_is_drawn_in_them() {
    assert_seen(&image("image/avif", PLAIN_AVIF), (48, 32), [RED, GREEN, BLUE, YELLOW]);
}

/// One whose colors are made in a way that is not known here (ICtCp) is not drawn in others.
#[cfg(not(target_os = "macos"))]
#[test]
fn an_avif_whose_colors_are_not_known_is_said_not_to_be_read() {
    let mut file = DEEP_AVIF.to_vec();
    let at = file.windows(4).position(|name| name == b"nclx").expect("its colors");
    assert_eq!(file[at + 8..at + 10], [0, 9]);
    file[at + 9] = 14;
    assert!(said_broken("image/avif", &file));
}

/// A word of metadata with nothing in it (ITU-T T.35), at which rav1d would stop the app.
#[test]
fn an_avif_with_broken_metadata_is_drawn() {
    let mut file = PLAIN_AVIF.to_vec();
    let find = |name: &[u8; 4]| file.windows(4).position(|at| at == name).expect("its box");
    let (places, data) = (find(b"iloc"), find(b"mdat"));
    // How long its picture is, and what it is in.
    for size in [places + 22, data - 4] {
        file[size + 3] += 4;
    }
    // After the mark of a picture, of 2 bytes, and the header of the sequence, which says how long it is.
    let header = data + 4 + 2;
    let after = header + 2 + usize::from(file[header + 1]);
    file.splice(after..after, [0x2a, 2, 4, 0x80]);
    assert_seen(&image("image/avif", &file), (48, 32), [RED, GREEN, BLUE, YELLOW]);
}

/// What rav1d is given of an AVIF.
#[cfg(not(target_os = "macos"))]
#[test]
fn rav1d_is_given_the_parts_a_picture_is_made_of() {
    let mark: &[u8] = &[0x12, 0];
    let header: &[u8] = &[0x0a, 1, 7];
    let metadata: &[u8] = &[0x2a, 2, 4, 0x80];
    let extended: &[u8] = &[0x36, 0, 1, 7];
    // How long it is takes two bytes, and of the last is not said.
    let long: &[u8] = &[&[0x32_u8, 0x80, 1][..], &[7; 128]].concat();
    let last: &[u8] = &[0x30, 7];
    let parts = [mark, header, metadata, extended, long, last].concat();
    assert_eq!(avif::pictured(&parts), [mark, header, extended, long, last].concat());
    // Up to where they break: at a part longer than what there is, and at one whose length has no end.
    assert_eq!(avif::pictured(&[0x12, 0, 0x32, 9, 7]), mark);
    assert_eq!(avif::pictured(&[mark, &[0x32], &[0xff; 20]].concat()), mark);
    assert!(avif::pictured(b"").is_empty());
    // No more frames than the layers of a picture take: a broken file may have any number that are not seen.
    let hidden = [mark, header, &extended.repeat(1000)].concat();
    assert_eq!(avif::pictured(&hidden), [mark, header, &extended.repeat(8)].concat());
}

/// Neither is a broken file: one whose main brand is that of any image in boxes, and one in tiles that is see-through. The
/// alpha of that is in tiles too, which macOS alone draws.
#[test]
fn an_avif_of_another_brand_or_of_tiles_that_are_see_through_is_drawn() {
    let mut file = CLEAR_AVIF.to_vec();
    file[8..12].copy_from_slice(b"mif1");
    assert_eq!(seen(&image("image/avif", &file)).0, (48, 32));
    let alpha = if cfg!(target_os = "macos") { 64 } else { 255 };
    let clear = |color: [u8; 4]| [color[0], color[1], color[2], alpha];
    let corners = [RED, clear(GREEN), BLUE, clear(YELLOW)];
    assert_seen(&image("image/avif", TILES_CLEAR_AVIF), (128, 128), corners);
}

/// One that says it is in four columns of tiles, and has those of two, is not drawn with some of it black.
#[test]
fn an_avif_without_all_its_tiles_is_said_not_to_be_read() {
    let mut file = TILES_AVIF.to_vec();
    // Of 2 rows and 2 columns, each less 1, and of 128 by 128 pixels.
    let grid: &[u8] = &[0, 0, 1, 1, 0, 128, 0, 128];
    let at = file.windows(grid.len()).position(|at| at == grid);
    file[at.expect("how it is in tiles") + 3] = 3;
    assert!(said_broken("image/avif", &file));
}

/// 完了の条件 2: the largest picture is the green one, though the others have more colors. The list has 0 for the side of
/// the PNG, of 256.
#[test]
fn the_largest_picture_of_an_ico_is_drawn() {
    assert_seen(&image("image/x-icon", SIZES_ICO), (48, 48), [GREEN; 4]);
    assert_seen(&image("image/x-icon", PNG_ICO), (256, 256), [GREEN; 4]);
}

/// Where the list of an ICO differs from its pictures, they are taken at their word, but for one that says it is larger
/// than any is: another is drawn.
#[test]
fn an_ico_whose_list_differs_from_its_pictures_is_drawn() {
    let mut listed = SIZES_ICO.to_vec();
    for entry in listed[6..6 + 16 * 3].as_chunks_mut::<16>().0 {
        entry[..8].copy_from_slice(&[7, 7, 0, 0, 0xff, 0xff, 0xff, 0xff]);
    }
    assert_seen(&image("image/x-icon", &listed), (48, 48), [GREEN; 4]);
    let entry = &SIZES_ICO[6 + 16..];
    let largest = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
    let mut broken = SIZES_ICO.to_vec();
    broken[largest + 4..largest + 12].copy_from_slice(&[0xff, 0xff, 0, 0, 0xfe, 0xff, 1, 0]);
    assert_eq!(seen(&image("image/x-icon", &broken)).0, (24, 24));
}

/// An old ICO has 0 for the alpha of every pixel: its mask alone says what is see-through.
#[test]
fn an_ico_with_no_alpha_is_see_through_where_its_mask_says() {
    const SIDE: usize = 8;
    let mut bitmap = Vec::new();
    for number in [40u32, SIDE as u32, SIDE as u32 * 2, 1 | (32 << 16), 0, 0, 0, 0, 0, 0] {
        bitmap.extend(number.to_le_bytes());
    }
    bitmap.extend([0, 0, 255, 0].repeat(SIDE * SIDE));
    // A bit for each pixel of a line, which is of 4 bytes: the left half is see-through.
    bitmap.extend([0xf0, 0, 0, 0].repeat(SIDE));
    let mut ico = vec![0, 0, 1, 0, 1, 0, SIDE as u8, SIDE as u8, 0, 0, 1, 0, 32, 0];
    ico.extend((bitmap.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(bitmap);
    let clear = [0, 0, 255, 0];
    assert_seen(&image("image/x-icon", &ico), (8, 8), [clear, RED, clear, RED]);
}

/// 完了の条件 3.
#[test]
fn the_first_page_of_a_tiff_is_drawn_and_its_pages_counted() {
    let first = image("image/tiff", TWO_PAGES_TIFF);
    assert_seen(&first, (24, 16), [RED, GREEN, BLUE, YELLOW]);
    assert_eq!(note(&first).as_deref(), Some("1 / 2 ページ"));
    assert_eq!(note(&image("image/x-icon", SIZES_ICO)), None);
}

/// A chain of pages that comes back to one of them ends there, and one of a single page is not said to have pages.
#[test]
fn the_pages_of_a_tiff_that_go_round_are_counted_once() {
    let mut round = TWO_PAGES_TIFF.to_vec();
    let first = [round[4], round[5], round[6], round[7]];
    let end = round.len() - 4;
    round[end..].copy_from_slice(&first);
    assert_eq!(tiff::pages(&round), 2);
    assert_eq!(tiff::pages(&TWO_PAGES_TIFF[..end - 200]), 1);
    assert_eq!(tiff::pages(b""), 1);
}

/// A TIFF of one image after another, each with the numbers of its tags, over the bytes of `pixels`. A tag that is there
/// many times in a row has all those numbers.
fn tiff_of(little: bool, images: &[&[(u16, u32)]], pixels: &[u8]) -> Vec<u8> {
    let two = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let four = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() };
    let mut file = if little { b"II".to_vec() } else { b"MM".to_vec() };
    file.extend(two(42));
    file.extend(four(8 + pixels.len() as u32));
    file.extend(pixels);
    for (i, tags) in images.iter().enumerate() {
        let tags: Vec<_> = tags.chunk_by(|(tag, _), (next, _)| tag == next).collect();
        let after = file.len() + 2 + tags.len() * 12 + 4;
        let mut apart = Vec::new();
        file.extend(two(tags.len() as u16));
        for numbers in tags {
            let (tag, number) = numbers[0];
            let long = number > 0xffff || numbers.len() > 1;
            file.extend(two(tag));
            file.extend(two(if long { 4 } else { 3 }));
            file.extend(four(numbers.len() as u32));
            // One number of 2 bytes at the start of its place, or of 4 where it is longer; many are after the tags.
            if numbers.len() > 1 {
                file.extend(four((after + apart.len()) as u32));
                apart.extend(numbers.iter().flat_map(|(_, number)| four(*number)));
            } else if long {
                file.extend(four(number));
            } else {
                file.extend(two(number as u16));
                file.extend([0, 0]);
            }
        }
        let next = (after + apart.len()) as u32;
        file.extend(four(if i + 1 < images.len() { next } else { 0 }));
        file.extend(apart);
    }
    file
}

/// The tags of an image of `width` by `height`, of `samples` bytes a pixel in one strip at the start of the file.
fn tags_of(width: u32, height: u32, samples: u32) -> Vec<(u16, u32)> {
    vec![
        (256, width),
        (257, height),
        (258, 8),
        (259, 1),
        (262, if samples == 1 { 1 } else { 2 }),
        (273, 8),
        (277, samples),
        (278, height),
        (279, width.saturating_mul(height).saturating_mul(samples)),
    ]
}

/// The tags of an image of 8 by 8, of `samples` bytes a pixel, in tiles of `width` by `height`: those of each color
/// together where it is of more than one of `planes`.
#[cfg(not(target_os = "macos"))]
fn tiled(width: u32, height: u32, samples: u32, planes: u32) -> Vec<(u16, u32)> {
    let tiles = (8_u32.div_ceil(width) * 8_u32.div_ceil(height) * planes) as usize;
    let long = width.saturating_mul(height).saturating_mul(samples / planes);
    let tags = tags_of(8, 8, samples).into_iter();
    tags.filter(|(tag, _)| !matches!(*tag, 273 | 278 | 279))
        .chain([(284, if planes > 1 { 2 } else { 1 }), (322, width), (323, height)])
        .chain(std::iter::repeat_n((324, 8), tiles))
        .chain(std::iter::repeat_n((325, long), tiles))
        .collect()
}

/// What macOS writes of a picture that is see-through: the colors multiplied by their alpha.
#[test]
fn the_colors_of_a_tiff_are_not_darkened_twice_by_their_alpha() {
    let mut tags = tags_of(8, 8, 4);
    tags.push((338, 1));
    let file = tiff_of(true, &[&tags], &[128, 0, 0, 128].repeat(64));
    assert_seen(&image("image/tiff", &file), (8, 8), [[0, 0, 255, 128]; 4]);
}

/// Its smaller copies and its masks are no pages, whichever end its numbers start from.
#[test]
fn the_smaller_copies_and_the_masks_of_a_tiff_are_not_counted_as_pages() {
    let page = tags_of(8, 8, 1);
    let kind = |kind| [vec![(254, kind)], page.clone()].concat();
    let (copy, another, mask) = (kind(1), kind(2), kind(4));
    for little in [true, false] {
        let file = tiff_of(little, &[&page, &copy, &another, &mask], &[90; 64]);
        assert_eq!(tiff::pages(&file), 2);
        assert_seen(&image("image/tiff", &file), (8, 8), [[90, 90, 90, 255]; 4]);
    }
}

/// One larger than the window draws is made smaller by macOS, and elsewhere said not to be read.
#[test]
fn a_tiff_larger_than_is_drawn_is_not_an_empty_picture() {
    let file = tiff_of(true, &[&tags_of(20_000, 10, 1)], &[90; 200_000]);
    if cfg!(target_os = "macos") {
        let image = image("image/tiff", &file);
        assert_eq!(seen(&image).0, (16_384, 8));
        assert_eq!(note(&image).as_deref(), Some("縮めて表示（元は 20000 × 10 px）"));
    } else {
        assert!(said_broken("image/tiff", &file));
    }
}

/// A few bytes that say they are more pixels than there is memory for.
#[test]
fn a_file_that_says_it_is_larger_than_the_memory_is_said_not_to_be_read() {
    for (width, height) in [(100_000, 100_000), (16_000, 16_000)] {
        let file = tiff_of(true, &[&tags_of(width, height, 4)], &[0; 64]);
        assert!(said_broken("image/tiff", &file), "{width} by {height}");
    }
}

/// gpui draws other colors than the file's where one has samples it leaves out, each written as how it differs from the
/// one before.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_tiff_gpui_would_draw_in_other_colors_is_said_not_to_be_read() {
    let differing = |extra| {
        let tags = [tags_of(8, 8, 4), vec![(317, 2), (338, extra)]].concat();
        tiff_of(true, &[&tags], &[1; 256])
    };
    assert!(said_broken("image/tiff", &differing(0)));
    assert_eq!(seen(&image("image/tiff", &differing(2))).0, (8, 8));
    let multiplied = |little, tags: Vec<(u16, u32)>, more: &[(u16, u32)]| {
        let tags = [tags, vec![(338, 0)], more.to_vec()].concat();
        tiff::left_multiplied(&tiff_of(little, &[&tags], &[1; 512]))
    };
    let refused = |tags, more: &[(u16, u32)]| multiplied(true, tags, more).is_err();
    // So of numbers with a point (3); but not where the samples of each kind are together.
    let strip = || tags_of(8, 8, 4);
    assert!(refused(strip(), &[(317, 3)]) && !refused(strip(), &[]));
    assert!(!refused(tiled(8, 8, 4, 4), &[(317, 2)]));
    // And of tiles side by side that go past the image, or whose bytes are to be turned.
    assert!(refused(tiled(3, 8, 4, 1), &[]));
    assert!(!refused(tiled(16, 8, 4, 1), &[]) && !refused(tiled(4, 8, 4, 1), &[]) && !refused(tiled(3, 8, 4, 4), &[]));
    let deep = |little| multiplied(little, tiled(4, 8, 4, 1), &[(258, 16)]);
    assert_eq!(deep(cfg!(target_endian = "little")), Ok(false));
    assert!(deep(cfg!(target_endian = "big")).is_err());
    // One left out beside an alpha.
    let beside = [tags_of(8, 8, 5), vec![(338, 1), (317, 2)]].concat();
    assert!(tiff::left_multiplied(&tiff_of(true, &[&beside], &[1; 320])).is_err());
}

/// gpui takes the bits of each byte from the highest, whatever the file says. Those of a JPEG are never the other way round.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_tiff_of_bits_the_other_way_round_is_said_not_to_be_read() {
    let file = |more: &[(u16, u32)]| {
        let tags = [tags_of(8, 8, 1), more.to_vec()].concat();
        tiff_of(true, &[&tags], &[1; 64])
    };
    assert!(said_broken("image/tiff", &file(&[(266, 2)])));
    assert_seen(&image("image/tiff", &file(&[(266, 1)])), (8, 8), [[1, 1, 1, 255]; 4]);
    let jpeg = [tags_of(8, 8, 1), vec![(266, 2), (259, 7)]].concat();
    assert_eq!(
        tiff::left_multiplied(&tiff_of(true, &[&jpeg], &jpeg_of(8, 8))),
        Ok(false)
    );
}

/// How a JPEG of `width` by `height` starts, up to its pixels.
#[cfg(not(target_os = "macos"))]
fn jpeg_of(width: u8, height: u8) -> Vec<u8> {
    let head = [0xff, 0xd8, 0xff, 0xc0, 0, 11, 8, 0, height, 0, width, 1, 1, 0x11, 0];
    [&head[..], &[0xff, 0xda]].concat()
}

/// gpui reads all of the JPEG in each strip, or tile, however much of it is outside that, and as often as there are any.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_tiff_of_jpegs_that_take_hours_is_said_not_to_be_read() {
    let read = |more: &[(u16, u32)], jpeg: &[u8]| {
        let tags = [tags_of(8, 8, 1), vec![(259, 7), (279, 17)], more.to_vec()].concat();
        tiff::left_multiplied(&tiff_of(true, &[&tags], jpeg))
    };
    assert_eq!(read(&[], &jpeg_of(8, 8)), Ok(false));
    assert!(read(&[], &jpeg_of(9, 8)).is_err() && read(&[], &jpeg_of(8, 9)).is_err());
    // A strip of each line, all of them the same few bytes, or said to be of any number.
    let lines = |length: u32| [vec![(278_u16, 1_u32)], vec![(273, 8); 8], vec![(279, length); 8]].concat();
    assert_eq!(read(&lines(17), &jpeg_of(8, 1)), Ok(false));
    assert!(read(&lines(17), &jpeg_of(8, 2)).is_err());
    assert!(read(&lines(u32::MAX), &jpeg_of(8, 1)).is_err());
    // How large it is may be in what all of them have in common, which is apart from them: 17 bytes (7) after the first.
    let in_common = |width| {
        let tags = [tags_of(8, 8, 1), vec![(259, 7), (279, 17), (347, 0)]].concat();
        let mut file = tiff_of(true, &[&tags], &[jpeg_of(8, 8), jpeg_of(width, 8)].concat());
        let kind = file.len() - 4 - 12 + 2;
        file[kind..kind + 10].copy_from_slice(&[7, 0, 17, 0, 0, 0, 8 + 17, 0, 0, 0]);
        tiff::left_multiplied(&file)
    };
    assert_eq!(in_common(8), Ok(false));
    assert!(in_common(9).is_err());
}

/// What takes the app down, where a panic (on the web) or a want of memory (anywhere) does: the lowest tiles of a file that
/// has those of each color together, where they reach past the image, and tiles wider than any image.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_tiff_whose_tiles_would_take_the_app_down_is_not_given_to_gpui() {
    let given = |tags: Vec<(u16, u32)>| tiff::left_multiplied(&tiff_of(true, &[&tags], &[1; 192])).is_ok();
    assert!(!given(tiled(16, 16, 3, 3)));
    assert!(given(tiled(16, 8, 3, 3)) && given(tiled(16, 16, 3, 1)));
    assert!(!given(tiled(u32::MAX, 16, 3, 1)));

    // Of a BigTIFF, gpui goes on 8 bytes too early after a tag of a kind it does not know (99): the width of its tiles is
    // then one that is not among its tags.
    let tag = |tag: u16, kind: u16, number: u64| {
        let (one, number) = (1_u64.to_le_bytes(), number.to_le_bytes());
        [&tag.to_le_bytes()[..], &kind.to_le_bytes(), &one, &number].concat()
    };
    let short = |(name, number): (u16, u32)| tag(name, 3, number.into());
    let mut tags: Vec<_> = tiled(16, 16, 3, 1)
        .into_iter()
        .filter(|(tag, _)| *tag != 322)
        .map(short)
        .collect();
    tags.push(tag(65_000, 99, 322 | (4 << 16) | (1 << 32)));
    tags.push([0, u32::MAX, 0, 0, 0].map(u32::to_le_bytes).concat());
    let start = [&b"II"[..], &[43, 0, 8, 0, 0, 0], &16_u64.to_le_bytes()].concat();
    let file = [
        start,
        (tags.len() as u64).to_le_bytes().to_vec(),
        tags.concat(),
        vec![0; 8],
    ]
    .concat();
    assert!(tiff::left_multiplied(&file).is_err());
}

/// Its parts are put together before it is known how much memory that takes.
#[cfg(not(any(target_os = "macos", target_family = "wasm")))]
#[test]
fn an_avif_whose_parts_are_longer_than_it_is_said_not_to_be_read() {
    let in_box = |name: &[u8], content: &[u8]| {
        let size = (content.len() as u32 + 8).to_be_bytes();
        [&size[..], name, content].concat()
    };
    // Of one item, whose parts are of these lengths; of 50 bytes and 8 for each.
    let file = |parts: &[u32]| {
        let mut places = vec![0, 0, 0, 0, 0x44, 0, 0, 1, 0, 1, 0, 0, 0, parts.len() as u8];
        for part in parts {
            places.extend([0; 4]);
            places.extend(part.to_be_bytes());
        }
        let places = in_box(b"iloc", &places);
        let meta = in_box(b"meta", &[&[0; 4][..], &places[..]].concat());
        [in_box(b"ftyp", b"avif\0\0\0\0"), meta].concat()
    };
    assert_eq!(file(&[1, 1]).len(), 66);
    assert!(!avif::overlong(&file(&[33, 33])) && avif::overlong(&file(&[33, 34])));
    // 0 is as far as what it is in goes.
    assert!(!avif::overlong(&file(&[0])) && avif::overlong(&file(&[1, 0])));
    let Err(why) = avif::decode(&file(&[40, 40])) else {
        panic!("it is read");
    };
    assert!(why.contains("longer than the file"), "{why}");
    for picture in [PLAIN_AVIF, CLEAR_AVIF, TILES_AVIF, TILES_CLEAR_AVIF] {
        assert!(!avif::overlong(picture));
    }
}

/// A file named as another format than it is of.
#[test]
fn an_image_gpui_reads_is_drawn_whatever_it_is_named() {
    let png = PNG_ICO
        .windows(4)
        .position(|start| start == b"\x89PNG")
        .expect("its PNG");
    for mime in ["image/x-icon", "image/heic", "image/avif", "image/tiff"] {
        assert_seen(&image(mime, &PNG_ICO[png..]), (256, 256), [GREEN; 4]);
    }
}

/// Nor does its name let it hold more than an image gpui reads itself may: a GIF that moves for too long is its first frame.
#[test]
fn an_image_gpui_reads_is_bounded_whatever_it_is_named() {
    // Of 1000 by 1000 pixels and two colors, and 70 frames of one pixel each.
    let mut gif = b"GIF89a\xe8\x03\xe8\x03\x80\0\0\0\0\0\xff\xff\xff".to_vec();
    for _ in 0..70 {
        gif.extend(b"\x21\xf9\x04\0\x01\0\0\0\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0");
    }
    gif.push(0x3b);
    for mime in ["image/heic", "image/tiff"] {
        assert_eq!(image(mime, &gif).frame_count(), 1);
    }
}

/// 完了の条件 1 and 4: a HEIC taken with the camera held upright, whose pixels lie on their side.
#[cfg(target_os = "macos")]
#[test]
fn a_heic_is_drawn_upright() {
    assert_seen(&image("image/heic", UPRIGHT_HEIC), (32, 48), [BLUE, RED, YELLOW, GREEN]);
}

/// 完了の条件 7.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_heic_says_why_it_is_not_drawn_on_this_os() {
    for mime in ["image/heic", "image/heif", "application/octet-stream"] {
        let Some(MediaEntry::Unsupported(mime)) = read_as(mime, UPRIGHT_HEIC) else {
            panic!("drawn as {mime}");
        };
        let why = not_drawn(&mime).expect("why it is not drawn");
        assert!(why.contains("この OS では表示できません"), "{why}");
    }
}

/// Whether it is said that a file `bytes` of type `mime` is broken.
fn said_broken(mime: &str, bytes: &[u8]) -> bool {
    match read_as(mime, bytes) {
        Some(MediaEntry::Unsupported(mime)) => {
            not_drawn(&mime).is_some_and(|why| why.starts_with("画像を読めませんでした"))
        }
        _ => false,
    }
}

/// One of more pixels than are drawn is made smaller, though neither of its sides is too long.
#[cfg(target_os = "macos")]
#[test]
fn a_picture_is_made_smaller_to_fit_in_the_pixels_drawn() {
    assert_eq!(pixels::longest_side(48, 32), 48);
    assert_eq!(pixels::longest_side(20_000, 10), pixels::MAX_SIDE);
    let side = pixels::longest_side(16_320, 12_240);
    assert!(side < 16_320 && side * side * 3 / 4 < pixels::MAX_PIXELS);
    assert!(
        side * side * 3 / 4 > pixels::MAX_PIXELS / 2,
        "no smaller than it has to be"
    );
}

/// A picture that is see-through all over is not taken for one cut short.
#[cfg(target_os = "macos")]
#[test]
fn a_picture_of_nothing_is_drawn() {
    let mut tags = tags_of(8, 8, 4);
    tags.push((338, 2));
    let file = tiff_of(true, &[&tags], &[0; 256]);
    assert_eq!(seen(&image("image/tiff", &file)), ((8, 8), [[0; 4]; 4]));
    // Cut short: what it says is there is not.
    let tags = tags_of(8, 9, 4);
    assert!(said_broken("image/tiff", &tiff_of(true, &[&tags], &[200; 64])));
}

/// An image that is not asked for as this app draws none of its format says why, as does one too large to be read.
#[test]
fn an_image_not_read_says_why() {
    for path in ["/repo/a.heic", "/repo/B.HEIF"] {
        let entry = never_drawn(path);
        if cfg!(target_os = "macos") {
            assert!(entry.is_none());
        } else {
            let Some(MediaEntry::Unsupported(mime)) = entry else {
                panic!("asked for")
            };
            assert!(not_drawn(&mime).is_some_and(|why| why.contains("HEIC は macOS")));
        }
    }
    assert!(never_drawn("/repo/a.tiff").is_none() && never_drawn("/repo/heic").is_none());
    let MediaEntry::Unsupported(kept) = not_read(&hub::Error::TooLarge(hub::MAX_MEDIA_BYTES)) else {
        panic!("said to be gone")
    };
    assert!(not_drawn(&kept).is_some_and(|why| why.starts_with("大きすぎる")));
    assert!(matches!(not_read(&hub::Error::Unreachable), MediaEntry::Failed));
}

/// A file named as a HEIC, which this OS does not draw, is read whole only where it starts as one of another format.
#[cfg(target_os = "linux")]
#[test]
fn a_file_named_as_a_heic_is_read_whole_where_it_is_none() {
    use super::super::test_hub::{Reply, Server};

    let heic = "\0\0\0\x18ftypheic\0\0\0\0mif1heic";
    for (start, whole) in [(heic, false), ("not an image", false), ("BM", true)] {
        let file = format!("{start:x<1000}");
        let of_file = file.clone();
        let server = Server::start(move |request| {
            let part = request.header("range").map(|_| &of_file[..START]);
            Reply {
                status: if part.is_some() { 206 } else { 200 },
                headers: vec![("content-type".into(), HEIC.into())],
                body: part.unwrap_or(&of_file).to_owned(),
            }
        });
        let device = Device {
            device_id: "dev".into(),
            token: "tok".into(),
            name: "desk".into(),
        };
        let agent = hub::agent();
        let read = fetch(&agent, &server.url, &device, "m1", "s1", "/a.heic");
        let read = gasho_gpui::http::block_on(read).expect("an answer");
        assert_eq!(read.bytes.len(), if whole { file.len() } else { START }, "{start:?}");
        assert_eq!(server.requests().len(), if whole { 2 } else { 1 }, "{start:?}");
        let entry = read_as(&read.mime, &read.bytes);
        let Some(MediaEntry::Unsupported(mime)) = entry else {
            panic!("{start:?} is drawn")
        };
        assert_eq!(mime == HEIC, !whole, "{start:?} is said to be {mime}");
    }
}

/// 完了の条件 6: whatever is lost or changed of a file, it is read or said not to be.
#[test]
fn a_broken_file_is_said_not_to_be_read() {
    let files = [
        ("image/avif", CLEAR_AVIF),
        ("image/avif", TILES_AVIF),
        ("image/heic", UPRIGHT_HEIC),
        ("image/x-icon", SIZES_ICO),
        ("image/tiff", TWO_PAGES_TIFF),
    ];
    let said = |mime, bytes: &[u8]| !matches!(read_as(mime, bytes), None | Some(MediaEntry::Loaded(_)));
    // Cut short after what tells its size.
    assert!(said("image/avif", &TILES_AVIF[..TILES_AVIF.len() * 4 / 5]));
    assert!(said("image/heic", &UPRIGHT_HEIC[..UPRIGHT_HEIC.len() * 4 / 5]));
    for (mime, file) in files {
        let said = |bytes| said(mime, bytes);
        assert!(said(b""), "{mime}");
        assert!(said(b"not an image"), "{mime}");
        assert!(said(&file[..file.len() / 5]), "{mime}");
        for at in (0..file.len()).step_by(file.len() / 40) {
            let mut changed = file.to_vec();
            changed[at] ^= 0xff;
            // What is left may still be a picture: the app goes on, whichever it is.
            assert!(read_as(mime, &changed).is_some(), "{mime} changed at {at}");
        }
    }
}

/// A file is told by its first bytes, and one of no such format is left to gpui.
#[test]
fn a_file_is_told_by_what_it_starts_with() {
    let of = |bytes| Kind::of("application/octet-stream", bytes);
    assert_eq!(of(CLEAR_AVIF), Some(Kind::Avif));
    assert_eq!(of(UPRIGHT_HEIC), Some(Kind::Heic));
    assert_eq!(of(SIZES_ICO), Some(Kind::Ico));
    assert_eq!(of(TWO_PAGES_TIFF), Some(Kind::Tiff));
    assert_eq!(of(b"\0\0\0\x18ftypmp42\0\0\0\0mp42isom"), None);
    assert_eq!(of(b"\0\0\0\x18ftyp"), None);
    // One that says it is an image in boxes, and no more.
    let boxes = b"\0\0\0\x18ftypmif1\0\0\0\0mif1miaf";
    assert_eq!(of(boxes), Some(Kind::Heic));
    assert_eq!(Kind::of("image/avif", boxes), Some(Kind::Avif));
    // One gpui reads is left to it, but for one of another name.
    let others: [(&[u8], ImageFormat); 5] = [
        (b"\x89PNG\r\n\x1a\n", ImageFormat::Png),
        (b"\xff\xd8\xff\xe0", ImageFormat::Jpeg),
        (b"GIF89a", ImageFormat::Gif),
        (b"RIFF\0\0\0\0WEBPVP8 ", ImageFormat::Webp),
        (b"BM\0\0", ImageFormat::Bmp),
    ];
    for (own, format) in others {
        assert_eq!(Kind::of(format.mime_type(), own), None);
        assert_eq!(Kind::of("image/heic", own), Some(Kind::Own(format)));
    }
}

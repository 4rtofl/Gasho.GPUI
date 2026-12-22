// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 of 4rtofl/Gasho.GPUI#695, for what is read of a file. The pictures are of four colors: red and green
//! over blue and yellow.

use super::*;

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

/// 完了の条件 2: the largest picture is the green one, though the others have more colors.
#[test]
fn the_largest_picture_of_an_ico_is_drawn() {
    assert_seen(&image("image/x-icon", SIZES_ICO), (48, 48), [GREEN; 4]);
}

/// 完了の条件 3.
#[test]
fn the_first_page_of_a_tiff_is_drawn_and_its_pages_counted() {
    let first = image("image/tiff", TWO_PAGES_TIFF);
    assert_seen(&first, (24, 16), [RED, GREEN, BLUE, YELLOW]);
    assert_eq!(pages(&first), Some(2));
    assert_eq!(pages(&image("image/x-icon", SIZES_ICO)), None);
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
    assert_eq!(Kind::of("image/png", b"\x89PNG\r\n\x1a\n"), None);
}

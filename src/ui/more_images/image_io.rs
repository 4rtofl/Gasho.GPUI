// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An AVIF, a HEIC or a TIFF as macOS reads it (ImageIO): turned the way it says to be shown, in sRGB.

use std::ffi::c_void;
use std::ptr;
use std::sync::LazyLock;

use core_foundation::array::{CFArray, CFArrayRef};
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::data::{CFData, CFDataRef};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::base::{kCGBitmapByteOrder32Little, kCGImageAlphaPremultipliedFirst};
use core_graphics::color_space::{CGColorSpace, kCGColorSpaceSRGB};
use core_graphics::context::CGContext;
use core_graphics::geometry::{CGPoint, CGRect, CGSize};
use core_graphics::image::CGImage;
use core_graphics::sys::{CGDataProviderRef, CGImageRef};
use foreign_types::ForeignType;

use super::pixels::{Pixels, longest_side};

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    static kCGImageSourceCreateThumbnailFromImageAlways: CFStringRef;
    static kCGImageSourceCreateThumbnailWithTransform: CFStringRef;
    static kCGImageSourceShouldCacheImmediately: CFStringRef;
    static kCGImageSourceThumbnailMaxPixelSize: CFStringRef;

    fn CGImageSourceCopyTypeIdentifiers() -> CFArrayRef;
    fn CGImageSourceCreateWithData(data: CFDataRef, options: CFDictionaryRef) -> CFTypeRef;
    fn CGImageSourceGetPrimaryImageIndex(source: CFTypeRef) -> usize;
    fn CGImageSourceCreateImageAtIndex(source: CFTypeRef, index: usize, options: CFDictionaryRef) -> CGImageRef;
    fn CGImageSourceCreateThumbnailAtIndex(source: CFTypeRef, index: usize, options: CFDictionaryRef) -> CGImageRef;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGImageGetDataProvider(image: CGImageRef) -> CGDataProviderRef;
    fn CGDataProviderCopyData(provider: CGDataProviderRef) -> CFDataRef;
}

/// The file's picture, made smaller where it is larger than any drawn; and how large it was, where it is.
pub(super) fn decode(bytes: &[u8]) -> Result<(Pixels, Option<(usize, usize)>), String> {
    let source = source(bytes).ok_or("ImageIO did not take it")?;
    let (width, height) = full_size(&source).ok_or("ImageIO did not read it")?;
    let image = picture(&source, longest_side(width, height)).ok_or("ImageIO did not read it")?;
    let mut pixels = Pixels::new(image.width(), image.height())?;
    // SAFETY: a constant of CoreGraphics.
    let space = CGColorSpace::create_with_name(unsafe { kCGColorSpaceSRGB }).ok_or("there is no sRGB")?;
    // It is drawn over what is there.
    pixels.bgra.fill(0);
    let context = CGContext::create_bitmap_context(
        Some(pixels.bgra.as_mut_ptr().cast::<c_void>()),
        pixels.width,
        pixels.height,
        8,
        pixels.width * 4,
        &space,
        kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little,
    );
    let whole = CGSize::new(pixels.width as f64, pixels.height as f64);
    context.draw_image(CGRect::new(&CGPoint::new(0., 0.), &whole), &image);
    drop(context);
    // It reads the pixels only as it draws them, and those of a file cut short are black, as are those of a picture that is
    // black, or see-through, all over.
    let black = (pixels.bgra.as_chunks::<4>().0.iter()).all(|pixel| pixel[..3] == [0; 3]);
    if black && !is_whole(&source) {
        return Err("ImageIO drew nothing of it".into());
    }
    pixels.unmultiply();
    // As it is turned to be shown.
    let full = if (width > height) == (pixels.width > pixels.height) {
        (width, height)
    } else {
        (height, width)
    };
    let smaller = pixels.width.max(pixels.height) < width.max(height);
    Ok((pixels, smaller.then_some(full)))
}

/// Whether this macOS reads AVIF: it does from 13 on.
pub(super) fn reads_avif() -> bool {
    // Asked for once: why an AVIF is not drawn is said in each frame.
    static READS: LazyLock<bool> = LazyLock::new(|| {
        // SAFETY: it gives an array of strings, for the caller to release.
        let types = unsafe { CFArray::<CFString>::wrap_under_create_rule(CGImageSourceCopyTypeIdentifiers()) };
        types.iter().any(|kind| *kind == "public.avif")
    });
    *READS
}

fn key(name: CFStringRef) -> CFString {
    // SAFETY: the constants of ImageIO are strings.
    unsafe { CFString::wrap_under_get_rule(name) }
}

fn source(bytes: &[u8]) -> Option<CFType> {
    let data = CFData::from_buffer(bytes);
    // SAFETY: it keeps the data itself, and what it creates is released by what it is wrapped in, unless it is null.
    unsafe {
        let source = CGImageSourceCreateWithData(data.as_concrete_TypeRef(), ptr::null());
        (!source.is_null()).then(|| CFType::wrap_under_create_rule(source))
    }
}

/// The picture of `source`, its longest side `side`. ImageIO turns only a thumbnail as the file says, so it is asked for
/// one that large, made from the picture and not from the small one a camera keeps beside it.
fn picture(source: &CFType, side: usize) -> Option<CGImage> {
    // SAFETY: the constants are ImageIO's; each function is given what it asks for, and the image is released by what it
    // is wrapped in, unless it is null.
    unsafe {
        let options = CFDictionary::from_CFType_pairs(&[
            (
                key(kCGImageSourceCreateThumbnailFromImageAlways),
                CFBoolean::true_value().as_CFType(),
            ),
            (
                key(kCGImageSourceCreateThumbnailWithTransform),
                CFBoolean::true_value().as_CFType(),
            ),
            (
                key(kCGImageSourceThumbnailMaxPixelSize),
                CFNumber::from(side as i32).as_CFType(),
            ),
        ]);
        let image = CGImageSourceCreateThumbnailAtIndex(
            source.as_CFTypeRef(),
            CGImageSourceGetPrimaryImageIndex(source.as_CFTypeRef()),
            options.as_concrete_TypeRef(),
        );
        (!image.is_null()).then(|| CGImage::from_ptr(image))
    }
}

/// The picture of `source` as it is written, neither turned nor made smaller, whose pixels are read `at_once` or as they
/// are asked for.
fn written(source: &CFType, at_once: bool) -> Option<CGImage> {
    // SAFETY: as for `picture`.
    unsafe {
        let at_once = (
            key(kCGImageSourceShouldCacheImmediately),
            CFBoolean::from(at_once).as_CFType(),
        );
        let options = CFDictionary::from_CFType_pairs(&[at_once]);
        let image = CGImageSourceCreateImageAtIndex(
            source.as_CFTypeRef(),
            CGImageSourceGetPrimaryImageIndex(source.as_CFTypeRef()),
            options.as_concrete_TypeRef(),
        );
        (!image.is_null()).then(|| CGImage::from_ptr(image))
    }
}

fn full_size(source: &CFType) -> Option<(usize, usize)> {
    written(source, false).map(|image| (image.width(), image.height()))
}

/// Whether ImageIO reads all of the picture of `source`: it gives no pixels of one that is cut short.
fn is_whole(source: &CFType) -> bool {
    let Some(image) = written(source, true) else {
        return false;
    };
    // SAFETY: the image is held as its data is copied, which is released by what it is wrapped in, unless it is null.
    unsafe {
        let data = CGDataProviderCopyData(CGImageGetDataProvider(image.as_ptr()));
        if data.is_null() {
            return false;
        }
        drop(CFData::wrap_under_create_rule(data));
        true
    }
}

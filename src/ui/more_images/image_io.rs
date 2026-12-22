// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An AVIF or a HEIC as macOS reads it (ImageIO): turned the way it says to be shown, in sRGB.

use std::ffi::c_void;
use std::ptr;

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
use foreign_types::ForeignType;

use super::pixels::{MAX_SIDE, Pixels};

#[link(name = "ImageIO", kind = "framework")]
unsafe extern "C" {
    static kCGImageSourceCreateThumbnailFromImageAlways: CFStringRef;
    static kCGImageSourceCreateThumbnailWithTransform: CFStringRef;
    static kCGImageSourceThumbnailMaxPixelSize: CFStringRef;

    fn CGImageSourceCopyTypeIdentifiers() -> CFArrayRef;
    fn CGImageSourceCreateWithData(data: CFDataRef, options: CFDictionaryRef) -> CFTypeRef;
    fn CGImageSourceGetPrimaryImageIndex(source: CFTypeRef) -> usize;
    fn CGImageSourceCreateThumbnailAtIndex(
        source: CFTypeRef,
        index: usize,
        options: CFDictionaryRef,
    ) -> *mut core_graphics::sys::CGImage;
}

pub(super) fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    let image = read(bytes).ok_or("ImageIO did not read it")?;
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
    // It reads the pixels only as it draws them, and draws none of a file cut short.
    if pixels.bgra.iter().all(|byte| *byte == 0) {
        return Err("ImageIO drew nothing of it".into());
    }
    pixels.unmultiply();
    Ok(pixels)
}

/// Whether this macOS reads AVIF: it does from 13 on.
pub(super) fn reads_avif() -> bool {
    // SAFETY: it gives an array of strings, for the caller to release.
    let types = unsafe { CFArray::<CFString>::wrap_under_create_rule(CGImageSourceCopyTypeIdentifiers()) };
    types.iter().any(|kind| *kind == "public.avif")
}

/// The file's picture. ImageIO turns only a thumbnail as the file says, so it is asked for one as large as the picture
/// is, made from the picture and not from the small one a camera keeps beside it.
fn read(bytes: &[u8]) -> Option<CGImage> {
    let data = CFData::from_buffer(bytes);
    // SAFETY: the constants are ImageIO's; each function is given what it asks for, and what it creates is released by
    // the one it is wrapped in, or was not created (null).
    unsafe {
        let key = |name| CFString::wrap_under_get_rule(name);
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
                CFNumber::from(MAX_SIDE as i32).as_CFType(),
            ),
        ]);
        let source = CGImageSourceCreateWithData(data.as_concrete_TypeRef(), ptr::null());
        if source.is_null() {
            return None;
        }
        let source = CFType::wrap_under_create_rule(source);
        let image = CGImageSourceCreateThumbnailAtIndex(
            source.as_CFTypeRef(),
            CGImageSourceGetPrimaryImageIndex(source.as_CFTypeRef()),
            options.as_concrete_TypeRef(),
        );
        (!image.is_null()).then(|| CGImage::from_ptr(image))
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! H.264 by macOS's VideoToolbox, which decodes on the GPU, or by itself where it cannot.

use std::ffi::{c_int, c_void};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, PoisonError};

use super::super::movie::{BROKEN, Decoder, Sample};
use super::super::picture::{Decoded, Plane};
use super::Config;

/// A Core Foundation object, held by this process.
struct Held(*const c_void);

impl Drop for Held {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: what is held was made by a function that hands it over to be released.
            unsafe { CFRelease(self.0) };
        }
    }
}

#[repr(C, packed(4))]
#[derive(Clone, Copy)]
struct CMTime {
    value: i64,
    timescale: i32,
    flags: u32,
    epoch: i64,
}

impl CMTime {
    /// The ticks a second that times are given in.
    const TICKS: i32 = 1_000_000;
    const NONE: Self = Self {
        value: 0,
        timescale: 0,
        flags: 0,
        epoch: 0,
    };

    fn of(seconds: f64) -> Self {
        Self {
            value: (seconds * f64::from(Self::TICKS)).round() as i64,
            timescale: Self::TICKS,
            // It is a time.
            flags: 1,
            epoch: 0,
        }
    }

    fn seconds(self) -> f64 {
        self.value as f64 / f64::from(self.timescale.max(1))
    }
}

#[repr(C)]
struct CMSampleTimingInfo {
    duration: CMTime,
    shown: CMTime,
    decoded: CMTime,
}

type Decompressed = extern "C" fn(*mut c_void, *mut c_void, i32, u32, *mut c_void, CMTime, CMTime);

#[repr(C, packed(4))]
struct CallbackRecord {
    callback: Decompressed,
    context: *mut c_void,
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFRelease(object: *const c_void);
    fn CFNumberCreate(allocator: *const c_void, kind: isize, value: *const c_void) -> *const c_void;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        count: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
}

#[link(name = "CoreMedia", kind = "framework")]
unsafe extern "C" {
    fn CMVideoFormatDescriptionCreateFromH264ParameterSets(
        allocator: *const c_void,
        count: usize,
        sets: *const *const u8,
        sizes: *const usize,
        unit_length: c_int,
        format: *mut *const c_void,
    ) -> i32;
    fn CMBlockBufferCreateWithMemoryBlock(
        allocator: *const c_void,
        memory: *mut c_void,
        length: usize,
        block_allocator: *const c_void,
        source: *const c_void,
        from: usize,
        data_length: usize,
        flags: u32,
        buffer: *mut *const c_void,
    ) -> i32;
    fn CMBlockBufferReplaceDataBytes(from: *const c_void, buffer: *const c_void, to: usize, length: usize) -> i32;
    fn CMSampleBufferCreateReady(
        allocator: *const c_void,
        data: *const c_void,
        format: *const c_void,
        samples: isize,
        timings: isize,
        timing: *const CMSampleTimingInfo,
        sizes_count: isize,
        sizes: *const usize,
        sample: *mut *const c_void,
    ) -> i32;
}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    static kCVPixelBufferPixelFormatTypeKey: *const c_void;
    static kCVImageBufferYCbCrMatrixKey: *const c_void;
    fn CVBufferGetAttachment(buffer: *mut c_void, key: *const c_void, mode: *mut u32) -> *const c_void;
    fn CVYCbCrMatrixGetIntegerCodePointForString(matrix: *const c_void) -> c_int;
    fn CVPixelBufferLockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferUnlockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferGetWidth(buffer: *mut c_void) -> usize;
    fn CVPixelBufferGetHeight(buffer: *mut c_void) -> usize;
    fn CVPixelBufferGetPixelFormatType(buffer: *mut c_void) -> u32;
    fn CVPixelBufferGetBaseAddressOfPlane(buffer: *mut c_void, plane: usize) -> *const u8;
    fn CVPixelBufferGetBytesPerRowOfPlane(buffer: *mut c_void, plane: usize) -> usize;
}

#[link(name = "VideoToolbox", kind = "framework")]
unsafe extern "C" {
    fn VTDecompressionSessionCreate(
        allocator: *const c_void,
        format: *const c_void,
        decoder: *const c_void,
        pictures: *const c_void,
        callback: *const CallbackRecord,
        session: *mut *const c_void,
    ) -> i32;
    fn VTDecompressionSessionDecodeFrame(
        session: *const c_void,
        sample: *const c_void,
        flags: u32,
        frame: *mut c_void,
        info: *mut u32,
    ) -> i32;
    fn VTDecompressionSessionInvalidate(session: *const c_void);
}

/// The planes asked for: the lumas, then the two chromas side by side, half as many each way, from 16 to 235
/// (`kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange`, 「420v」).
const NV12: u32 = u32::from_be_bytes(*b"420v");
/// `kCFNumberSInt32Type`.
const NUMBER_I32: isize = 3;
/// `kCMBlockBufferAssureMemoryNowFlag`.
const MEMORY_NOW: u32 = 1;
/// `kCVPixelBufferLock_ReadOnly`.
const READ_ONLY: u64 = 1;

/// What VideoToolbox made of the sample it was given last: it may tell from a thread of its own.
type Made = Mutex<Vec<Decoded>>;

pub(super) struct Hardware {
    format: Held,
    /// Made again where the pictures do not go on from the last, and once the OS takes it back, as when the computer
    /// sleeps.
    session: Option<Session>,
    /// Nothing came of the last sample: each has its picture as it is decoded.
    lost: bool,
}

struct Session {
    session: Held,
    made: Box<Made>,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the session is one, and does not call back once it is invalidated.
        unsafe { VTDecompressionSessionInvalidate(self.session.0) };
    }
}

impl Hardware {
    pub(super) fn new(config: Config) -> Result<Self, String> {
        let sets: Vec<*const u8> = config.sets.iter().map(|set| set.as_ptr()).collect();
        let sizes: Vec<usize> = config.sets.iter().map(Vec::len).collect();
        let mut format = null();
        // SAFETY: as many sets are given as are told, each as long as is told, and they are copied.
        let status = unsafe {
            CMVideoFormatDescriptionCreateFromH264ParameterSets(
                null(),
                sets.len(),
                sets.as_ptr(),
                sizes.as_ptr(),
                config.length as c_int,
                &mut format,
            )
        };
        let format = Held(format);
        if status != 0 || format.0.is_null() {
            return Err(BROKEN.into());
        }
        let session = Session::new(&format)?;
        Ok(Self {
            format,
            session: Some(session),
            lost: false,
        })
    }
}

impl Session {
    fn new(format: &Held) -> Result<Self, String> {
        let made = Box::new(Made::default());
        let kind = NV12;
        let callback = CallbackRecord {
            callback: decompressed,
            context: (&raw const *made).cast_mut().cast(),
        };
        let mut session = null();
        // SAFETY: the dictionary holds the number, and the session what it is given; `made` outlives the session, as it
        // is dropped after it is invalidated.
        let status = unsafe {
            let number = Held(CFNumberCreate(null(), NUMBER_I32, (&raw const kind).cast()));
            let pictures = Held(CFDictionaryCreate(
                null(),
                &raw const kCVPixelBufferPixelFormatTypeKey,
                &raw const number.0,
                1,
                &raw const kCFTypeDictionaryKeyCallBacks,
                &raw const kCFTypeDictionaryValueCallBacks,
            ));
            VTDecompressionSessionCreate(null(), format.0, null(), pictures.0, &callback, &mut session)
        };
        let session = Held(session);
        if status != 0 || session.0.is_null() {
            return Err(format!(
                "この動画は再生できません。macOS が、この H.264 の映像を再生できません（{status}）。"
            ));
        }
        Ok(Self { session, made })
    }

    /// What `sample`, of the pictures `format` tells of, decodes to.
    fn decode(&self, format: &Held, sample: &Sample) -> Result<Vec<Decoded>, i32> {
        let timing = CMSampleTimingInfo {
            duration: CMTime::NONE,
            shown: CMTime::of(sample.at),
            decoded: CMTime::NONE,
        };
        let size = sample.data.len();
        let (mut block, mut buffer) = (null(), null());
        // SAFETY: the block is as long as the sample, which is copied into it, and holds one sample with one timing and one
        // size. Without flags, the session is done with it, and has called back, once the call returns.
        let status = unsafe {
            let mut status = CMBlockBufferCreateWithMemoryBlock(
                null(),
                null_mut(),
                size,
                null(),
                null(),
                0,
                size,
                MEMORY_NOW,
                &mut block,
            );
            let block = Held(block);
            if status == 0 {
                status = CMBlockBufferReplaceDataBytes(sample.data.as_ptr().cast(), block.0, 0, size);
            }
            if status == 0 {
                status = CMSampleBufferCreateReady(null(), block.0, format.0, 1, 1, &timing, 1, &size, &mut buffer);
            }
            let buffer = Held(buffer);
            if status == 0 {
                status = VTDecompressionSessionDecodeFrame(self.session.0, buffer.0, 0, null_mut(), null_mut());
            }
            status
        };
        let made = std::mem::take(&mut *self.made.lock().unwrap_or_else(PoisonError::into_inner));
        if status == 0 { Ok(made) } else { Err(status) }
    }
}

impl Decoder for Hardware {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), String> {
        self.lost = true;
        if self.session.is_none() {
            self.session = Some(Session::new(&self.format)?);
        }
        let made = (self.session.as_ref()).map_or(Ok(Vec::new()), |session| session.decode(&self.format, sample));
        match made {
            Ok(made) => {
                self.lost = made.is_empty();
                decoded.extend(made);
                Ok(())
            }
            Err(_) => {
                self.session = None;
                Err(BROKEN.into())
            }
        }
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), String> {
        Ok(())
    }

    // A key picture may not have it forget those before, which others after it would then be made from.
    fn reset(&mut self) -> Result<(), String> {
        self.session = None;
        Ok(())
    }

    // The session it goes on with is a new one.
    fn needs_key(&self) -> bool {
        true
    }

    fn lost(&self) -> bool {
        self.lost
    }
}

extern "C" fn decompressed(
    made: *mut c_void,
    _frame: *mut c_void,
    status: i32,
    _info: u32,
    picture: *mut c_void,
    shown: CMTime,
    _duration: CMTime,
) {
    if status != 0 || picture.is_null() {
        return;
    }
    // SAFETY: `made` is the `Made` the session was given, which outlives it, and `picture` a pixel buffer for as long as
    // the call lasts.
    let (made, copied) = unsafe { (&*made.cast_const().cast::<Made>(), copied(picture, shown.seconds())) };
    if let Some(copied) = copied {
        made.lock().unwrap_or_else(PoisonError::into_inner).push(copied);
    }
}

/// The pixel buffer `picture`, copied.
///
/// # Safety
///
/// `picture` must be a pixel buffer.
unsafe fn copied(picture: *mut c_void, at: f64) -> Option<Decoded> {
    unsafe {
        if CVPixelBufferGetPixelFormatType(picture) != NV12 || CVPixelBufferLockBaseAddress(picture, READ_ONLY) != 0 {
            return None;
        }
        let (width, height) = (CVPixelBufferGetWidth(picture), CVPixelBufferGetHeight(picture));
        let plane = |plane: usize, lines: usize| {
            let from = CVPixelBufferGetBaseAddressOfPlane(picture, plane);
            let stride = CVPixelBufferGetBytesPerRowOfPlane(picture, plane);
            let bytes = (!from.is_null()).then(|| std::slice::from_raw_parts(from, stride * lines).to_vec());
            Some((bytes?, stride))
        };
        let planes = plane(0, height).zip(plane(1, height.div_ceil(2)));
        let matrix = CVBufferGetAttachment(picture, kCVImageBufferYCbCrMatrixKey, null_mut());
        // The number H.264 tells it by, or 2 where it is not told.
        let hd = match CVYCbCrMatrixGetIntegerCodePointForString(matrix) {
            // That of the FCC, and those of BT.601 for 625 lines and for 525.
            4..=6 => Some(false),
            // Those of SMPTE 240M and BT.2020 are nearer to that of BT.709.
            1 | 7 | 9 | 10 => Some(true),
            _ => None,
        };
        CVPixelBufferUnlockBaseAddress(picture, READ_ONLY);
        let ((lumas, stride), (chromas, chroma_stride)) = planes?;
        let chroma = |from: usize| Plane {
            buffer: 1,
            from,
            step: 2,
            stride: chroma_stride,
        };
        Some(Decoded {
            at,
            width,
            height,
            buffers: vec![lumas, chromas],
            planes: [
                Plane {
                    buffer: 0,
                    from: 0,
                    step: 1,
                    stride,
                },
                chroma(0),
                chroma(1),
            ],
            fewer: (1, 1),
            hd,
            full: false,
        })
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! H.264 by Windows' Media Foundation. A Windows without it (the N editions, and a server) has not its library either,
//! which is therefore looked for as a video is opened, and not linked: Gasho starts all the same.

use std::ffi::c_void;
use std::mem::ManuallyDrop;

use windows::Win32::Media::MediaFoundation::{
    CLSID_MSH264DecoderMFT, IMFMediaBuffer, IMFMediaType, IMFSample, IMFTransform, MF_E_NOTACCEPTING,
    MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_SIZE,
    MF_MT_MAJOR_TYPE, MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_SUBTYPE, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_YUV_MATRIX,
    MF_VERSION, MFMediaType_Video, MFNominalRange_0_255, MFSTARTUP_LITE, MFT_MESSAGE_COMMAND_DRAIN,
    MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_TYPE, MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_PROVIDES_SAMPLES,
    MFVideoArea, MFVideoFormat_H264, MFVideoFormat_NV12, MFVideoTransferMatrix_BT601, MFVideoTransferMatrix_BT709,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{HRESULT, Interface, Result, s, w};

use super::super::messages::Reason;
use super::super::movie::{BROKEN, Decoder, Sample};
use super::super::picture::{Decoded, Plane};
use super::{Config, NOT_HERE};

/// The ticks a second that Media Foundation tells times in.
const TICKS: f64 = 10_000_000.;

type Found = unsafe extern "system" fn() -> isize;
type Start = unsafe extern "system" fn(u32, u32) -> HRESULT;
type Create = unsafe extern "system" fn(*mut *mut c_void) -> HRESULT;
type CreateBuffer = unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT;

/// The functions of `mfplat.dll` that are used.
struct Library {
    start: Start,
    create_type: Create,
    create_sample: Create,
    create_buffer: CreateBuffer,
}

impl Library {
    fn load() -> Option<Self> {
        // SAFETY: each is of the type Windows documents for its name.
        unsafe {
            let library = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            Some(Self {
                start: std::mem::transmute::<Found, Start>(GetProcAddress(library, s!("MFStartup"))?),
                create_type: std::mem::transmute::<Found, Create>(GetProcAddress(library, s!("MFCreateMediaType"))?),
                create_sample: std::mem::transmute::<Found, Create>(GetProcAddress(library, s!("MFCreateSample"))?),
                create_buffer: std::mem::transmute::<Found, CreateBuffer>(GetProcAddress(
                    library,
                    s!("MFCreateMemoryBuffer"),
                )?),
            })
        }
    }

    fn media_type(&self) -> Result<IMFMediaType> {
        let mut made = std::ptr::null_mut();
        // SAFETY: once it succeeds, what it made is handed over.
        unsafe {
            (self.create_type)(&mut made).ok()?;
            Ok(IMFMediaType::from_raw(made))
        }
    }

    /// A sample of a buffer of `size` bytes.
    fn sample(&self, size: usize) -> Result<(IMFSample, IMFMediaBuffer)> {
        let (mut sample, mut buffer) = (std::ptr::null_mut(), std::ptr::null_mut());
        // SAFETY: as above, each at once in what releases it.
        unsafe {
            (self.create_sample)(&mut sample).ok()?;
            let sample = IMFSample::from_raw(sample);
            (self.create_buffer)(size as u32, &mut buffer).ok()?;
            let buffer = IMFMediaBuffer::from_raw(buffer);
            sample.AddBuffer(&buffer)?;
            Ok((sample, buffer))
        }
    }
}

pub(super) struct Hardware {
    config: Config,
    library: Library,
    transform: IMFTransform,
    layout: Layout,
    /// The next sample is the first, or does not go on from the last: what tells how they are coded goes before it.
    fresh: bool,
    /// The last sample was not given to it: it would show nothing before a picture that needs no other.
    lost: bool,
}

/// How a picture is laid out in what comes out: a line of the lumas takes `stride` bytes, and there are `lines` of them
/// before the chromas; what is shown of it is `width` by `height` from `left` and `top`.
struct Layout {
    stride: usize,
    lines: usize,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    hd: Option<bool>,
    full: bool,
}

impl Hardware {
    pub(super) fn new(config: Config) -> std::result::Result<Self, Reason> {
        let library = Library::load().ok_or(NOT_HERE)?;
        // SAFETY: COM is started on this thread before it is used, which it may have been already.
        let transform: IMFTransform = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            ((library.start)(MF_VERSION, MFSTARTUP_LITE).ok())
                .and_then(|()| CoCreateInstance(&CLSID_MSH264DecoderMFT, None, CLSCTX_INPROC_SERVER))
                .map_err(|_| NOT_HERE)?
        };
        let layout = (library.media_type())
            .and_then(|kind| {
                // SAFETY: calls of the objects made above.
                unsafe {
                    kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                    kind.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
                    transform.SetInputType(0, &kind, 0)?;
                    let layout = Layout::pick(&transform)?;
                    transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
                    transform.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;
                    Ok(layout)
                }
            })
            .map_err(|_| NOT_HERE)?;
        Ok(Self {
            config,
            library,
            transform,
            layout,
            fresh: true,
            lost: false,
        })
    }

    /// The `units` of a sample as Media Foundation takes them: a mark before each, in place of its length.
    fn marked(&mut self, units: &[&[u8]]) -> Vec<u8> {
        const MARK: [u8; 4] = [0, 0, 0, 1];
        let mut marked = Vec::new();
        if self.fresh {
            for set in &self.config.sets {
                marked.extend_from_slice(&MARK);
                marked.extend_from_slice(set);
            }
        }
        for unit in units {
            marked.extend_from_slice(&MARK);
            marked.extend_from_slice(unit);
        }
        self.fresh = false;
        marked
    }

    fn give(&mut self, at: f64, data: &[u8], decoded: &mut Vec<Decoded>) -> Result<()> {
        let (sample, buffer) = self.library.sample(data.len())?;
        // SAFETY: the buffer is as long as the data, and is not used after it is unlocked.
        unsafe {
            let mut into = std::ptr::null_mut();
            buffer.Lock(&mut into, None, None)?;
            std::ptr::copy_nonoverlapping(data.as_ptr(), into, data.len());
            buffer.Unlock()?;
            buffer.SetCurrentLength(data.len() as u32)?;
            sample.SetSampleTime((at * TICKS).round() as i64)?;
            match self.transform.ProcessInput(0, &sample, 0) {
                // It is full of what it made.
                Err(why) if why.code() == MF_E_NOTACCEPTING => {
                    self.collect(decoded)?;
                    self.transform.ProcessInput(0, &sample, 0)?;
                }
                given => given?,
            }
        }
        self.collect(decoded)
    }

    /// Adds to `decoded` the pictures it has made, until it needs more to go on.
    fn collect(&mut self, decoded: &mut Vec<Decoded>) -> Result<()> {
        loop {
            // SAFETY: what comes out is given a buffer as large as is told, unless it comes with its own, and is
            // released here either way.
            let (done, sample) = unsafe {
                let info = self.transform.GetOutputStreamInfo(0)?;
                let sample = if info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 == 0 {
                    Some(self.library.sample(info.cbSize as usize)?.0)
                } else {
                    None
                };
                let mut output = [MFT_OUTPUT_DATA_BUFFER {
                    pSample: ManuallyDrop::new(sample),
                    ..Default::default()
                }];
                let mut status = 0;
                let done = self.transform.ProcessOutput(0, &mut output, &mut status);
                let [output] = output;
                drop(ManuallyDrop::into_inner(output.pEvents));
                (done, ManuallyDrop::into_inner(output.pSample))
            };
            match done {
                Ok(()) => {
                    if let Some(sample) = sample {
                        decoded.push(self.layout.copied(&sample)?);
                    }
                }
                Err(why) if why.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                Err(why) if why.code() == MF_E_TRANSFORM_STREAM_CHANGE => self.layout = Layout::pick(&self.transform)?,
                Err(why) => return Err(why),
            }
        }
    }

    fn tell(&self, messages: &[MFT_MESSAGE_TYPE]) -> Result<()> {
        // SAFETY: none of the messages told has a parameter.
        messages
            .iter()
            .try_for_each(|&message| unsafe { self.transform.ProcessMessage(message, 0) })
    }
}

/// The units of `data`, each of which has its length before it in `length` bytes.
fn units(mut data: &[u8], length: usize) -> Option<Vec<&[u8]>> {
    let mut units = Vec::new();
    while !data.is_empty() {
        let (size, after) = data.split_at_checked(length)?;
        let size = size.iter().fold(0, |size, &byte| (size << 8) | usize::from(byte));
        let (unit, after) = after.split_at_checked(size)?;
        units.push(unit);
        data = after;
    }
    Some(units)
}

/// Whether `unit` is a slice made from other pictures (P or B), as those of x264's `intra-refresh` are even where the
/// picture is told to need no other.
fn needs_others(unit: &[u8]) -> bool {
    let Some((1, slice)) = unit.split_first().map(|(head, slice)| (head & 0b1_1111, slice)) else {
        return false;
    };
    let mut bits = (0..8).fold(0, |bits, i| (bits << 8) | u64::from(slice.get(i).copied().unwrap_or(0)));
    // Where it is in the picture, then its type: each as many zeros as there are bits after its first 1.
    let mut number = || {
        let zeros = bits.leading_zeros().min(31);
        bits <<= zeros;
        let number = bits >> (63 - zeros);
        bits <<= zeros + 1;
        number.saturating_sub(1)
    };
    number();
    // I and SI need none.
    !matches!(number() % 5, 2 | 4)
}

impl Layout {
    /// Has `transform` make pictures of a byte for each luma, then the two chromas side by side: how they are laid out.
    fn pick(transform: &IMFTransform) -> Result<Self> {
        let mut i = 0;
        loop {
            // SAFETY: calls of the objects given; the area is as long as is told.
            unsafe {
                // An error once there are no more.
                let kind = transform.GetOutputAvailableType(0, i)?;
                i += 1;
                if kind.GetGUID(&MF_MT_SUBTYPE)? != MFVideoFormat_NV12 {
                    continue;
                }
                transform.SetOutputType(0, &kind, 0)?;
                let size = kind.GetUINT64(&MF_MT_FRAME_SIZE)?;
                let (width, lines) = ((size >> 32) as usize, (size & u64::from(u32::MAX)) as usize);
                let mut area = [0; size_of::<MFVideoArea>()];
                let shown = (kind.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area, None))
                    .map(|()| std::ptr::read_unaligned(area.as_ptr().cast::<MFVideoArea>()));
                let (left, top, shown_width, shown_height) = match shown {
                    Ok(area) => (
                        area.OffsetX.value.max(0) as usize,
                        area.OffsetY.value.max(0) as usize,
                        area.Area.cx.max(0) as usize,
                        area.Area.cy.max(0) as usize,
                    ),
                    Err(_) => (0, 0, width, lines),
                };
                return Ok(Self {
                    stride: (kind.GetUINT32(&MF_MT_DEFAULT_STRIDE)).map_or(width, |stride| stride as usize),
                    lines,
                    left,
                    top,
                    width: shown_width.min(width.saturating_sub(left)),
                    height: shown_height.min(lines.saturating_sub(top)),
                    hd: match kind.GetUINT32(&MF_MT_YUV_MATRIX) {
                        Ok(matrix) if matrix == MFVideoTransferMatrix_BT601.0 as u32 => Some(false),
                        Ok(matrix) if matrix == MFVideoTransferMatrix_BT709.0 as u32 => Some(true),
                        _ => None,
                    },
                    full: (kind.GetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE))
                        .is_ok_and(|range| range == MFNominalRange_0_255.0 as u32),
                });
            }
        }
    }

    fn copied(&self, sample: &IMFSample) -> Result<Decoded> {
        // SAFETY: the buffer is read while it is locked, as far as it is told to be long.
        let (at, bytes) = unsafe {
            let buffer = sample.ConvertToContiguousBuffer()?;
            let (mut from, mut length) = (std::ptr::null_mut(), 0);
            buffer.Lock(&mut from, None, Some(&mut length))?;
            let bytes = std::slice::from_raw_parts(from, length as usize).to_vec();
            buffer.Unlock()?;
            (sample.GetSampleTime()? as f64 / TICKS, bytes)
        };
        let chroma = |which: usize| Plane {
            buffer: 0,
            from: self.stride * (self.lines + self.top / 2) + self.left / 2 * 2 + which,
            step: 2,
            stride: self.stride,
        };
        Ok(Decoded {
            at,
            width: self.width,
            height: self.height,
            buffers: vec![bytes],
            planes: [
                Plane {
                    buffer: 0,
                    from: self.stride * self.top + self.left,
                    step: 1,
                    stride: self.stride,
                },
                chroma(0),
                chroma(1),
            ],
            fewer: (1, 1),
            hd: self.hd,
            full: self.full,
        })
    }
}

impl Decoder for Hardware {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> std::result::Result<(), Reason> {
        let units = units(&sample.data, self.config.length).ok_or(BROKEN)?;
        // Once: it is given all the same as it comes again, after the first or where there is none.
        self.lost = self.fresh && sample.key && !self.lost && units.iter().any(|unit| needs_others(unit));
        if self.lost {
            return Ok(());
        }
        let data = self.marked(&units);
        self.give(sample.at, &data, decoded).map_err(|_| BROKEN.into())
    }

    fn finish(&mut self, decoded: &mut Vec<Decoded>) -> std::result::Result<(), Reason> {
        self.tell(&[MFT_MESSAGE_NOTIFY_END_OF_STREAM, MFT_MESSAGE_COMMAND_DRAIN])
            .and_then(|()| self.collect(decoded))
            .map_err(|_| BROKEN.into())
    }

    fn reset(&mut self) -> std::result::Result<(), Reason> {
        self.fresh = true;
        self.lost = false;
        self.tell(&[MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_START_OF_STREAM])
            .map_err(|_| BROKEN.into())
    }

    fn lost(&self) -> bool {
        self.lost
    }
}

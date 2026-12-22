// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! H.264, the pictures of most mp4 and mov files, by what the OS has for it: VideoToolbox on macOS
//! (`h264/video_toolbox.rs`) and Media Foundation on Windows (`h264/media_foundation.rs`). Gasho brings no decoder of
//! its own, whose patents may be for the one who distributes it to license: none is played on Linux.

use super::movie::Decoder;

#[cfg(target_os = "windows")]
mod media_foundation;
#[cfg(target_os = "macos")]
mod video_toolbox;

#[cfg(target_os = "windows")]
use media_foundation::Hardware;
#[cfg(target_os = "macos")]
use video_toolbox::Hardware;

/// Why no H.264 is played here.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(super) const NOT_HERE: &str =
    "この動画は再生できません。この OS では、H.264 の映像を再生できません。別のアプリでは、開けることがあります。";
#[cfg(target_os = "windows")]
pub(super) const NOT_HERE: &str =
    "この動画は再生できません。この Windows には、H.264 の映像を再生する機能（Media Foundation）がありません。";

/// What decodes the pictures of a track that tells `config` of them (`avcC`).
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(super) fn decoder(_config: &[u8]) -> Result<Box<dyn Decoder>, String> {
    Err(NOT_HERE.into())
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(super) fn decoder(config: &[u8]) -> Result<Box<dyn Decoder>, String> {
    let config = Config::of(config).ok_or(super::movie::BROKEN)?;
    Ok(Box::new(Hardware::new(config)?))
}

/// What a track tells of its pictures.
#[cfg(any(target_os = "macos", target_os = "windows"))]
struct Config {
    /// How many bytes tell the length of each unit of a picture.
    length: usize,
    /// The units that tell how all the pictures are coded (SPS, then PPS).
    sets: Vec<Vec<u8>>,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl Config {
    fn of(config: &[u8]) -> Option<Self> {
        let length = usize::from(config.get(4)? & 0b11) + 1;
        let mut sets = Vec::new();
        let mut rest = config.get(5..)?;
        for of_count in [0b1_1111, 0xff] {
            let (&count, after) = rest.split_first()?;
            rest = after;
            for _ in 0..count & of_count {
                let (size, after) = rest.split_first_chunk::<2>()?;
                let (set, after) = after.split_at_checked(usize::from(u16::from_be_bytes(*size)))?;
                sets.push(set.to_vec());
                rest = after;
            }
            if sets.is_empty() {
                return None;
            }
        }
        Some(Self { length, sets })
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the app and the process that reads a video say to each other, on that process's standard input and output. A
//! message is the length of its JSON and that of the bytes that go with it, then both.

use std::io::{self, Read, Write};

use gasho_gpui::i18n;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// The longest message taken, its bytes counted.
const MAX_MESSAGE: usize = 256 * 1024 * 1024;

/// Why a video, or its sound, is not played. The process that reads it does not know the language of the window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Reason {
    /// The id of what is said of it ([`i18n::text`]).
    pub(super) id: String,
    /// What that names, as `{ $what }`: a codec, or what the OS answered.
    what: Option<String>,
}

impl From<&str> for Reason {
    fn from(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            what: None,
        }
    }
}

impl Reason {
    pub(super) fn naming(id: &str, what: impl ToString) -> Self {
        Self {
            id: id.to_owned(),
            what: Some(what.to_string()),
        }
    }

    pub(super) fn text(&self) -> String {
        match &self.what {
            Some(what) => i18n::text_with(&self.id, [("what", what.as_str().into())]),
            None => i18n::text(&self.id).into(),
        }
    }
}

/// What the app says.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(super) enum Ask {
    /// The picture shown at `go_to`, in seconds, or else the one after the last picture given. Of those after it that
    /// are shown at `late` or before, all but the last may be left out. It is made no smaller than it takes to be shown
    /// in the box `within`.
    Picture {
        go_to: Option<f64>,
        late: f64,
        within: (u32, u32),
    },
    /// The part of the sound of this number, from 0, of [`super::SOUND_PART`] frames.
    Sound(u64),
    /// The bytes of the file asked for with [`Answer::Read`], which go with it.
    Bytes,
}

/// What the process says: [`Answer::Facts`] or [`Answer::Refused`] once it is started, then an answer to each ask.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Answer {
    /// Asks for `length` bytes of the file, from its byte `from` on, to go on with.
    Read {
        from: u64,
        length: u64,
    },
    Facts(Facts),
    /// A picture, whose planes (`picture.rs`) go with it.
    Picture(Shown),
    /// There is no picture after the last.
    Ended,
    /// The left and the right of each frame of the part asked for go with it, 16 bits each, the low byte first.
    Sound,
    /// Why the video cannot be played.
    Refused(Reason),
}

/// What is told of a video before it is played.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Facts {
    /// In seconds.
    pub(super) length: f64,
    /// The frames a second of its sound, when it has one that is played.
    pub(super) rate: Option<u32>,
    /// Why the sound it has is not.
    pub(super) mute: Option<Reason>,
}

/// A picture as it is to be drawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Shown {
    /// When it is shown, in seconds.
    pub(super) at: f64,
    pub(super) width: u32,
    pub(super) height: u32,
    /// Its size were it not made smaller, and how many times it was.
    pub(super) whole: (u32, u32),
    pub(super) times: u32,
    /// Its colors are those of BT.709, not of BT.601.
    pub(super) hd: bool,
    /// They take all of a byte, not 16 to 235.
    pub(super) full: bool,
}

pub(super) fn send(output: &mut impl Write, message: &impl Serialize, bytes: &[u8]) -> io::Result<()> {
    let json = serde_json::to_vec(message)?;
    for length in [json.len(), bytes.len()] {
        output.write_all(&u32::try_from(length).map_err(io::Error::other)?.to_be_bytes())?;
    }
    output.write_all(&json)?;
    output.write_all(bytes)?;
    output.flush()
}

pub(super) fn receive<M: DeserializeOwned>(input: &mut impl Read) -> io::Result<(M, Vec<u8>)> {
    let mut lengths = [0; 2];
    for length in &mut lengths {
        let mut bytes = [0; 4];
        input.read_exact(&mut bytes)?;
        *length = u32::from_be_bytes(bytes) as usize;
    }
    let [json, bytes] = lengths;
    if json.saturating_add(bytes) > MAX_MESSAGE {
        return Err(io::Error::other("the message is too long"));
    }
    let [mut json, mut bytes] = [json, bytes].map(|length| vec![0; length]);
    input.read_exact(&mut json)?;
    input.read_exact(&mut bytes)?;
    Ok((serde_json::from_slice(&json)?, bytes))
}

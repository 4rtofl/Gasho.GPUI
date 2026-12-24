// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An mp4 or a mov, by `re_mp4`: where each coded picture and each packet of the sound is, all told at its start or at
//! its end, and none of what is in them read before it is asked for.

use std::io::{Seek, SeekFrom};

use re_mp4::{Mp4, StsdBoxContent, Track};
use symphonia::core::codecs::audio::AudioCodecParameters;
use symphonia::core::codecs::audio::well_known::CODEC_ID_AAC;

use super::file::File;
use super::h264;
use super::movie::{self, BROKEN, Decoder, Movie, NO_PICTURE, Pictures, not_played};
use super::picture::Turn;
use super::voice::{self, Packet, Packets, Voice};
use super::vp9::Vp9;

/// The frames a second an AAC sound has, by the number that tells them.
const AAC_RATES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8000, 7350,
];
/// What is said of an AAC sound that symphonia does not decode: HE-AAC is one.
const AAC: &str = "この種類の AAC の音";

pub(super) fn open(file: &File) -> Result<Movie, String> {
    // It is read from the start, where the clone of a file that was read a little is not.
    let mut start = file.clone();
    start.seek(SeekFrom::Start(0)).map_err(|_| BROKEN)?;
    let mp4 = Mp4::read(start, file.size()).map_err(|_| BROKEN)?;
    // A cover comes beside the pictures as a track of its own: the first that can be decoded is shown.
    let mut why = NO_PICTURE.to_owned();
    let mut shown = None;
    for track in tracks(&mp4, *b"vide") {
        match decoder(track, &mp4) {
            Ok(decoder) => {
                shown = Some((track, decoder));
                break;
            }
            Err(not) if why == NO_PICTURE => why = not,
            Err(_) => {}
        }
    }
    let (track, decoder) = shown.ok_or(why)?;
    let matrix = &track.trak(&mp4).tkhd.matrix;
    let turn = Turn::of([matrix.a, matrix.b, matrix.c, matrix.d]);
    let pictures = Coded::of(track, file);
    let sound = tracks(&mp4, *b"soun").next();
    let length = sound.map_or(0., Coded::length).max(Coded::length(track));
    let voice = sound.map(|sound| voice(sound, &mp4, Coded::of(sound, file), length));
    Ok(Movie {
        length,
        turn,
        voice,
        pictures: Pictures::new(Box::new(pictures), decoder),
    })
}

/// The tracks of `mp4` that are of `handler` and have something in them.
fn tracks(mp4: &Mp4, handler: [u8; 4]) -> impl Iterator<Item = &Track> {
    (mp4.tracks().values())
        .filter(move |track| track.trak(mp4).mdia.hdlr.handler_type.value == handler && !track.samples.is_empty())
}

fn decoder(track: &Track, mp4: &Mp4) -> Result<Box<dyn Decoder>, String> {
    let codec: String = match &track.trak(mp4).mdia.minf.stbl.stsd.contents {
        StsdBoxContent::Avc1(_) => return h264::decoder(&track.raw_codec_config(mp4).unwrap_or_default()),
        StsdBoxContent::Vp09(_) => return Ok(Box::new(Vp9::new())),
        StsdBoxContent::Hvc1(_) | StsdBoxContent::Hev1(_) => "HEVC".into(),
        StsdBoxContent::Av01(_) => "AV1".into(),
        StsdBoxContent::Vp08(_) => "VP8".into(),
        StsdBoxContent::Unknown(code) => match &code.value {
            b"apco" | b"apcs" | b"apcn" | b"apch" | b"ap4h" | b"ap4x" => "ProRes".into(),
            b"dvh1" | b"dvhe" => "Dolby Vision".into(),
            b"mp4v" => "MPEG-4 Visual".into(),
            b"jpeg" | b"mjpa" | b"mjpb" => "Motion JPEG".into(),
            code => String::from_utf8_lossy(code).trim().to_owned(),
        },
        StsdBoxContent::Mp4a(_) | StsdBoxContent::Tx3g(_) => return Err(BROKEN.into()),
    };
    Err(not_played(&codec))
}

/// The sound of `track`, whose packets are `packets`, of a video of `length` seconds.
fn voice(track: &Track, mp4: &Mp4, packets: Coded, length: f64) -> Result<Voice, String> {
    let entry = match &track.trak(mp4).mdia.minf.stbl.stsd.contents {
        StsdBoxContent::Mp4a(entry) => entry,
        StsdBoxContent::Unknown(code) => {
            let codec = String::from_utf8_lossy(&code.value);
            return Err(voice::not_played(&format!("{} の音", codec.trim())));
        }
        _ => return Err(voice::not_played("この形式の音")),
    };
    let config = (entry.esds.as_ref())
        .map(|esds| &esds.es_desc.dec_config)
        .filter(|config| config.object_type_indication == 0x40)
        .ok_or_else(|| voice::not_played("AAC でない音"))?;
    let aac = &config.dec_specific;
    if !(1..=2).contains(&aac.chan_conf) {
        return Err(voice::not_played("3 チャンネル以上の AAC の音"));
    }
    let rate = (AAC_RATES.get(usize::from(aac.freq_index)).copied()).ok_or_else(|| voice::not_played(AAC))?;
    // What symphonia is told a sound is by, as the file has it: `re_mp4` keeps what it tells and not its bytes.
    let told = [
        (aac.profile << 3) | (aac.freq_index >> 1),
        (aac.freq_index << 7) | (aac.chan_conf << 3),
    ];
    let mut params = AudioCodecParameters::new();
    (params.for_codec(CODEC_ID_AAC))
        .with_sample_rate(rate)
        .with_extra_data(Box::new(told));
    Voice::by_symphonia(&params, AAC, Box::new(packets), length)
}

/// What a track has coded, in the order it is decoded.
struct Coded {
    file: File,
    samples: Vec<re_mp4::Sample>,
    /// For each, when the first of those after it is shown, in the track's ticks.
    settled: Vec<i64>,
    next: usize,
}

impl Coded {
    fn of(track: &Track, file: &File) -> Self {
        let mut settled = vec![i64::MAX; track.samples.len()];
        for i in (1..settled.len()).rev() {
            settled[i - 1] = settled[i].min(track.samples[i].composition_timestamp);
        }
        Self {
            file: file.clone(),
            samples: track.samples.clone(),
            settled,
            next: 0,
        }
    }

    /// When the last of `track` ends, in seconds.
    fn length(track: &Track) -> f64 {
        (track.samples.iter())
            .map(|sample| {
                seconds(
                    sample.composition_timestamp.saturating_add_unsigned(sample.duration),
                    sample,
                )
            })
            .fold(0., f64::max)
    }

    /// The next, and its place among them.
    fn read(&mut self) -> Option<(usize, Vec<u8>)> {
        let sample = self.samples.get(self.next)?;
        let data = self.file.part(sample.offset, sample.size)?;
        self.next += 1;
        Some((self.next - 1, data))
    }

    /// The place of the last that is shown, or heard, at `at` or before and that `may` be the first decoded.
    fn last_until(&self, at: f64, may: impl Fn(&re_mp4::Sample) -> bool) -> usize {
        (self.samples.iter())
            .rposition(|sample| may(sample) && seconds(sample.composition_timestamp, sample) <= at + movie::SAME)
            .unwrap_or(0)
    }
}

fn seconds(ticks: i64, sample: &re_mp4::Sample) -> f64 {
    ticks as f64 / sample.timescale.max(1) as f64
}

impl movie::Samples for Coded {
    fn go_to(&mut self, at: f64) -> Result<(), String> {
        self.next = self.last_until(at, |sample| sample.is_sync);
        Ok(())
    }

    fn next(&mut self) -> Option<movie::Sample> {
        let (i, data) = self.read()?;
        let sample = &self.samples[i];
        Some(movie::Sample {
            data,
            at: seconds(sample.composition_timestamp, sample),
            settled: match self.settled[i] {
                i64::MAX => f64::INFINITY,
                ticks => seconds(ticks, sample),
            },
        })
    }
}

impl Packets for Coded {
    fn go_to(&mut self, at: f64) {
        self.next = self.last_until(at, |_| true);
    }

    fn next(&mut self) -> Option<Packet> {
        let (i, data) = self.read()?;
        let sample = &self.samples[i];
        Some(Packet {
            data,
            at: seconds(sample.composition_timestamp, sample),
        })
    }
}

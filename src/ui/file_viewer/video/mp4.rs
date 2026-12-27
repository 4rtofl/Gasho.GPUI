// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An mp4 or a mov, by `re_mp4`: where each coded picture and each packet of the sound is, all told at its start or at
//! its end, and none of what is in them read before it is asked for.

use std::io::{self, Read, Seek, SeekFrom};

use re_mp4::{Mp4, StsdBoxContent, TfhdBox, Track};
use symphonia::core::codecs::audio::AudioCodecParameters;
use symphonia::core::codecs::audio::well_known::CODEC_ID_AAC;

use super::file::File;
use super::h264;
use super::movie::{self, BROKEN, Decoder, Movie, NO_PICTURE, Pictures, not_played};
use super::picture::{Turn, pixel};
use super::voice::{self, Packet, Packets, Voice};
use super::vp9::Vp9;

/// The frames a second an AAC sound has, by the number that tells them.
const AAC_RATES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8000, 7350,
];
/// What is said of an AAC sound that symphonia does not decode: HE-AAC is one.
const AAC: &str = "この種類の AAC の音";
/// How many times `re_mp4` may go back in the file: over a box that tells that it takes no room, it does for ever, and it
/// does a few times for each track of a file that is whole.
const BACK: u32 = 1000;

pub(super) fn open(file: &File) -> Result<Movie, String> {
    let mp4 = Mp4::read(Tables::of(file.clone()), file.size()).map_err(|_| BROKEN)?;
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
    let mut pictures = Coded::of(track, &mp4, file);
    let sound = tracks(&mp4, *b"soun").next();
    let mut packets = sound.map(|sound| Coded::of(sound, &mp4, file));
    // The fragments of a camera may tell their times from when it was turned on.
    let start = (packets.iter()).fold(pictures.starts(), |start, packets| start.min(packets.starts()));
    for coded in std::iter::once(&mut pictures).chain(&mut packets) {
        coded.late -= start.max(0.);
        coded.end -= start.max(0.);
    }
    let length = (packets.iter()).fold(pictures.ends(), |length, packets| length.max(packets.ends()));
    let voice = (sound.zip(packets)).map(|(sound, packets)| voice(sound, &mp4, packets, length));
    let (late, end) = (pictures.late, pictures.end);
    Ok(Movie {
        length,
        turn,
        pixel: pixel_of(track, &mp4),
        voice,
        pictures: Pictures::new(Box::new(pictures), decoder).placed(late, end),
    })
}

/// How many times wider than high the pixels of `track` are: it tells how large it is shown, before it is turned.
fn pixel_of(track: &Track, mp4: &Mp4) -> f64 {
    let coded = match &track.trak(mp4).mdia.minf.stbl.stsd.contents {
        StsdBoxContent::Avc1(entry) => (entry.width, entry.height),
        StsdBoxContent::Vp09(entry) => (entry.width, entry.height),
        _ => return 1.,
    };
    let shown = (f64::from(track.width), f64::from(track.height));
    pixel(shown, (f64::from(coded.0), f64::from(coded.1)))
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

/// The file as `re_mp4` is to read what it tells, from its start.
struct Tables {
    file: File,
    /// Where the types are of the boxes that tell people what it is and whom it is by, which are given as free room:
    /// `re_mp4` cannot read some that QuickTime ends with no more than a zero, and nothing is taken from them here.
    for_people: Vec<u64>,
    at: u64,
    /// How many times it went back.
    back: u32,
}

impl Tables {
    fn of(mut file: File) -> Self {
        Self {
            for_people: for_people(&mut file).unwrap_or_default(),
            file,
            at: 0,
            back: 0,
        }
    }
}

impl Read for Tables {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.file.seek(SeekFrom::Start(self.at))?;
        let count = self.file.read(into)?;
        let from = self.at;
        self.at += count as u64;
        let first = self.for_people.partition_point(|kind| kind + 4 <= from);
        for kind in self.for_people[first..].iter().take_while(|kind| **kind < self.at) {
            for (place, byte) in (*kind..).zip(*b"free") {
                if (from..self.at).contains(&place) {
                    into[(place - from) as usize] = byte;
                }
            }
        }
        Ok(count)
    }
}

impl Seek for Tables {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        // Where the file is, it is only as it is read.
        self.file.seek(SeekFrom::Start(self.at))?;
        let to = self.file.seek(to)?;
        self.back += u32::from(to < self.at);
        if self.back > BACK {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.at = to;
        Ok(to)
    }
}

/// Where the types are of the boxes for people in the `moov` of `file` and in its tracks, in the order they are in.
fn for_people(file: &mut File) -> Option<Vec<u64>> {
    let mut at = 0;
    let moov = loop {
        let (kind, from, end) = head(file, at)?;
        if kind == *b"moov" {
            break (from, end);
        }
        at = end;
    };
    let mut found = Vec::new();
    let mut within = vec![moov];
    while let Some((mut at, end)) = within.pop() {
        while let Some((kind, from, next)) = head(file, at).filter(|(_, _, next)| *next <= end) {
            match &kind {
                b"trak" => within.push((from, next)),
                b"udta" | b"meta" => found.push(at + 4),
                _ => {}
            }
            at = next;
        }
    }
    found.sort_unstable();
    Some(found)
}

/// Of the box at `at` in `file`, the type, and where what is in it starts and ends.
fn head(file: &mut File, at: u64) -> Option<([u8; 4], u64, u64)> {
    let head = file.part(at, 8)?;
    let (size, kind) = (*head.first_chunk::<4>()?, *head.last_chunk::<4>()?);
    let (from, size) = match u32::from_be_bytes(size) {
        1 => {
            let size = file.part(at + 8, 8)?;
            (at + 16, u64::from_be_bytes(*size.first_chunk::<8>()?))
        }
        size => (at + 8, u64::from(size)),
    };
    let end = at.checked_add(size).filter(|end| *end >= from)?;
    Some((kind, from, end))
}

/// What a track has coded, in the order it is decoded.
struct Coded {
    file: File,
    samples: Vec<re_mp4::Sample>,
    /// For each, when the first of those after it is shown, in the track's ticks.
    settled: Vec<i64>,
    next: usize,
    /// How much later, in seconds, it is shown or heard in the video than its own times tell: earlier when negative.
    late: f64,
    /// When no more of it is, in the video.
    end: f64,
}

impl Coded {
    fn of(track: &Track, mp4: &Mp4, file: &File) -> Self {
        let Placed { moved, late, end } = placed(track, mp4);
        let mut samples = track.samples.clone();
        samples.truncate(samples.len() - in_fragments(track, mp4));
        let fragments = fragments(track, mp4, &samples);
        samples.extend(fragments.into_iter().map(|sample| re_mp4::Sample {
            composition_timestamp: sample.composition_timestamp.saturating_sub(moved),
            ..sample
        }));
        let mut settled = vec![i64::MAX; samples.len()];
        for i in (1..settled.len()).rev() {
            settled[i - 1] = settled[i].min(samples[i].composition_timestamp);
        }
        let mut coded = Self {
            file: file.clone(),
            samples,
            settled,
            next: 0,
            late,
            end,
        };
        if coded.starts().max(0.) + 2. * movie::SAME >= coded.end {
            coded.end = f64::INFINITY;
        }
        coded
    }

    /// When the first of it is shown or heard in the video, or would be.
    fn starts(&self) -> f64 {
        let first = (self.samples.iter())
            .map(|sample| seconds(sample.composition_timestamp, sample))
            .fold(f64::INFINITY, f64::min);
        first + self.late
    }

    /// When the last of it ends in the video.
    fn ends(&self) -> f64 {
        let last = (self.samples.iter())
            .map(|sample| {
                let end = sample.composition_timestamp.saturating_add_unsigned(sample.duration);
                seconds(end, sample)
            })
            .fold(0., f64::max);
        (last + self.late).clamp(0., self.end)
    }

    /// The next, and its place among them.
    fn read(&mut self) -> Option<(usize, Vec<u8>)> {
        let sample = self.samples.get(self.next)?;
        let data = self.file.part(sample.offset, sample.size)?;
        self.next += 1;
        Some((self.next - 1, data))
    }

    /// The place of the last that is at `at` of its own times or before and that `may` be the first decoded.
    fn last_until(&self, at: f64, may: impl Fn(&re_mp4::Sample) -> bool) -> usize {
        (self.samples.iter())
            .rposition(|sample| may(sample) && seconds(sample.composition_timestamp, sample) <= at + movie::SAME)
            .unwrap_or(0)
    }
}

/// Where a track is in the video.
struct Placed {
    /// How much sooner `re_mp4` tells the samples of the tables than they are, in the track's ticks: those of the
    /// fragments, which may come after them, it leaves as they are.
    moved: i64,
    /// How much later it is shown or heard than the samples of the tables tell, and when it ends, both in seconds.
    late: f64,
    end: f64,
}

/// Where `track` is, by its list of edits. Of a list that puts several parts of it together, only the first is followed,
/// to its end.
fn placed(track: &Track, mp4: &Mp4) -> Placed {
    let trak = track.trak(mp4);
    let tables = &trak.mdia.minf.stbl;
    // `re_mp4` moves the samples of the tables for the first shown to be at 0, and the edits tell the times before that. The
    // first is decoded at 0 before it is moved; it is also moved by as much as one is shown before it is decoded.
    let moved = match track.samples.first() {
        Some(first) if tables.stsz.sample_count > 0 => {
            let before = (tables.ctts.iter().flat_map(|ctts| &ctts.entries))
                .map(|entry| -i64::from(entry.sample_offset))
                .fold(0, i64::max);
            -first.decode_timestamp - before
        }
        _ => 0,
    };
    let tick = 1. / track.timescale.max(1) as f64;
    let movie_tick = 1. / f64::from(mp4.moov.mvhd.timescale.max(1));
    let list = trak.edts.as_ref().and_then(|edts| edts.elst.as_ref());
    let edits = list.map_or(&[][..], |list| list.entries.as_slice());
    // One that has nothing of the track, which comes later by as long.
    let empty = |time: u64| time == u64::MAX || time == u64::from(u32::MAX);
    let mut parts = edits.iter().filter(|edit| !empty(edit.media_time));
    let late: f64 = (edits.iter().take_while(|edit| empty(edit.media_time)))
        .map(|edit| edit.segment_duration as f64 * movie_tick)
        .sum();
    let Some(part) = parts.next() else {
        let moved = moved.max(0);
        return Placed {
            moved,
            late: late + moved as f64 * tick,
            end: f64::INFINITY,
        };
    };
    // One of a file in fragments tells no length, or that of what its tables have.
    let end = if part.segment_duration == 0 || parts.next().is_some() || in_fragments(track, mp4) > 0 {
        f64::INFINITY
    } else {
        late + part.segment_duration as f64 * movie_tick
    };
    Placed {
        moved,
        late: late + (moved as f64 - part.media_time as f64) * tick,
        end,
    }
}

/// How many samples of `track` are in the fragments of `mp4`: `re_mp4` has them after those of the tables.
fn in_fragments(track: &Track, mp4: &Mp4) -> usize {
    (mp4.moofs.iter().flat_map(|moof| &moof.trafs))
        .filter(|traf| traf.tfhd.track_id == track.track_id)
        .flat_map(|traf| &traf.truns)
        .map(|run| run.sample_count as usize)
        .sum()
}

/// The samples of `track` in the fragments of `mp4`, after those of its `tables`. `re_mp4` has each run of them go on from
/// the one before, in the file and in time, whatever is told of where it is and when.
fn fragments(track: &Track, mp4: &Mp4, tables: &[re_mp4::Sample]) -> Vec<re_mp4::Sample> {
    let usuals = mp4.moov.mvex.as_ref().map_or(&[][..], |mvex| mvex.trexs.as_slice());
    let mut samples = Vec::new();
    // When the next is decoded: at first, once those of the tables are.
    let lasts = (track.trak(mp4).mdia.minf.stbl.stts.entries.last()).map_or(0, |run| i64::from(run.sample_delta));
    let mut at = match (tables.first(), tables.last()) {
        (Some(first), Some(last)) => last.decode_timestamp - first.decode_timestamp + lasts,
        _ => 0,
    };
    // How much later they are than they are told to be: one that starts again after another goes on from it.
    let mut later = 0;
    for moof in &mp4.moofs {
        // Where the last run ends in the file.
        let mut from = moof.start;
        for traf in &moof.trafs {
            let head = &traf.tfhd;
            let usual = usuals.iter().find(|usual| usual.track_id == head.track_id);
            let duration = (head.default_sample_duration).or(usual.map(|usual| usual.default_sample_duration));
            let size = (head.default_sample_size).or(usual.map(|usual| usual.default_sample_size));
            let flags = (head.default_sample_flags).or(usual.map(|usual| usual.default_sample_flags));
            let base = match head.base_data_offset {
                Some(base) => base,
                None if head.flags & TfhdBox::FLAG_DEFAULT_BASE_IS_MOOF != 0 => moof.start,
                None => from,
            };
            from = base;
            let of_it = head.track_id == track.track_id;
            if let Some(told) = traf.tfdt.as_ref().filter(|_| of_it) {
                let told = told.base_media_decode_time.cast_signed();
                if told.saturating_add(later).saturating_add_unsigned(track.timescale) < at {
                    later = at.saturating_sub(told);
                }
                at = told.saturating_add(later);
            }
            for run in &traf.truns {
                if let Some(offset) = run.data_offset {
                    from = base.saturating_add_signed(offset.into());
                }
                for i in 0..run.sample_count as usize {
                    let size = u64::from(run.sample_sizes.get(i).copied().or(size).unwrap_or(0));
                    if of_it {
                        let duration = u64::from(run.sample_durations.get(i).copied().or(duration).unwrap_or(0));
                        let first = run.first_sample_flags.filter(|_| i == 0);
                        let flags = run.sample_flags.get(i).copied().or(first).or(flags).unwrap_or(0);
                        // It may be shown before it is decoded.
                        let shown = run.sample_cts.get(i).map_or(0, |late| i64::from(late.cast_signed()));
                        samples.push(re_mp4::Sample {
                            id: 0,
                            is_sync: flags & (1 << 16) == 0,
                            size,
                            offset: from,
                            timescale: track.timescale,
                            decode_timestamp: at,
                            composition_timestamp: at.saturating_add(shown),
                            duration,
                        });
                        at = at.saturating_add_unsigned(duration);
                    }
                    from = from.saturating_add(size);
                }
            }
        }
    }
    samples
}

fn seconds(ticks: i64, sample: &re_mp4::Sample) -> f64 {
    ticks as f64 / sample.timescale.max(1) as f64
}

impl movie::Samples for Coded {
    fn go_to(&mut self, at: f64) -> Result<(), String> {
        // A file cut short tells of more than it has.
        let size = self.file.size();
        let there = |sample: &re_mp4::Sample| (sample.offset.checked_add(sample.size)).is_some_and(|end| end <= size);
        self.next = self.last_until(at, |sample| sample.is_sync && there(sample));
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
            key: sample.is_sync,
        })
    }
}

impl Packets for Coded {
    fn go_to(&mut self, at: f64) {
        self.next = self.last_until(at - self.late, |_| true);
    }

    fn next(&mut self) -> Option<Packet> {
        let (i, data) = self.read()?;
        let sample = &self.samples[i];
        let at = seconds(sample.composition_timestamp, sample) + self.late;
        (at < self.end).then_some(Packet { data, at })
    }
}

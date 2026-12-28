// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An mp4 or a mov, by `re_mp4`: where each coded picture and each packet of the sound is, all told at its start or at
//! its end, and none of what is in them read before it is asked for.

use std::io::{self, Cursor, Read, Seek, SeekFrom};

use re_mp4::{FourCC, Mp4, ReadBox, StsdBox, StsdBoxContent, TfhdBox, Track, TrackId};
use symphonia::core::codecs::audio::AudioCodecParameters;
use symphonia::core::codecs::audio::well_known::CODEC_ID_AAC;

use super::file::File;
use super::h264;
use super::messages::Reason;
use super::movie::{self, BROKEN, Decoder, Look, Movie, NO_PICTURE, Part, Pictures, not_played};
use super::picture::{Decoded, Turn, pixel};
use super::voice::{Codec, LEAD, Packet, Packets, Voice};
use super::vp9::Vp9;

/// The frames a second an AAC sound has, by the number that tells them.
const AAC_RATES: [u32; 13] = [
    96_000, 88_200, 64_000, 48_000, 44_100, 32_000, 24_000, 22_050, 16_000, 12_000, 11_025, 8000, 7350,
];
/// The id of what is said of an AAC sound that symphonia does not decode: HE-AAC is one.
const AAC: &str = "viewer-video-sound-aac";
/// How many times `re_mp4` may go back in the file: over a box that tells that it takes no room, it does for ever, and it
/// does a few times for each track of a file that is whole.
const BACK: u32 = 1000;
/// How long two tracks may be shown or heard together, in seconds, and be one after another: their times are rounded.
const TOGETHER: f64 = 0.1;

pub(super) fn open(file: &File) -> Result<Movie, Reason> {
    let mp4 = Mp4::read(Ahead::of(Tables::of(file.clone())), file.size()).map_err(|_| BROKEN)?;
    // A cover comes beside the pictures as a track of its own: the first that can be decoded is shown.
    let mut why = Reason::from(NO_PICTURE);
    let mut shown = None;
    for track in tracks(&mp4, *b"vide") {
        match decoder(&track.trak(&mp4).mdia.minf.stbl.stsd.contents) {
            Ok(decoder) => {
                shown = Some((track, decoder));
                break;
            }
            Err(not) if why.id == NO_PICTURE => why = not,
            Err(_) => {}
        }
    }
    let (track, mut decoder) = shown.ok_or(why)?;
    // A picture alone is a cover.
    let others = tracks(&mp4, *b"vide").filter(|other| other.samples.len() > 1);
    let mut pictures = Coded::of(track, others, &mp4, file);
    let mut sounds = tracks(&mp4, *b"soun");
    let mut packets = sounds.next().map(|sound| Coded::of(sound, sounds, &mp4, file));
    // The fragments of a camera may tell their times from when it was turned on.
    let start = (packets.iter()).fold(pictures.starts(), |start, packets| start.min(packets.starts()));
    for part in (pictures.parts.iter_mut()).chain(packets.iter_mut().flat_map(|packets| &mut packets.parts)) {
        let start = start.max(0.);
        *part = Part {
            start: (part.start - start).max(0.),
            end: part.end - start,
            late: part.late - start,
            ..*part
        };
    }
    let length = (packets.iter()).fold(pictures.ends(), |length, packets| length.max(packets.ends()));
    let voice = packets.map(|packets| voice(packets, length));
    let ways: Vec<_> = pictures.ways().cloned().collect();
    if ways.len() > 1 {
        // Said now, and not once it comes to those that cannot be decoded.
        for way in &ways {
            self::decoder(way)?;
        }
        decoder = Box::new(Several { ways, way: 0, decoder });
    }
    let looks = (pictures.tracks.iter())
        .map(|listed| look(&mp4.tracks()[&listed.id], &mp4))
        .collect();
    let parts = pictures.parts.clone();
    Ok(Movie {
        length,
        looks,
        voice,
        pictures: Pictures::new(Box::new(pictures), decoder, parts),
    })
}

/// How the pictures of `track` are to be shown.
fn look(track: &Track, mp4: &Mp4) -> Look {
    let matrix = &track.trak(mp4).tkhd.matrix;
    Look {
        turn: Turn::of([matrix.a, matrix.b, matrix.c, matrix.d]),
        pixel: pixel_of(track, mp4),
    }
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

/// The tracks of `mp4` that are of `handler` and have something in them. One all of which was taken out tells that it takes
/// no time, as may any of a file in fragments.
fn tracks(mp4: &Mp4, handler: [u8; 4]) -> impl Iterator<Item = &Track> {
    let takes_time = move |track: &Track| track.trak(mp4).tkhd.duration > 0;
    let told = mp4.moofs.is_empty() && mp4.tracks().values().any(takes_time);
    (mp4.tracks().values())
        .filter(move |track| track.trak(mp4).mdia.hdlr.handler_type.value == handler && !track.samples.is_empty())
        .filter(move |track| !told || takes_time(track))
}

/// What decodes the pictures coded in `way`.
fn decoder(way: &StsdBoxContent) -> Result<Box<dyn Decoder>, Reason> {
    let codec: String = match way {
        StsdBoxContent::Avc1(entry) => return h264::decoder(&entry.avcc.raw),
        StsdBoxContent::Vp09(_) => return Ok(Box::new(Vp9::new())),
        StsdBoxContent::Hvc1(_) | StsdBoxContent::Hev1(_) => "HEVC".into(),
        StsdBoxContent::Av01(_) => "AV1".into(),
        StsdBoxContent::Vp08(_) => "VP8".into(),
        StsdBoxContent::Unknown(code) => match &code.value {
            b"apco" | b"apcs" | b"apcn" | b"apch" | b"ap4h" | b"ap4x" => "ProRes".into(),
            b"dvh1" | b"dvhe" => "Dolby Vision".into(),
            b"mp4v" => "MPEG-4 Visual".into(),
            b"jpeg" | b"mjpa" | b"mjpb" => "Motion JPEG".into(),
            // `re_mp4` knows these, and could not read what this tells.
            b"avc1" | b"vp09" => return Err(BROKEN.into()),
            code => String::from_utf8_lossy(code).trim().to_owned(),
        },
        StsdBoxContent::Mp4a(_) | StsdBoxContent::Tx3g(_) => return Err(BROKEN.into()),
    };
    Err(not_played(&codec))
}

/// What decodes pictures that are coded in several ways, one after another: for each, another.
struct Several {
    ways: Vec<StsdBoxContent>,
    /// The one the last picture was coded in, and what decodes those.
    way: usize,
    decoder: Box<dyn Decoder>,
}

impl Decoder for Several {
    fn decode(&mut self, sample: &movie::Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        if sample.way != self.way {
            let next = decoder(&self.ways[sample.way])?;
            // Those it still has come before, if it can tell them.
            let _ = self.decoder.finish(decoded);
            (self.way, self.decoder) = (sample.way, next);
        }
        self.decoder.decode(sample, decoded)
    }

    fn finish(&mut self, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        self.decoder.finish(decoded)
    }

    fn reset(&mut self) -> Result<(), Reason> {
        self.decoder.reset()
    }

    fn needs_key(&self) -> bool {
        self.decoder.needs_key()
    }

    fn lost(&self) -> bool {
        self.decoder.lost()
    }
}

/// The sound of a video of `length` seconds, whose packets are `packets`.
fn voice(packets: Coded, length: f64) -> Result<Voice, Reason> {
    let mut codecs = packets.ways().map(codec).collect::<Vec<_>>().into_iter();
    let first = codecs.next().unwrap_or_else(|| Err(AAC.into()))?;
    Ok(Voice::new(first, codecs.map(Result::ok), Box::new(packets), length))
}

/// What decodes a sound coded in `way`.
fn codec(way: &StsdBoxContent) -> Result<Codec, Reason> {
    let entry = match way {
        StsdBoxContent::Mp4a(entry) => entry,
        StsdBoxContent::Unknown(code) => {
            let codec = String::from_utf8_lossy(&code.value);
            return Err(Reason::naming("viewer-video-sound-codec", codec.trim()));
        }
        _ => return Err("viewer-video-sound-unknown".into()),
    };
    let config = (entry.esds.as_ref())
        .map(|esds| &esds.es_desc.dec_config)
        .filter(|config| config.object_type_indication == 0x40)
        .ok_or("viewer-video-sound-not-aac")?;
    let aac = &config.dec_specific;
    if !(1..=2).contains(&aac.chan_conf) {
        return Err("viewer-video-sound-aac-channels".into());
    }
    let rate = (AAC_RATES.get(usize::from(aac.freq_index)).copied()).ok_or(AAC)?;
    // What symphonia is told a sound is by, as the file has it: `re_mp4` keeps what it tells and not its bytes.
    let told = [
        (aac.profile << 3) | (aac.freq_index >> 1),
        (aac.freq_index << 7) | (aac.chan_conf << 3),
    ];
    let mut params = AudioCodecParameters::new();
    (params.for_codec(CODEC_ID_AAC))
        .with_sample_rate(rate)
        .with_extra_data(Box::new(told));
    Codec::by_symphonia(&params, AAC)
}

/// The ways `track` tells that it is coded in, of which `re_mp4` reads the first alone: a video joined from others that is
/// not coded again has those of each.
fn ways(track: &Track, mp4: &Mp4, file: &File) -> Vec<StsdBoxContent> {
    let stbl = &track.trak(mp4).mdia.minf.stbl;
    let mut ways = Vec::new();
    let mut file = file.clone();
    let before = (mp4.moov.traks.iter()).take_while(|trak| trak.tkhd.track_id != track.track_id);
    let boxes = [
        (b"moov", 0),
        (b"trak", before.count()),
        (b"mdia", 0),
        (b"minf", 0),
        (b"stbl", 0),
        (b"stsd", 0),
    ];
    let whole = (0, file.size());
    let told = (boxes.into_iter()).try_fold(whole, |within, (kind, before)| find(&mut file, within, kind, before));
    if let Some((from, end)) = told {
        // After how many there are.
        let mut at = from + 8;
        while let Some((kind, _, next)) = head(&mut file, at).filter(|(_, _, next)| *next <= end) {
            let Some(way) = file.part(at, next - at) else {
                break;
            };
            // As the only one there is, after the head of what they are in.
            let mut alone = Cursor::new([&[0; 16][..], &way].concat());
            alone.set_position(8);
            let told = StsdBox::read_box(&mut Ahead::of(alone), 16 + way.len() as u64);
            ways.push(told.map_or(StsdBoxContent::Unknown(FourCC { value: kind }), |told| told.contents));
            at = next;
        }
    }
    if ways.is_empty() {
        ways.push(stbl.stsd.contents.clone());
    }
    ways
}

/// What `re_mp4` reads, which it may go back in [`BACK`] times.
struct Ahead<R> {
    of: R,
    /// How many times it went back.
    back: u32,
}

impl<R> Ahead<R> {
    fn of(of: R) -> Self {
        Self { of, back: 0 }
    }
}

impl<R: Read> Read for Ahead<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.of.read(into)
    }
}

impl<R: Seek> Seek for Ahead<R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let from = self.of.stream_position()?;
        let to = self.of.seek(to)?;
        self.back += u32::from(to < from);
        if self.back > BACK {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(to)
    }
}

/// The file as `re_mp4` is to read what it tells, from its start.
struct Tables {
    file: File,
    /// Where the types are of the boxes that tell people what it is and whom it is by, which are given as free room:
    /// `re_mp4` cannot read some that QuickTime ends with no more than a zero, and nothing is taken from them here.
    for_people: Vec<u64>,
    at: u64,
}

impl Tables {
    fn of(mut file: File) -> Self {
        Self {
            for_people: for_people(&mut file).unwrap_or_default(),
            file,
            at: 0,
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
        self.at = self.file.seek(to)?;
        Ok(self.at)
    }
}

/// Where what is in a box of `kind` starts and ends in `file`, of those `within` another: the one after `before` others.
fn find(file: &mut File, within: (u64, u64), kind: &[u8; 4], mut before: usize) -> Option<(u64, u64)> {
    let (mut at, end) = within;
    while at < end {
        let (of, from, next) = head(file, at)?;
        if of == *kind {
            if before == 0 {
                return Some((from, next));
            }
            before -= 1;
        }
        at = next;
    }
    None
}

/// Where the types are of the boxes for people in the `moov` of `file` and in its tracks, in the order they are in.
fn for_people(file: &mut File) -> Option<Vec<u64>> {
    let whole = (0, file.size());
    let moov = find(file, whole, b"moov", 0)?;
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
struct Listed {
    /// The track's.
    id: TrackId,
    /// The ways it is coded in, and how many the tracks before it are.
    ways: Vec<StsdBoxContent>,
    before: usize,
    /// The id of each is which of its ways it is coded in, from 0.
    samples: Vec<re_mp4::Sample>,
    /// For each, when the first of those after it is shown, in the track's ticks.
    settled: Vec<i64>,
    next: usize,
    /// When the first of them starts and the last ends, by its own times, in seconds.
    first: f64,
    last: f64,
}

impl Listed {
    /// What `track` has, and where that is in the video.
    fn of(track: &Track, mp4: &Mp4, file: &File) -> (Self, Vec<Part>) {
        let Placed { moved, mut parts } = placed(track, mp4);
        let mut samples = track.samples.clone();
        samples.truncate(samples.len() - in_fragments(track, mp4));
        for (sample, way) in samples.iter_mut().zip(ways_in_tables(track, mp4)) {
            sample.id = way;
        }
        let fragments = fragments(track, mp4, &samples);
        samples.extend(fragments.into_iter().map(|sample| re_mp4::Sample {
            composition_timestamp: sample.composition_timestamp.saturating_sub(moved),
            ..sample
        }));
        let mut settled = vec![i64::MAX; samples.len()];
        for i in (1..settled.len()).rev() {
            settled[i - 1] = settled[i].min(samples[i].composition_timestamp);
        }
        let first = (samples.iter())
            .map(|sample| seconds(sample.composition_timestamp, sample))
            .fold(f64::INFINITY, f64::min);
        let last = (samples.iter())
            .map(|sample| {
                let end = sample.composition_timestamp.saturating_add_unsigned(sample.duration);
                seconds(end, sample)
            })
            .fold(0., f64::max);
        if let [part] = &mut parts[..]
            && (first + part.late).max(0.) + 2. * movie::SAME >= part.end
        {
            part.end = f64::INFINITY;
        }
        let ways = if samples.iter().any(|sample| sample.id > 0) {
            ways(track, mp4, file)
        } else {
            vec![track.trak(mp4).mdia.minf.stbl.stsd.contents.clone()]
        };
        let listed = Self {
            id: track.track_id,
            ways,
            before: 0,
            samples,
            settled,
            next: 0,
            first,
            last,
        };
        (listed, parts)
    }

    /// The place of the last that is at `at` of its own times or before and that `may` be the first decoded.
    fn last_until(&self, at: f64, may: impl Fn(&re_mp4::Sample) -> bool) -> usize {
        (self.samples.iter())
            .rposition(|sample| may(sample) && seconds(sample.composition_timestamp, sample) <= at + movie::SAME)
            .unwrap_or(0)
    }

    /// When the first of what `part` has starts in the video, and the last ends.
    fn span(&self, part: &Part) -> [f64; 2] {
        [self.first, self.last].map(|at| (at + part.late).clamp(part.start, part.end))
    }

    fn is_empty(&self, part: &Part) -> bool {
        let [start, end] = self.span(part);
        end <= start
    }

    /// Which of the ways of all the tracks `sample` is coded in.
    fn way(&self, sample: &re_mp4::Sample) -> usize {
        self.before + (sample.id as usize).min(self.ways.len() - 1)
    }
}

/// The pictures of a video, or its sound.
struct Coded {
    file: File,
    /// One, and those that are shown or heard before it or after: what is joined without being coded again from videos
    /// that are coded otherwise has a track for each.
    tracks: Vec<Listed>,
    /// Where they are in the video, in its order, and which of these its packets are read of.
    parts: Vec<Part>,
    part: usize,
    /// The track its pictures are read of.
    track: usize,
}

impl Coded {
    /// What `track` has, and those of `others` that are not shown or heard with it, as one in another language is.
    fn of<'a>(track: &'a Track, others: impl Iterator<Item = &'a Track>, mp4: &Mp4, file: &File) -> Self {
        let (listed, parts) = Listed::of(track, mp4, file);
        let mut coded = Self {
            file: file.clone(),
            tracks: vec![listed],
            parts,
            part: 0,
            track: 0,
        };
        for other in others.filter(|other| other.track_id != track.track_id) {
            let (listed, mut parts) = Listed::of(other, mp4, file);
            // One that ended before where the video was cut from has nothing in it.
            parts.retain(|part| !listed.is_empty(part));
            if !parts.is_empty() && !coded.is_with(&listed, &parts) {
                coded.join(listed, parts);
            }
        }
        coded
    }

    /// When the first of what `part` has starts in the video, and the last ends.
    fn span(&self, part: &Part) -> [f64; 2] {
        self.tracks[part.track].span(part)
    }

    /// Whether any of `parts`, which are of the track `other`, is shown or heard while any of these is.
    fn is_with(&self, other: &Listed, parts: &[Part]) -> bool {
        self.parts.iter().any(|part| {
            let [start, end] = self.span(part);
            parts.iter().map(|part| other.span(part)).any(|[starts, ends]| {
                let shorter = (end - start).min(ends - starts);
                end.min(ends) - start.max(starts) > TOGETHER.min(shorter / 2.)
            })
        })
    }

    /// Adds `parts`, which are of the track `other` and have something in them.
    fn join(&mut self, mut other: Listed, parts: Vec<Part>) {
        other.before = self.ways().count();
        self.parts.retain(|part| !self.tracks[part.track].is_empty(part));
        let track = self.tracks.len();
        self.tracks.push(other);
        self.parts.extend(parts.into_iter().map(|part| Part { track, ..part }));
        for part in &mut self.parts {
            part.start = self.tracks[part.track].span(part)[0];
        }
        self.parts.sort_by(|one, other| one.start.total_cmp(&other.start));
        for i in 1..self.parts.len() {
            self.parts[i - 1].end = self.parts[i - 1].end.min(self.parts[i].start);
        }
        self.parts.retain(|part| part.end > part.start);
    }

    /// The ways its tracks tell they are coded in.
    fn ways(&self) -> impl Iterator<Item = &StsdBoxContent> {
        self.tracks.iter().flat_map(|listed| &listed.ways)
    }

    /// When the first of it is shown or heard in the video.
    fn starts(&self) -> f64 {
        (self.parts.iter()).fold(f64::INFINITY, |start, part| start.min(self.span(part)[0]))
    }

    /// When the last of it ends in the video.
    fn ends(&self) -> f64 {
        (self.parts.iter()).fold(0., |end, part| end.max(self.span(part)[1]))
    }
}

/// Where a track is in the video.
struct Placed {
    /// How much sooner `re_mp4` tells the samples of the tables than they are, in the track's ticks: those of the
    /// fragments, which may come after them, it leaves as they are.
    moved: i64,
    /// Its parts by the times the samples of the tables tell, in the order of the video: one at least.
    parts: Vec<Part>,
}

/// Where `track` is, by its list of edits.
fn placed(track: &Track, mp4: &Mp4) -> Placed {
    let trak = track.trak(mp4);
    let tables = &trak.mdia.minf.stbl;
    // `re_mp4` moves the samples of the tables for the first shown to be at 0, and the edits tell the times before that. The
    // first is decoded at 0 before it is moved; it is also moved by as much as one is shown before it is decoded.
    let mut moved = match track.samples.first() {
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
    let mut parts = Vec::new();
    let mut at = 0.;
    for edit in list.map_or(&[][..], |list| list.entries.as_slice()) {
        let start = at;
        at += edit.segment_duration as f64 * movie_tick;
        // One that has nothing of the track, which comes later by as long.
        if edit.media_time != u64::MAX && edit.media_time != u64::from(u32::MAX) {
            parts.push(Part {
                start,
                end: at,
                late: start + (moved as f64 - edit.media_time as f64) * tick,
                track: 0,
            });
        }
    }
    // The last of a file in fragments tells no length, or that of what its tables have.
    let in_fragments = in_fragments(track, mp4) > 0;
    let alone = parts.len() == 1;
    if let Some(last) = parts.last_mut()
        && (in_fragments || (alone && last.end <= last.start))
    {
        last.end = f64::INFINITY;
    }
    parts.retain(|part| part.end > part.start);
    if parts.is_empty() {
        moved = moved.max(0);
        parts.push(Part {
            start: at,
            ..Part::whole(at + moved as f64 * tick)
        });
    }
    Placed { moved, parts }
}

/// Which of the ways `track` tells it is coded in each sample of its tables is of, from 0.
fn ways_in_tables(track: &Track, mp4: &Mp4) -> impl Iterator<Item = u32> {
    let runs = &track.trak(mp4).mdia.minf.stbl.stsc.entries;
    runs.iter().enumerate().flat_map(move |(i, run)| {
        let chunks = runs
            .get(i + 1)
            .map_or(u32::MAX, |next| next.first_chunk.saturating_sub(run.first_chunk));
        let samples = u64::from(chunks) * u64::from(run.samples_per_chunk);
        std::iter::repeat_n(run.sample_description_index.saturating_sub(1), samples as usize)
    })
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
    // How long the last is.
    let mut lasted = lasts.unsigned_abs();
    for moof in &mp4.moofs {
        // Where the last run ends in the file.
        let mut from = moof.start;
        for traf in &moof.trafs {
            let head = &traf.tfhd;
            let usual = usuals.iter().find(|usual| usual.track_id == head.track_id);
            let duration = (head.default_sample_duration).or(usual.map(|usual| usual.default_sample_duration));
            let size = (head.default_sample_size).or(usual.map(|usual| usual.default_sample_size));
            let flags = (head.default_sample_flags).or(usual.map(|usual| usual.default_sample_flags));
            let way = (head.sample_description_index).or(usual.map(|usual| usual.default_sample_description_index));
            let base = match head.base_data_offset {
                Some(base) => base,
                None if head.flags & TfhdBox::FLAG_DEFAULT_BASE_IS_MOOF != 0 => moof.start,
                None => from,
            };
            from = base;
            let of_it = head.track_id == track.track_id;
            let mut ends = None;
            if let Some(told) = traf.tfdt.as_ref().filter(|_| of_it) {
                let told = told.base_media_decode_time.cast_signed();
                if told.saturating_add(later).saturating_add_unsigned(track.timescale) < at {
                    later = at.saturating_sub(told);
                }
                let told = told.saturating_add(later);
                // ffmpeg writes a fragment of one sample before it knows how long that is: it tells that it lasts no time,
                // and when the next starts in place of when it does.
                let first = traf.truns.first().and_then(|run| run.sample_durations.first().copied());
                if first.or(duration) == Some(0) && lasted > 0 && told > at {
                    ends = Some(told);
                } else {
                    at = told;
                }
            }
            for run in &traf.truns {
                if let Some(offset) = run.data_offset {
                    from = base.saturating_add_signed(offset.into());
                }
                for i in 0..run.sample_count as usize {
                    let size = u64::from(run.sample_sizes.get(i).copied().or(size).unwrap_or(0));
                    if of_it {
                        let told = u64::from(run.sample_durations.get(i).copied().or(duration).unwrap_or(0));
                        let duration = ends.take().map_or(told, |end| end.abs_diff(at));
                        let first = run.first_sample_flags.filter(|_| i == 0);
                        let flags = run.sample_flags.get(i).copied().or(first).or(flags).unwrap_or(0);
                        // It may be shown before it is decoded.
                        let shown = run.sample_cts.get(i).map_or(0, |late| i64::from(late.cast_signed()));
                        samples.push(re_mp4::Sample {
                            id: way.map_or(0, |way| way.saturating_sub(1)),
                            is_sync: flags & (1 << 16) == 0,
                            size,
                            offset: from,
                            timescale: track.timescale,
                            decode_timestamp: at,
                            composition_timestamp: at.saturating_add(shown),
                            duration,
                        });
                        at = at.saturating_add_unsigned(duration);
                        lasted = duration;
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
    fn go_to(&mut self, track: usize, at: f64) -> Result<(), Reason> {
        // A file cut short tells of more than it has.
        let size = self.file.size();
        let there = |sample: &re_mp4::Sample| (sample.offset.checked_add(sample.size)).is_some_and(|end| end <= size);
        self.track = track;
        let listed = &mut self.tracks[track];
        listed.next = listed.last_until(at, |sample| sample.is_sync && there(sample));
        Ok(())
    }

    fn next(&mut self) -> Option<movie::Sample> {
        let listed = &mut self.tracks[self.track];
        let sample = listed.samples.get(listed.next)?;
        let next = movie::Sample {
            data: self.file.part(sample.offset, sample.size)?,
            at: seconds(sample.composition_timestamp, sample),
            settled: match listed.settled[listed.next] {
                i64::MAX => f64::INFINITY,
                ticks => seconds(ticks, sample),
            },
            key: sample.is_sync,
            way: listed.way(sample),
        };
        listed.next += 1;
        Some(next)
    }

    fn first(&mut self, way: usize) -> Option<movie::Sample> {
        let listed = &mut self.tracks[self.track];
        let first = listed.samples.iter().position(|sample| listed.way(sample) == way)?;
        let next = std::mem::replace(&mut listed.next, first);
        let first = movie::Samples::next(self);
        self.tracks[self.track].next = next;
        first
    }
}

impl Packets for Coded {
    fn go_to(&mut self, at: f64) {
        self.part = (self.parts.iter()).rposition(|part| part.start <= at).unwrap_or(0);
        let Part { late, track, .. } = self.parts[self.part];
        self.tracks[track].next = self.tracks[track].last_until(at - late, |_| true);
    }

    fn next(&mut self) -> Option<Packet> {
        loop {
            let Part {
                start,
                end,
                late,
                track,
            } = self.parts[self.part];
            let listed = &mut self.tracks[track];
            let next = listed.samples.get(listed.next);
            let next = next.map(|sample| (sample, seconds(sample.composition_timestamp, sample) + late));
            if let Some((sample, at)) = next.filter(|(_, at)| *at < end) {
                let packet = Packet {
                    data: self.file.part(sample.offset, sample.size)?,
                    at,
                    heard: start..end,
                    way: listed.way(sample),
                };
                listed.next += 1;
                return Some(packet);
            }
            let Part { start, late, track, .. } = *self.parts.get(self.part + 1)?;
            self.part += 1;
            self.tracks[track].next = self.tracks[track].last_until(start - LEAD - late, |_| true);
        }
    }
}

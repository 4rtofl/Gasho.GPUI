// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app's side of the process that reads a video (`serve.rs`): what it is asked for is waited for here, and the bytes
//! it asks for meanwhile are read for it (`source.rs`). It is ended as this is dropped.

use std::io::{BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use gpui::RenderImage;

use super::super::formats::Format;
use super::super::reader::{self, Failure, WITHIN};
use super::messages::{Answer, Ask, Facts, Reason, receive, send};
use super::picture::{bgra, times};
use super::source::Source;

/// How often it is looked at whether the Viewer was closed.
const LOOK: Duration = Duration::from_millis(50);

#[cfg(test)]
thread_local! {
    /// The videos of a test are read by a thread of its own, as a test is not the app, unless what
    /// [`reader::READER`] starts is to read them.
    pub(in super::super) static APART: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What is to read a video.
pub(super) enum By {
    Process(Box<Command>),
    /// With the size of the video.
    #[cfg(test)]
    Thread(u64),
}

impl By {
    /// What is to read a video of `size` bytes, by `format`.
    pub(super) fn of(format: &'static Format, size: u64) -> Self {
        #[cfg(test)]
        if !APART.get() {
            return By::Thread(size);
        }
        By::Process(Box::new(reader::command(format, size as usize)()))
    }
}

/// Why nothing, or nothing more, is read of a video.
#[derive(Debug)]
pub(super) enum Why {
    /// It is not played here.
    Refused(Reason),
    /// The bytes of its file did not come: they may the next time.
    Away(String),
    /// What reads it failed.
    Failed(Failure),
}

impl From<Failure> for Why {
    fn from(failure: Failure) -> Self {
        Why::Failed(failure)
    }
}

impl Why {
    /// As it is said while the video opens.
    pub(super) fn opening(self) -> String {
        match self {
            Why::Refused(why) => why.text(),
            Why::Away(why) => why,
            Why::Failed(failure) => failure.said().into(),
        }
    }

    /// As it is said once it did.
    pub(super) fn going_on(self) -> String {
        match self {
            Why::Failed(Failure::Crashed) => i18n::text("viewer-video-reader-stopped").into(),
            Why::Failed(Failure::TimedOut) => i18n::text("viewer-video-timed-out").into(),
            why => why.opening(),
        }
    }
}

/// A picture of a video, to be drawn.
#[derive(Clone)]
pub(super) struct Picture {
    /// When it is shown, in seconds.
    pub(super) at: f64,
    pub(super) image: Arc<RenderImage>,
    /// Its size were it not made smaller, and how many times it was.
    whole: (u32, u32),
    times: u32,
    /// The bytes it takes.
    pub(super) bytes: usize,
}

impl Picture {
    /// Whether it was made smaller than it would be for the box `within`.
    pub(super) fn is_coarse(&self, within: (u32, u32)) -> bool {
        times(self.whole, within) < self.times
    }
}

pub(super) struct Reading {
    input: Box<dyn Write + Send>,
    answers: Receiver<Option<(Answer, Vec<u8>)>>,
    process: Option<Child>,
    source: Source,
    stop: Arc<AtomicBool>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            // The window's thread may be the one that drops it.
            std::thread::spawn(move || process.wait());
        }
    }
}

impl Reading {
    /// Starts to read the video `source`, given up once `stop` is set: what it is told of, or why it is not played.
    pub(super) fn start(by: By, source: Source, stop: Arc<AtomicBool>) -> Result<(Self, Facts), Why> {
        let (input, output, process): (Box<dyn Write + Send>, Box<dyn Read + Send>, _) = match by {
            By::Process(mut command) => {
                let mut process = command
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|_| Failure::Crashed)?;
                let pipes = process.stdin.take().zip(process.stdout.take());
                let (input, output) = pipes.ok_or(Failure::Crashed)?;
                (Box::new(input), Box::new(output), Some(process))
            }
            #[cfg(test)]
            By::Thread(size) => {
                let (asks, input) = std::io::pipe().unwrap();
                let (output, answers) = std::io::pipe().unwrap();
                std::thread::spawn(move || super::serve::serve(size, asks, answers));
                (Box::new(input), Box::new(output), None)
            }
        };
        let (answered, answers) = mpsc::channel();
        std::thread::spawn(move || {
            let mut output = BufReader::new(output);
            loop {
                let answer = receive(&mut output).ok();
                let ended = answer.is_none();
                if answered.send(answer).is_err() || ended {
                    break;
                }
            }
        });
        let mut reading = Self {
            input,
            answers,
            process,
            source,
            stop,
        };
        match reading.answer()? {
            (Answer::Facts(facts), _) => Ok((reading, facts)),
            _ => Err(Failure::Crashed.into()),
        }
    }

    /// The picture shown at `go_to`, or the next one ([`Ask::Picture`]); none once they ended.
    pub(super) fn picture(
        &mut self,
        go_to: Option<f64>,
        late: f64,
        within: (u32, u32),
    ) -> Result<Option<Picture>, Why> {
        self.ask(&Ask::Picture { go_to, late, within })?;
        let (shown, planes) = match self.answer()? {
            (Answer::Picture(shown), planes) => (shown, planes),
            (Answer::Ended, _) => return Ok(None),
            _ => return Err(Failure::Crashed.into()),
        };
        let pixels = bgra(&shown, &planes)
            .and_then(|pixels| image::RgbaImage::from_raw(shown.width, shown.height, pixels))
            .ok_or(Failure::Crashed)?;
        Ok(Some(Picture {
            at: shown.at,
            whole: shown.whole,
            times: shown.times,
            bytes: pixels.len(),
            image: Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
        }))
    }

    /// The left and the right of each frame of the part `part` of the sound.
    pub(super) fn sound(&mut self, part: u64) -> Result<Vec<i16>, Why> {
        self.ask(&Ask::Sound(part))?;
        match self.answer()? {
            (Answer::Sound, bytes) => Ok((bytes.as_chunks::<2>().0.iter())
                .map(|&two| i16::from_le_bytes(two))
                .collect()),
            _ => Err(Failure::Crashed.into()),
        }
    }

    fn ask(&mut self, ask: &Ask) -> Result<(), Why> {
        send(&mut self.input, ask, &[]).map_err(|_| Failure::Crashed.into())
    }

    /// The next answer, once it has the bytes of the file it asks for on its way. The time those take is not its own.
    fn answer(&mut self) -> Result<(Answer, Vec<u8>), Why> {
        let mut deadline = Instant::now() + WITHIN;
        let failure = loop {
            if self.stop.load(Ordering::Relaxed) {
                break Failure::Stopped;
            }
            match self.answers.recv_timeout(LOOK) {
                Ok(Some((Answer::Read { from, length }, _))) => {
                    let bytes = self.source.read(from, length)?;
                    if send(&mut self.input, &Ask::Bytes, &bytes).is_err() {
                        break Failure::Crashed;
                    }
                    deadline = Instant::now() + WITHIN;
                }
                Ok(Some((Answer::Refused(why), _))) => return Err(Why::Refused(why)),
                Ok(Some(answer)) => return Ok(answer),
                Ok(None) | Err(RecvTimeoutError::Disconnected) => break Failure::Crashed,
                Err(RecvTimeoutError::Timeout) if Instant::now() >= deadline => break Failure::TimedOut,
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        Err(failure.into())
    }
}

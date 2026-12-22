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

use gpui::RenderImage;

use super::super::formats::Format;
use super::super::reader::{self, Failure, WITHIN};
use super::messages::{Answer, Ask, Facts, receive, send};
use super::picture::bgra;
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
    pub(super) fn of(format: &Format, size: u64) -> Self {
        #[cfg(test)]
        if !APART.get() {
            return By::Thread(size);
        }
        By::Process(Box::new(reader::command(format, size as usize)))
    }
}

/// A picture of a video, to be drawn.
#[derive(Clone)]
pub(super) struct Picture {
    /// When it is shown, in seconds.
    pub(super) at: f64,
    pub(super) image: Arc<RenderImage>,
    /// The bytes it takes.
    pub(super) bytes: usize,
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
        if let Some(process) = &mut self.process {
            let _ = process.kill();
            let _ = process.wait();
        }
    }
}

impl Reading {
    /// Starts to read the video `source`, given up once `stop` is set: what it is told of, or why it is not played.
    pub(super) fn start(by: By, source: Source, stop: Arc<AtomicBool>) -> Result<(Self, Facts), String> {
        let crashed = || Failure::Crashed.said().to_owned();
        let (input, output, process): (Box<dyn Write + Send>, Box<dyn Read + Send>, _) = match by {
            By::Process(mut command) => {
                let mut process = command
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|_| crashed())?;
                let pipes = process.stdin.take().zip(process.stdout.take());
                let (input, output) = pipes.ok_or_else(crashed)?;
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
            _ => Err(crashed()),
        }
    }

    /// The picture shown at `go_to`, or the next one ([`Ask::Picture`]); none once they ended.
    pub(super) fn picture(
        &mut self,
        go_to: Option<f64>,
        late: f64,
        within: (u32, u32),
    ) -> Result<Option<Picture>, String> {
        self.ask(&Ask::Picture { go_to, late, within })?;
        let (shown, planes) = match self.answer()? {
            (Answer::Picture(shown), planes) => (shown, planes),
            (Answer::Ended, _) => return Ok(None),
            _ => return Err(Failure::Crashed.said().into()),
        };
        let pixels = bgra(&shown, &planes)
            .and_then(|pixels| image::RgbaImage::from_raw(shown.width, shown.height, pixels))
            .ok_or_else(|| Failure::Crashed.said().to_owned())?;
        Ok(Some(Picture {
            at: shown.at,
            bytes: pixels.len(),
            image: Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
        }))
    }

    /// The left and the right of each frame of the part `part` of the sound.
    pub(super) fn sound(&mut self, part: u64) -> Result<Vec<i16>, String> {
        self.ask(&Ask::Sound(part))?;
        match self.answer()? {
            (Answer::Sound, bytes) => Ok((bytes.chunks_exact(2))
                .map(|two| i16::from_le_bytes([two[0], two[1]]))
                .collect()),
            _ => Err(Failure::Crashed.said().into()),
        }
    }

    fn ask(&mut self, ask: &Ask) -> Result<(), String> {
        send(&mut self.input, ask, &[]).map_err(|_| Failure::Crashed.said().into())
    }

    /// The next answer, once it has the bytes of the file it asks for on its way. The time those take is not its own.
    fn answer(&mut self) -> Result<(Answer, Vec<u8>), String> {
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
                Ok(Some((Answer::Refused(why), _))) => return Err(why),
                Ok(Some(answer)) => return Ok(answer),
                Ok(None) | Err(RecvTimeoutError::Disconnected) => break Failure::Crashed,
                Err(RecvTimeoutError::Timeout) if Instant::now() >= deadline => break Failure::TimedOut,
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        Err(failure.said().into())
    }
}

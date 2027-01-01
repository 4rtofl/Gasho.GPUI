// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of a file, drawn one part at a time by the process that reads it (`reader.rs`), which goes on for as long
//! as the file is open: a file of many pages is read once, and only what comes near the view of it is drawn. A part
//! that crashes the process, or holds it for too long, is given up alone: another process is started for the next.
//!
//! The process is given the file on its standard input, then a line for each part to draw ([`Part`]). It answers the
//! sizes of the pages or the id of why the file cannot be opened, as JSON ([`Opened`]), then the pixels of each part, on
//! its standard output. The PDF it makes of a file that is none comes between them, for the processes started after it.
//! The file and the answers each come after a line with how many bytes they are.

use std::fmt;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::str::{FromStr, SplitWhitespace};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use serde::{Deserialize, Serialize};

use super::pdf;
use super::reader::{Failure, LOOK, MAX_ANSWER};

/// The widest and highest part of a page drawn at once, in pixels: a larger page is drawn in more of them. It keeps an
/// answer under [`MAX_ANSWER`], and a picture within what every GPU takes.
pub(super) const MAX_SIDE: u32 = 3072;
const _: () = assert!(MAX_SIDE as u64 * MAX_SIDE as u64 * 4 <= MAX_ANSWER);

/// How long a part that went out of view goes on being drawn before it is given up for those in view: most are drawn
/// sooner than another process is started.
const UNWANTED_FOR: Duration = Duration::from_secs(1);

/// The stack of the thread that draws, which nested contents fill: as large on every OS.
pub(super) const STACK: usize = 16 * 1024 * 1024;

/// How wide and high a page is, in points (1/72 inch).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct PageSize {
    pub(super) width: f32,
    pub(super) height: f32,
}

/// The first answer of the process: the pages, by their size, or the id of why the file cannot be opened.
#[derive(Serialize, Deserialize)]
enum Opened {
    Ok(Vec<PageSize>),
    /// The same, and the next answer is what to give another process in place of the file: making a PDF of that again
    /// could take longer than a part is waited for. One larger than an answer can be is not given.
    Made(Vec<PageSize>),
    Err(String),
}

/// What is before a PDF made of a file, to tell it from a file.
const MADE: &[u8] = b"made\n";

/// A part of a page to draw, on one line for the process.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    /// From 0.
    pub(super) page: usize,
    /// How many pixels a point of the page takes.
    pub(super) scale: f32,
    /// Where it is on the page, and its size, in those pixels.
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

impl Part {
    /// How many bytes its pixels are.
    fn bytes(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Part {
            page,
            scale,
            x,
            y,
            width,
            height,
        } = self;
        write!(f, "{page} {scale} {x} {y} {width} {height}")
    }
}

impl FromStr for Part {
    type Err = ();

    fn from_str(line: &str) -> Result<Self, ()> {
        fn next<T: FromStr>(words: &mut SplitWhitespace) -> Result<T, ()> {
            words.next().and_then(|word| word.parse().ok()).ok_or(())
        }
        let words = &mut line.split_whitespace();
        Ok(Part {
            page: next(words)?,
            scale: next(words)?,
            x: next(words)?,
            y: next(words)?,
            width: next(words)?,
            height: next(words)?,
        })
    }
}

fn write_sized(output: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    writeln!(output, "{}", bytes.len())?;
    output.write_all(bytes)?;
    output.flush()
}

/// What [`write_sized`] wrote, of no more than `most` bytes.
fn read_sized(input: &mut impl BufRead, most: u64) -> io::Result<Vec<u8>> {
    let mut size = String::new();
    input.by_ref().take(20).read_line(&mut size)?;
    let size: u64 = size.trim_end().parse().map_err(io::Error::other)?;
    if size > most {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::with_capacity(size as usize);
    if input.take(size).read_to_end(&mut bytes)? as u64 != size {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(bytes)
}

/// The process that draws the pages of a file. Dropped, it is ended.
struct Drawer {
    /// Until it is ended.
    process: Option<Child>,
    parts: Sender<Part>,
    answers: Receiver<Vec<u8>>,
    /// Whether it drew a part.
    drew: bool,
}

impl Drop for Drawer {
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            // The OS takes a while to free all it kept, and what closes the file is the window's thread.
            std::thread::spawn(move || process.wait());
        }
    }
}

impl Drawer {
    fn start(mut command: Command, file: Arc<Vec<u8>>) -> Result<Self, Failure> {
        let mut process = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Failure::Crashed)?;
        let (parts, asked) = mpsc::channel::<Part>();
        let (answered, answers) = mpsc::channel();
        // Each on a thread of its own, as `reader::read`'s: both end as the process does.
        if let Some(mut input) = process.stdin.take() {
            std::thread::spawn(move || -> io::Result<()> {
                write_sized(&mut input, &file)?;
                drop(file);
                for part in asked {
                    writeln!(input, "{part}")?;
                }
                Ok(())
            });
        }
        if let Some(output) = process.stdout.take() {
            std::thread::spawn(move || {
                let mut output = BufReader::new(output);
                while let Ok(answer) = read_sized(&mut output, MAX_ANSWER) {
                    if answered.send(answer).is_err() {
                        break;
                    }
                }
            });
        }
        Ok(Self {
            process: Some(process),
            parts,
            answers,
            drew: false,
        })
    }

    /// The next answer, unless `deadline` passes or it is `given_up` first.
    fn answer(&self, deadline: Instant, given_up: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        loop {
            if given_up() {
                return Err(Failure::Stopped);
            }
            match self.answers.recv_timeout(LOOK) {
                Ok(answer) => return Ok(answer),
                Err(RecvTimeoutError::Disconnected) => return Err(Failure::Crashed),
                Err(RecvTimeoutError::Timeout) if Instant::now() >= deadline => return Err(Failure::TimedOut),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn draw(&mut self, part: &Part, deadline: Instant, given_up: &dyn Fn() -> bool) -> Result<Vec<u8>, Failure> {
        self.parts.send(*part).map_err(|_| Failure::Crashed)?;
        let pixels = self.answer(deadline, given_up)?;
        self.drew = pixels.len() == part.bytes();
        self.drew.then_some(pixels).ok_or(Failure::Crashed)
    }
}

/// A file open to have its pages drawn.
pub(super) struct Pages {
    /// What starts the process that draws them (`reader::command`).
    command: Box<dyn Fn() -> Command + Send>,
    /// What to give it: the file, or what was made of it ([`Opened::Made`]).
    file: Arc<Vec<u8>>,
    /// Until a part ends it.
    drawer: Option<Drawer>,
    /// Set as the Viewer closes.
    stop: Arc<AtomicBool>,
}

/// Opens `file` with the process `command` starts, given `within` to read it: its pages, by their size, or why it cannot
/// be opened.
pub(super) fn open(
    command: impl Fn() -> Command + Send + 'static,
    file: Vec<u8>,
    within: Duration,
    stop: Arc<AtomicBool>,
) -> Result<(Pages, Vec<PageSize>), String> {
    let mut pages = Pages {
        command: Box::new(command),
        file: Arc::new(file),
        drawer: None,
        stop: stop.clone(),
    };
    let (drawer, opened) = pages
        .start(Instant::now() + within, &|| stop.load(Ordering::Relaxed))
        .map_err(|failure| failure.said().into_owned())?;
    let sizes = opened.map_err(|why| i18n::text(&why).into_owned())?;
    pages.drawer = Some(drawer);
    Ok((pages, sizes))
}

impl Pages {
    /// Another process, and the pages it tells of.
    fn start(
        &mut self,
        deadline: Instant,
        given_up: &dyn Fn() -> bool,
    ) -> Result<(Drawer, Result<Vec<PageSize>, String>), Failure> {
        let drawer = Drawer::start((self.command)(), self.file.clone())?;
        let opened = serde_json::from_slice(&drawer.answer(deadline, given_up)?).map_err(|_| Failure::Crashed)?;
        let sizes = match opened {
            Opened::Ok(sizes) => Ok(sizes),
            Opened::Made(sizes) => {
                self.file = Arc::new(drawer.answer(deadline, given_up)?);
                Ok(sizes)
            }
            Opened::Err(why) => Err(why),
        };
        Ok((drawer, sizes))
    }

    /// The pixels of `part`, each blue, green, red and opaque, given `within` to be drawn. It is given up while
    /// `unwanted` is set, once it takes long.
    pub(super) fn draw(&mut self, part: &Part, within: Duration, unwanted: &AtomicBool) -> Result<Vec<u8>, Failure> {
        let (started, stop) = (Instant::now(), self.stop.clone());
        let deadline = started + within;
        let given_up =
            || stop.load(Ordering::Relaxed) || unwanted.load(Ordering::Relaxed) && started.elapsed() >= UNWANTED_FOR;
        // What the process keeps of the pages it drew can fill its memory: one that crashes having drawn others says
        // nothing of this one, which is given a process of its own.
        if let Some(mut drawer) = self.drawer.take() {
            let drew = drawer.drew;
            match drawer.draw(part, deadline, &given_up) {
                Err(Failure::Crashed) if drew => {}
                drawn => {
                    self.drawer = drawn.is_ok().then_some(drawer);
                    return drawn;
                }
            }
        }
        let (mut drawer, _) = self.start(deadline, &given_up)?;
        let drawn = drawer.draw(part, deadline, &given_up)?;
        self.drawer = Some(drawer);
        Ok(drawn)
    }
}

/// The process's side: makes a PDF of the file on the standard input (`to_pdf`), and draws the parts asked for until the
/// app closes the file.
pub(super) fn serve(to_pdf: fn(Vec<u8>) -> Result<Vec<u8>, String>) -> Option<()> {
    // Whichever thread it is on, what crashes one ends the process.
    std::panic::set_hook(Box::new(|_| std::process::exit(1)));
    let mut input = io::stdin().lock();
    let file = read_sized(&mut input, u64::MAX).ok()?;
    let (ask, asked) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || answer(file, to_pdf, asked, &mut io::stdout().lock()))
        .ok()?;
    // Read on while a page is drawn: the end of it, as the app closes the file or is gone, ends the process.
    for line in input.lines() {
        ask.send(line.ok()?.parse().ok()?).ok()?;
    }
    Some(())
}

fn answer(
    file: Vec<u8>,
    to_pdf: fn(Vec<u8>) -> Result<Vec<u8>, String>,
    asked: Receiver<Part>,
    output: &mut impl Write,
) -> io::Result<()> {
    let is_made = !file.starts_with(b"%PDF") && !file.starts_with(MADE);
    let bytes = if file.is_empty() {
        Err("viewer-empty".to_owned())
    } else if let Some(pdf) = file.strip_prefix(MADE) {
        Ok(pdf.to_vec())
    } else {
        to_pdf(file)
    };
    let opened = bytes
        .map(Arc::new)
        .and_then(|bytes| Ok((pdf::open(bytes.clone())?, bytes)));
    let (pdf, bytes) = match opened {
        Ok(opened) => opened,
        Err(why) => return write_sized(output, &serde_json::to_vec(&Opened::Err(why))?),
    };
    let sizes = pdf::sizes(&pdf);
    if is_made && (MADE.len() + bytes.len()) as u64 <= MAX_ANSWER {
        write_sized(output, &serde_json::to_vec(&Opened::Made(sizes))?)?;
        write_sized(output, &[MADE, &bytes[..]].concat())?;
    } else {
        write_sized(output, &serde_json::to_vec(&Opened::Ok(sizes))?)?;
    }
    let drawing = pdf::Drawing::new(&pdf);
    for part in asked {
        write_sized(output, &drawing.draw(&part))?;
    }
    Ok(())
}

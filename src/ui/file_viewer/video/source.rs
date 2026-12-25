// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a video's file, as the app reads them for the process that plays it: a block at a time from gasho-hub,
//! the next one while this one is used, where it goes on through the file; no more than is asked for, where it looks at a
//! little here and there; and what was read last kept.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use super::super::reader::Failure;

/// gasho-hub asks a working server for as much of a file at once.
pub(super) const BLOCK: u64 = 1024 * 1024;
/// How many bytes are kept: a video has its sound and its pictures side by side, and is gone back in.
const KEPT: usize = 32 * 1024 * 1024;
/// How far after the end of one of the last reads another may be and go on from it: a sound is in the file between the
/// pictures.
const AFTER: u64 = 128 * 1024;
/// How many of the last reads are gone on from.
const READS: usize = 8;
/// How often what is waited for is given up once the Viewer is closed.
const LOOK: Duration = Duration::from_millis(50);

/// Reads as many bytes of a file as are asked for, from a place in it on, until what is given last is set.
pub(in super::super) type Parts = Arc<dyn Fn(u64, usize, &AtomicBool) -> Result<Vec<u8>, String> + Send + Sync>;

type Part = Result<Arc<Vec<u8>>, String>;

pub(super) struct Source {
    parts: Parts,
    size: u64,
    stop: Arc<AtomicBool>,
    /// With where each starts, the one used last at the end.
    kept: VecDeque<(u64, Arc<Vec<u8>>)>,
    /// The block being read before it is asked for, by where it starts.
    next: Option<(u64, Receiver<Part>)>,
    /// Where the last reads ended.
    ends: VecDeque<u64>,
}

impl Source {
    /// The file of `size` bytes that `parts` reads, no further once `stop` is set.
    pub(super) fn new(parts: Parts, size: u64, stop: Arc<AtomicBool>) -> Self {
        Self {
            parts,
            size,
            stop,
            kept: VecDeque::new(),
            next: None,
            ends: VecDeque::new(),
        }
    }

    pub(super) fn read(&mut self, from: u64, length: u64) -> Result<Vec<u8>, String> {
        let end = (from.checked_add(length))
            .filter(|&end| end <= self.size && length <= BLOCK)
            .ok_or_else(|| Failure::Crashed.said().to_owned())?;
        let from_one = (self.ends.iter()).position(|&ended| (ended..=ended + AFTER).contains(&from));
        // Every file is read on from its start.
        let goes_on = from < BLOCK || from_one.is_some();
        if let Some(one) = from_one {
            self.ends.remove(one);
        } else if self.ends.len() == READS {
            self.ends.pop_front();
        }
        self.ends.push_back(end);
        let mut bytes = Vec::with_capacity(length as usize);
        while from + (bytes.len() as u64) < end {
            let at = from + bytes.len() as u64;
            let (start, part) = self.part(at, end, goes_on)?;
            let start = (at - start) as usize;
            let until = part.len().min(start + (end - at) as usize);
            bytes.extend_from_slice(&part[start..until]);
        }
        Ok(bytes)
    }

    /// What is kept or read of the file from `at` on, and a little before it, with where it starts: what is after it is
    /// read meanwhile when it `goes_on`, and nothing after `end` when it does not.
    fn part(&mut self, at: u64, end: u64, goes_on: bool) -> Result<(u64, Arc<Vec<u8>>), String> {
        let has = |start: u64, part: &[u8]| (start..start + part.len() as u64).contains(&at);
        let block = at / BLOCK * BLOCK;
        let kept = self.kept.iter().position(|(start, part)| has(*start, part));
        let (start, part) = if let Some(kept) = kept.and_then(|i| self.kept.remove(i)) {
            kept
        } else if let Some((_, reading)) = self.next.take_if(|(next, _)| *next == block) {
            (block, self.wait(&reading)?)
        } else if goes_on {
            (block, self.wait(&self.start(block, BLOCK))?)
        } else {
            (at, self.wait(&self.start(at, end - at))?)
        };
        if !has(start, &part) {
            return Err(Failure::Crashed.said().into());
        }
        self.kept.push_back((start, part.clone()));
        let mut bytes: usize = self.kept.iter().map(|(_, part)| part.len()).sum();
        while bytes > KEPT
            && let Some((_, part)) = self.kept.pop_front()
        {
            bytes -= part.len();
        }
        let after = block + BLOCK;
        if goes_on
            && after < self.size
            && !self.kept.iter().any(|(start, _)| *start == after)
            && self.next.as_ref().is_none_or(|(next, _)| *next != after)
        {
            self.next = Some((after, self.start(after, BLOCK)));
        }
        Ok((start, part))
    }

    /// Reads `length` bytes from `from` on, or as many as there are, on a thread of its own, which ends with it.
    fn start(&self, from: u64, length: u64) -> Receiver<Part> {
        let (read, reading) = mpsc::channel();
        let (parts, stop) = (self.parts.clone(), self.stop.clone());
        let length = length.min(self.size - from) as usize;
        std::thread::spawn(move || {
            let _ = read.send(parts(from, length, &stop).map(Arc::new));
        });
        reading
    }

    fn wait(&self, reading: &Receiver<Part>) -> Part {
        loop {
            if self.stop.load(Ordering::Relaxed) {
                return Err(Failure::Stopped.said().into());
            }
            match reading.recv_timeout(LOOK) {
                Ok(part) => return part,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Err(Failure::Crashed.said().into()),
            }
        }
    }
}

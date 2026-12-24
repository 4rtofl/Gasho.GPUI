// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a video's file, as the app reads them for the process that plays it: a block at a time from gasho-hub,
//! the next one while this one is used, and the last ones kept.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use super::super::reader::Failure;

/// gasho-hub asks a working server for as much of a file at once.
pub(super) const BLOCK: u64 = 1024 * 1024;
/// How many blocks are kept: a video has its sound and its pictures side by side, and is gone back in.
const KEPT: usize = 32;
/// How often what is waited for is given up once the Viewer is closed.
const LOOK: Duration = Duration::from_millis(50);

/// Reads as many bytes of a file as are asked for, from a place in it on, until what is given last is set.
pub(in super::super) type Parts = Arc<dyn Fn(u64, usize, &AtomicBool) -> Result<Vec<u8>, String> + Send + Sync>;

type Block = Result<Arc<Vec<u8>>, String>;

pub(super) struct Source {
    parts: Parts,
    size: u64,
    stop: Arc<AtomicBool>,
    /// By their numbers from 0, the one used last at the end.
    kept: VecDeque<(u64, Arc<Vec<u8>>)>,
    /// The block being read before it is asked for.
    next: Option<(u64, Receiver<Block>)>,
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
        }
    }

    pub(super) fn read(&mut self, from: u64, length: u64) -> Result<Vec<u8>, String> {
        let end = (from.checked_add(length))
            .filter(|&end| end <= self.size && length <= BLOCK)
            .ok_or_else(|| Failure::Crashed.said().to_owned())?;
        let mut bytes = Vec::with_capacity(length as usize);
        while from + (bytes.len() as u64) < end {
            let at = from + bytes.len() as u64;
            let block = self.block(at / BLOCK)?;
            let start = (at % BLOCK) as usize;
            let until = block.len().min(start + (end - at) as usize);
            bytes.extend_from_slice(&block[start..until]);
        }
        Ok(bytes)
    }

    fn block(&mut self, number: u64) -> Block {
        let kept = self.kept.iter().position(|(kept, _)| *kept == number);
        let block = match kept.and_then(|i| self.kept.remove(i)) {
            Some((_, block)) => block,
            None => {
                let reading = match self.next.take_if(|(next, _)| *next == number) {
                    Some((_, reading)) => reading,
                    None => self.start(number),
                };
                self.wait(&reading)?
            }
        };
        self.kept.push_back((number, block.clone()));
        if self.kept.len() > KEPT {
            self.kept.pop_front();
        }
        let after = number + 1;
        if after * BLOCK < self.size
            && !self.kept.iter().any(|(kept, _)| *kept == after)
            && self.next.as_ref().is_none_or(|(next, _)| *next != after)
        {
            self.next = Some((after, self.start(after)));
        }
        Ok(block)
    }

    /// Reads the block `number` on a thread of its own, which ends with it.
    fn start(&self, number: u64) -> Receiver<Block> {
        let (read, reading) = mpsc::channel();
        let (parts, stop) = (self.parts.clone(), self.stop.clone());
        let from = number * BLOCK;
        let length = BLOCK.min(self.size - from) as usize;
        std::thread::spawn(move || {
            let _ = read.send(parts(from, length, &stop).map(Arc::new));
        });
        reading
    }

    fn wait(&self, reading: &Receiver<Block>) -> Block {
        loop {
            if self.stop.load(Ordering::Relaxed) {
                return Err(Failure::Stopped.said().into());
            }
            match reading.recv_timeout(LOOK) {
                Ok(block) => return block,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Err(Failure::Crashed.said().into()),
            }
        }
    }
}

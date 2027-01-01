// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The video's file, in the process that reads it: its bytes are asked of the app a block at a time, as they are read
//! (`messages.rs`).

use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;
use symphonia::core::io::MediaSource;

use super::messages::{Answer, Ask, receive, send};

/// The bytes asked for at once.
const BLOCK: u64 = 64 * 1024;

/// What the process hears the app by, and what it answers by.
pub(super) struct Pipe {
    pub(super) input: Box<dyn Read + Send>,
    pub(super) output: Box<dyn Write + Send>,
}

impl Pipe {
    pub(super) fn send(&mut self, message: &impl Serialize, bytes: &[u8]) -> io::Result<()> {
        send(&mut self.output, message, bytes)
    }

    pub(super) fn receive<M: DeserializeOwned>(&mut self) -> io::Result<(M, Vec<u8>)> {
        receive(&mut self.input)
    }

    fn read(&mut self, from: u64, length: u64) -> io::Result<Vec<u8>> {
        self.send(&Answer::Read { from, length }, &[])?;
        match self.receive()? {
            (Ask::Bytes, bytes) if bytes.len() as u64 == length => Ok(bytes),
            _ => Err(io::Error::other("the bytes asked for are not those that came")),
        }
    }
}

/// The file, from a place of its own in it: a clone goes on by itself.
#[derive(Clone)]
pub(super) struct File {
    pipe: Arc<Mutex<Pipe>>,
    /// What it starts with instead of what the app's does, up to the byte `after` of that ([`File::after`]).
    head: Arc<[u8]>,
    after: u64,
    size: u64,
    at: u64,
    /// The block read last, and where it is.
    from: u64,
    block: Vec<u8>,
}

impl File {
    pub(super) fn new(pipe: Arc<Mutex<Pipe>>, size: u64) -> Self {
        Self {
            pipe,
            head: Arc::default(),
            after: 0,
            size,
            at: 0,
            from: 0,
            block: Vec::new(),
        }
    }

    /// The one that starts with `head`, and goes on as this does from its byte `after`.
    pub(super) fn after(&self, head: Arc<[u8]>, after: u64) -> Self {
        Self {
            size: head.len() as u64 + self.size.saturating_sub(after),
            head,
            after,
            ..Self::new(self.pipe.clone(), 0)
        }
    }

    pub(super) fn size(&self) -> u64 {
        self.size
    }

    /// The `length` bytes from `from` on; none past the end of a file cut short.
    pub(super) fn part(&mut self, from: u64, length: u64) -> Option<Vec<u8>> {
        // A broken table asks for more than there is, which is not to be made room for.
        from.checked_add(length).filter(|&end| end <= self.size)?;
        let mut part = vec![0; usize::try_from(length).ok()?];
        self.at = from;
        self.read_exact(&mut part).ok()?;
        Some(part)
    }
}

impl Read for File {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let left = self.size.saturating_sub(self.at);
        if left == 0 || into.is_empty() {
            return Ok(0);
        }
        let head = self.head.len() as u64;
        if self.at < head {
            let left = &self.head[self.at as usize..];
            let count = left.len().min(into.len());
            into[..count].copy_from_slice(&left[..count]);
            self.at += count as u64;
            return Ok(count);
        }
        let end = self.from + self.block.len() as u64;
        if !(self.from..end).contains(&self.at) {
            let mut pipe = self.pipe.lock().unwrap_or_else(PoisonError::into_inner);
            self.block = pipe.read(self.at - head + self.after, left.min(BLOCK))?;
            self.from = self.at;
        }
        let block = &self.block[(self.at - self.from) as usize..];
        let count = block.len().min(into.len());
        into[..count].copy_from_slice(&block[..count]);
        self.at += count as u64;
        Ok(count)
    }
}

impl Seek for File {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
            SeekFrom::End(by) => self.size.checked_add_signed(by),
        };
        self.at = to.ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.at)
    }
}

impl MediaSource for File {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.size)
    }
}

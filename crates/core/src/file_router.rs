// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whom gasho-hub's answers to `file.get` and `dir.get` are for (4rtofl/Gasho.Epic#1873). An answer names what was read
//! and not which request it is to, so each folder or file has one read on its way at a time, whose answer goes to all
//! who asked for it. gasho-daemon does each read and write in a task of its own, so a read on its way as the file is
//! saved may hold the text from before: its answer is let go, and only then is the file read again. So is one in another
//! encoding than was asked for since.
//!
//! gasho-hub answers each read once, by an error when the working server does not, for as long as the connection lasts:
//! no read is waited for forever, and nothing is timed here.

use std::collections::BTreeMap;

use crate::{
    file_text::parent_path,
    state::{ClientToHub, HubToClient},
};

/// Where a folder or a file is: in the folder of a session of a working server.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileKey {
    pub machine: String,
    pub session_id: String,
    /// From the session's folder; "" for that folder itself.
    pub path: String,
}

/// What is read: the listing of a folder, or a file. The same path may be asked for as either.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileSource {
    Folder(FileKey),
    File(FileKey),
}

impl FileSource {
    fn key(&self) -> &FileKey {
        match self {
            Self::Folder(key) | Self::File(key) => key,
        }
    }

    /// What to send to read it, a file in `encoding`.
    fn get(&self, encoding: Option<&str>) -> ClientToHub {
        let FileKey {
            machine,
            session_id,
            path,
        } = self.key().clone();
        match self {
            Self::Folder(_) => ClientToHub::DirGet {
                machine,
                session_id,
                path,
            },
            Self::File(_) => ClientToHub::FileGet {
                machine,
                session_id,
                path,
                encoding: encoding.map(str::to_owned),
            },
        }
    }

    /// What `message` is the answer for, when it is one.
    fn answered_by(message: &HubToClient) -> Option<Self> {
        let (source, machine, session_id, path): (fn(FileKey) -> Self, _, _, _) = match message {
            HubToClient::Dir {
                machine,
                session_id,
                path,
                ..
            } => (Self::Folder, machine, session_id, path),
            HubToClient::File {
                machine,
                session_id,
                path,
                ..
            } => (Self::File, machine, session_id, path),
            _ => return None,
        };
        Some(source(FileKey {
            machine: machine.clone(),
            session_id: session_id.clone(),
            path: path.clone(),
        }))
    }
}

/// What to do with an answer of gasho-hub's.
#[derive(Debug, PartialEq)]
#[must_use]
pub enum Answered<R> {
    /// To be shown wherever its folder or file is, and handed to these, who asked for it; none when they all left.
    Current(Vec<R>),
    /// To be let go: it may be from before a save, or in another encoding than is wanted. What to send for those still waiting, if any.
    Outdated(Option<Box<ClientToHub>>),
    /// Not to a read of this router's.
    Unasked,
}

/// A read on its way.
#[derive(Debug)]
struct Read<R> {
    readers: Vec<R>,
    /// The encoding asked for last, which the file is read again in; `None` when any will do.
    encoding: Option<String>,
    /// Whether its answer is let go, for the file to be read again.
    outdated: bool,
}

/// The reads on their way, each for the readers `R` who asked for it.
#[derive(Debug)]
pub struct FileResponseRouter<R> {
    reads: BTreeMap<FileSource, Read<R>>,
}

impl<R> Default for FileResponseRouter<R> {
    fn default() -> Self {
        Self { reads: BTreeMap::new() }
    }
}

impl<R: PartialEq> FileResponseRouter<R> {
    /// `reader` wants `source` read, a file in any encoding: what to send, unless it is being read already.
    #[must_use]
    pub fn ask(&mut self, source: FileSource, reader: R) -> Option<ClientToHub> {
        self.read(source, None, reader)
    }

    /// `reader` wants the file at `key` read in `encoding`, by its name or `auto`: what to send, unless it is being read
    /// already. All who wait for the file get it in the encoding asked for last. Only where
    /// [`crate::state::MachineInfo::can_read_file_encodings`].
    #[must_use]
    pub fn ask_in(&mut self, key: FileKey, encoding: &str, reader: R) -> Option<ClientToHub> {
        self.read(FileSource::File(key), Some(encoding), reader)
    }

    fn read(&mut self, source: FileSource, encoding: Option<&str>, reader: R) -> Option<ClientToHub> {
        if let Some(read) = self.reads.get_mut(&source) {
            if encoding.is_some() && read.encoding.as_deref() != encoding {
                read.encoding = encoding.map(str::to_owned);
                read.outdated = true;
            }
            if !read.readers.contains(&reader) {
                read.readers.push(reader);
            }
            return None;
        }
        let message = source.get(encoding);
        self.reads.insert(
            source,
            Read {
                readers: vec![reader],
                encoding: encoding.map(str::to_owned),
                outdated: false,
            },
        );
        Some(message)
    }

    /// `reader` no longer waits for anything. A read it asked for is still answered, and is kept until then.
    pub fn forget(&mut self, reader: &R) {
        for read in self.reads.values_mut() {
            read.readers.retain(|waiting| waiting != reader);
        }
    }
}

impl<R> FileResponseRouter<R> {
    /// The file at `key` was saved or made: what is being read of it, and of its folder's listing, may be from before.
    pub fn written(&mut self, key: &FileKey) {
        let folder = FileKey {
            path: parent_path(&key.path).to_owned(),
            ..key.clone()
        };
        for source in [FileSource::File(key.clone()), FileSource::Folder(folder)] {
            if let Some(read) = self.reads.get_mut(&source) {
                read.outdated = true;
            }
        }
    }

    /// Takes gasho-hub's `message`.
    pub fn receive(&mut self, message: &HubToClient) -> Answered<R> {
        let Some((source, mut read)) =
            FileSource::answered_by(message).and_then(|source| self.reads.remove_entry(&source))
        else {
            return Answered::Unasked;
        };
        if !read.outdated {
            return Answered::Current(read.readers);
        }
        if read.readers.is_empty() {
            return Answered::Outdated(None);
        }
        let again = Box::new(source.get(read.encoding.as_deref()));
        read.outdated = false;
        self.reads.insert(source, read);
        Answered::Outdated(Some(again))
    }

    /// What was to be sent for `source` could not be: who waited for it.
    pub fn unsent(&mut self, source: &FileSource) -> Vec<R> {
        self.reads.remove(source).map_or_else(Vec::new, |read| read.readers)
    }

    /// The working server `machine` went away: who waited for its files. gasho-hub still answers what it was asked, by
    /// an error, which is not to be taken for the answer to a read asked for once the working server is back.
    pub fn machine_lost(&mut self, machine: &str) -> Vec<R> {
        self.reads
            .iter_mut()
            .filter(|(source, _)| source.key().machine == machine)
            .flat_map(|(_, read)| {
                read.outdated = true;
                read.encoding = None;
                std::mem::take(&mut read.readers)
            })
            .collect()
    }

    /// The connection to gasho-hub went away, and the answers with it: who waited for them.
    pub fn connection_lost(&mut self) -> Vec<R> {
        std::mem::take(&mut self.reads)
            .into_values()
            .flat_map(|read| read.readers)
            .collect()
    }
}

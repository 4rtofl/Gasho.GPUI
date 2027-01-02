// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-daemon's direct way is on macOS and Linux: a Unix socket.

use std::io;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
pub(crate) use std::os::unix::net::UnixStream as Stream;
use std::path::Path;
use std::time::Instant;

use polling::{Event, Events, Poller};

use crate::ws::polled::{Polled, SOCKET, wait};

/// Names the person's home.
pub(crate) const HOME_VAR: &str = "HOME";

/// Whether a socket of this very user is at `path`: another's would be given what is written to the sessions.
pub(super) fn is_ours(path: &Path) -> bool {
    // SAFETY: geteuid only returns a number.
    let user = unsafe { libc::geteuid() };
    path.symlink_metadata()
        .is_ok_and(|file| file.file_type().is_socket() && file.uid() == user)
}

pub(crate) fn connect(socket: &Path) -> io::Result<Stream> {
    Stream::connect(socket)
}

impl Polled for Stream {
    unsafe fn add_to(&self, poller: &Poller) -> io::Result<()> {
        // SAFETY: it is deleted before it is closed, as the caller sees to.
        unsafe { poller.add(self, Event::none(SOCKET)) }
    }

    fn wait_in(
        &self,
        poller: &Poller,
        interest: Event,
        deadline: Option<Instant>,
        events: &mut Events,
    ) -> io::Result<()> {
        poller.modify(self, interest)?;
        wait(poller, deadline, events)
    }

    fn delete_from(&self, poller: &Poller) -> io::Result<()> {
        poller.delete(self)
    }
}

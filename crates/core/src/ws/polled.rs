// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How [`super::native`]'s thread waits on a connection in the poller, which is the connection's own: a socket is a source
//! of the poller's, and a named pipe of Windows is not.

use std::io;
use std::net::TcpStream;
use std::time::Instant;

use polling::{Event, Events, Poller};

/// The key of the connection in the poller, the only one in it.
pub(crate) const SOCKET: usize = 0;

/// What can be waited on, once it is non-blocking.
pub(crate) trait Polled {
    /// Registers it in `poller`.
    ///
    /// # Safety
    /// [`Self::delete_from`] is called before it is closed.
    unsafe fn add_to(&self, poller: &Poller) -> io::Result<()>;

    /// Waits until it is ready for `interest`, until `deadline`, or until [`Poller::notify`]. Interest is one-shot: it is
    /// set again before each wait.
    fn wait_in(
        &self,
        poller: &Poller,
        interest: Event,
        deadline: Option<Instant>,
        events: &mut Events,
    ) -> io::Result<()>;

    fn delete_from(&self, poller: &Poller) -> io::Result<()>;
}

/// Waits for what is registered in `poller`.
pub(crate) fn wait(poller: &Poller, deadline: Option<Instant>, events: &mut Events) -> io::Result<()> {
    events.clear();
    let timeout = deadline.map(|d| d.saturating_duration_since(Instant::now()));
    poller.wait(events, timeout).map(|_| ())
}

impl Polled for TcpStream {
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

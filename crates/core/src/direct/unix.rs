// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Unix socket in the poller: as a TCP socket is.

use std::io;
use std::time::Instant;

use polling::{Event, Events, Poller};

use crate::daemon_socket::Stream;
use crate::ws::polled::{Polled, SOCKET, wait};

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

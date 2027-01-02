// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A named pipe in the poller, which takes no pipe: the events it sets are waited for.

use std::io;
use std::time::Instant;

use polling::os::iocp::PollerIocpExt;
use polling::{Event, Events, PollMode, Poller};

use crate::daemon_socket::Stream;
use crate::ws::polled::{Polled, SOCKET, wait};

/// Both events stay registered: each wait that is taken out of the poller before its event is set leaves something behind.
impl Polled for Stream {
    unsafe fn add_to(&self, poller: &Poller) -> io::Result<()> {
        for event in self.events() {
            // SAFETY: it is removed before it is closed, as the caller sees to.
            unsafe { poller.add_waitable(event, Event::none(SOCKET), PollMode::Oneshot)? };
        }
        Ok(())
    }

    fn wait_in(
        &self,
        poller: &Poller,
        interest: Event,
        deadline: Option<Instant>,
        events: &mut Events,
    ) -> io::Result<()> {
        let [reads, writes] = self.events();
        let read = Event::new(interest.key, interest.readable, false);
        let write = Event::new(interest.key, false, interest.writable);
        poller.modify_waitable(reads, read, PollMode::Oneshot)?;
        poller.modify_waitable(writes, write, PollMode::Oneshot)?;
        wait(poller, deadline, events)
    }

    fn delete_from(&self, poller: &Poller) -> io::Result<()> {
        self.events()
            .into_iter()
            .try_for_each(|event| poller.remove_waitable(event))
    }
}

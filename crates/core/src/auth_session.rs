// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How long being signed in lasts, and whose an answer is that comes late (4rtofl/Gasho.Epic#1871). Pairing, or the
//! saved token being checked, begins an [`AuthenticatedSession`]; a logout, a 401 or a 4401, or pairing again ends it.
//! What was asked in one that ended may still be answered: [`accept`] drops it, so that nothing of one sign-in is shown
//! in the next. Not a session of an agent, which gasho-hub lists; nor a connection of `/ws/client`, of which many may
//! follow each other in one sign-in.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::session::Connected;

/// Which [`AuthenticatedSession`] something is of. No two of a run of the app have the same, even of the same device at
/// the same server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionGen(u64);

impl SessionGen {
    fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// `answer`, to what was asked in this generation: a refusal as well, as a 401 ends only the session it is of.
    pub fn stamp<T>(self, answer: T) -> Stamped<T> {
        Stamped {
            generation: self,
            answer,
        }
    }
}

/// An answer that [`accept`] alone hands out, once it has seen that the session it was asked in lasts.
#[derive(Debug)]
#[must_use = "the answer is read with `accept`"]
pub struct Stamped<T> {
    generation: SessionGen,
    answer: T,
}

/// This device signed in at a gasho-hub, from when its token was known to be good. Whoever keeps it ends it by dropping
/// it, and with it what belongs to it.
// Not Clone: a copy kept elsewhere would go on taking answers after the session ended.
pub struct AuthenticatedSession {
    generation: SessionGen,
    connected: Connected,
}

impl AuthenticatedSession {
    /// Begins a session, of a generation of its own, with what [`crate::session`]'s `connect`, `reconnect` or `pair`
    /// answered.
    pub fn new(connected: Connected) -> Self {
        Self {
            generation: SessionGen::next(),
            connected,
        }
    }

    /// To keep with what is asked now, and [`SessionGen::stamp`] its answer.
    pub fn generation(&self) -> SessionGen {
        self.generation
    }

    pub fn connected(&self) -> &Connected {
        &self.connected
    }
}

/// Without the token.
impl fmt::Debug for AuthenticatedSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthenticatedSession")
            .field("generation", &self.generation)
            .field("server", &self.connected.server)
            .finish_non_exhaustive()
    }
}

/// The answer, if it was asked in `now`, the session signed in as it comes; none when no one is signed in.
#[must_use]
pub fn accept<T>(now: Option<&AuthenticatedSession>, stamped: Stamped<T>) -> Option<T> {
    now.is_some_and(|now| now.generation == stamped.generation)
        .then_some(stamped.answer)
}

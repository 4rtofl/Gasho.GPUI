// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the app is with its gasho-hub, from the check of the saved registration as it starts to the logout
//! ([`ConnectionController`]), and where that gasho-hub is ([`HubEndpointProvider`]).
//!
//! What was asked may be answered once the app has gone on: the URL was changed, registering was chosen instead, or the
//! device signed out. Each thing to do has an [`Attempt`] that comes back with its answer, and an answer to one that is
//! over is dropped.
//!
//! The controller sends nothing and keeps no time: it gives the [`Step`] to do, and the caller does it. Connecting
//! `/ws/client` again after a cut stays [`crate::ws::Client`]'s.

use std::future::Future;
use std::mem;
use std::path::Path;
use std::time::Duration;

use crate::auth_session::AuthenticatedSession;
use crate::direct;
use crate::hub::{Agent, Error};
use crate::session::{self, Connected};
use crate::{runlog, ws};

/// How long the Gasho server is left alone between two tries (gasho-web's `retryLater(start, 5000)`).
pub const RETRY_EVERY: Duration = Duration::from_secs(5);

/// Where a gasho-hub is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HubEndpoint {
    /// At the URL kept with the registration.
    Saved,
    /// At this base URL, which is kept in place of the saved one once the gasho-hub there knows the registration.
    Url(String),
}

/// Tells where the gasho-hub to connect to is. It is asked anew at each [`check`], so that one that starts a gasho-hub
/// on this machine can wait for it, and name another port after each start.
///
/// It names a gasho-hub, never a gasho-daemon: the device's token is sent there.
pub trait HubEndpointProvider {
    /// # Errors
    ///
    /// Why there is no gasho-hub to connect to now: it is asked again after [`RETRY_EVERY`].
    fn endpoint(&self) -> impl Future<Output = Result<HubEndpoint, Error>> + Send;
}

/// An endpoint known beforehand: the saved one, or one a person wrote.
impl HubEndpointProvider for HubEndpoint {
    async fn endpoint(&self) -> Result<HubEndpoint, Error> {
        Ok(self.clone())
    }
}

/// Checks the saved registration with the gasho-hub `provider` tells of, for [`Step::Check`]. `Ok(None)` when the device
/// has not registered, unless gasho-daemon's direct way is open to it ([`direct`]). Why it fails is in the run log, once
/// while it is tried again, as why a connection is gone is.
///
/// # Errors
///
/// Those of [`HubEndpointProvider::endpoint`], [`session::connect`] and [`session::reconnect`].
pub async fn check(
    agent: &Agent,
    path: &Path,
    provider: &impl HubEndpointProvider,
) -> Result<Option<Connected>, Error> {
    let (agent, notes) = agent.noted();
    let answer = check_by(&agent, path, provider).await;
    if answer.is_err() {
        runlog::lost(&format!("not opened: {}", notes.why()));
    }
    answer
}

async fn check_by(agent: &Agent, path: &Path, provider: &impl HubEndpointProvider) -> Result<Option<Connected>, Error> {
    match provider.endpoint().await? {
        HubEndpoint::Saved => match session::connect(agent, path).await? {
            None => direct::unregistered(agent, path).await,
            connected => Ok(connected),
        },
        HubEndpoint::Url(url) => session::reconnect(agent, path, &url).await,
    }
}

/// One thing the controller had done, which its answer comes back with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attempt(u64);

/// What to do next. One that is not over as another is given may be left to end or dropped: its answer is not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "the connection goes no further until the step is done"]
pub enum Step {
    /// Call [`check`] with [`ConnectionController::provider`], for [`ConnectionController::checked`].
    Check(Attempt),
    /// Wait [`RETRY_EVERY`], for [`ConnectionController::waited`].
    Wait(Attempt),
    /// Call [`direct::pair`], for [`ConnectionController::registered`].
    Register(Attempt),
    /// Start a [`ws::Client`] for [`ConnectionController::connected`], for [`ConnectionController::event`]; or
    /// [`ConnectionController::not_opened`].
    Open(Attempt),
    /// Call [`ws::Client::check`].
    Probe,
    /// End the [`ws::Client`] and wait for it, and only then call [`session::logout`], for
    /// [`ConnectionController::signed_out`]: else gasho-hub could take the logout first and cut the connection with 4401.
    SignOut(Attempt),
}

/// How a server that did not answer is tried again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retry {
    Waiting,
    Trying,
}

/// How `/ws/client` is, while signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Connecting,
    Online,
    Reconnecting,
}

/// Where the app is with its gasho-hub.
#[derive(Debug)]
pub enum Phase {
    /// The device is to register: because of `why`, or as it never has or has logged out.
    SignedOut {
        why: Option<Error>,
    },
    Registering,
    /// The saved registration is being checked, as the app starts or a person asked for it.
    Checking,
    /// The registration could not be checked, because of `why`. It is tried again by itself until something else is
    /// asked for.
    Retrying {
        why: Error,
        retry: Retry,
    },
    /// gasho-hub knows the device, which stays signed in however `link` goes.
    Connected {
        session: AuthenticatedSession,
        link: Link,
    },
    /// Still signed in, should the logout fail.
    SigningOut {
        session: AuthenticatedSession,
    },
}

/// The one connection of the app to a gasho-hub, and the sign-in it is of.
pub struct ConnectionController<P> {
    provider: P,
    phase: Phase,
    /// The attempt whose answer is waited for: the others are over.
    attempt: Attempt,
}

impl<P: HubEndpointProvider> ConnectionController<P> {
    /// Begins as the app starts, with the check of the saved registration.
    pub fn start(provider: P) -> (Self, Step) {
        let attempt = Attempt(0);
        let controller = Self {
            provider,
            phase: Phase::Checking,
            attempt,
        };
        (controller, Step::Check(attempt))
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn provider(&self) -> &P {
        &self.provider
    }

    /// The sign-in that lasts, for [`crate::auth_session::accept`]. It is the same one however often `/ws/client` is
    /// opened again, and after a logout that failed.
    pub fn session(&self) -> Option<&AuthenticatedSession> {
        match &self.phase {
            Phase::Connected { session, .. } | Phase::SigningOut { session } => Some(session),
            _ => None,
        }
    }

    /// Who is signed in, and where.
    pub fn connected(&self) -> Option<&Connected> {
        self.session().map(AuthenticatedSession::connected)
    }

    /// What [`check`] answered.
    #[must_use = "the connection goes no further until the step is done"]
    pub fn checked(&mut self, attempt: Attempt, answer: Result<Option<Connected>, Error>) -> Option<Step> {
        let checking = matches!(
            self.phase,
            Phase::Checking
                | Phase::Retrying {
                    retry: Retry::Trying,
                    ..
                }
        );
        if attempt != self.attempt || !checking {
            return None;
        }
        match answer {
            Ok(Some(connected)) => Some(self.open(AuthenticatedSession::new(connected))),
            Ok(None) => {
                self.end_sign_in(None);
                None
            }
            Err(Error::Unauthorized) => {
                self.end_sign_in(Some(Error::Unauthorized));
                None
            }
            Err(why) => Some(self.wait(why)),
        }
    }

    /// The wait is over.
    #[must_use = "the connection goes no further until the step is done"]
    pub fn waited(&mut self, attempt: Attempt) -> Option<Step> {
        (attempt == self.attempt).then(|| self.try_now()).flatten()
    }

    /// In place of [`Self::waited`] or [`Self::checked`], while a person writes another URL: the server is not tried, or
    /// what came of it would take the URL being written away. It is waited for again.
    #[must_use = "the connection goes no further until the step is done"]
    pub fn put_off(&mut self, attempt: Attempt) -> Option<Step> {
        let Phase::Retrying { retry, .. } = &mut self.phase else {
            return None;
        };
        if attempt != self.attempt {
            return None;
        }
        *retry = Retry::Waiting;
        Some(Step::Wait(self.next()))
    }

    /// A person asks to connect to the gasho-hub of `provider`, while the one before is [`Phase::Retrying`].
    #[must_use = "the connection goes no further until the step is done"]
    pub fn retry(&mut self, provider: P) -> Option<Step> {
        if !matches!(self.phase, Phase::Retrying { .. }) {
            return None;
        }
        self.provider = provider;
        self.phase = Phase::Checking;
        Some(Step::Check(self.next()))
    }

    /// A person chooses to register in place of [`Phase::Retrying`]. The registration kept stays, until another takes
    /// its place.
    pub fn back_to_register(&mut self) {
        if matches!(self.phase, Phase::Retrying { .. }) {
            self.end_sign_in(None);
        }
    }

    #[must_use = "the connection goes no further until the step is done"]
    pub fn register(&mut self) -> Option<Step> {
        if !matches!(self.phase, Phase::SignedOut { .. }) {
            return None;
        }
        self.phase = Phase::Registering;
        Some(Step::Register(self.next()))
    }

    /// What [`direct::pair`] answered.
    #[must_use = "the connection goes no further until the step is done"]
    pub fn registered(&mut self, attempt: Attempt, answer: Result<Connected, Error>) -> Option<Step> {
        if attempt != self.attempt || !matches!(self.phase, Phase::Registering) {
            return None;
        }
        match answer {
            Ok(connected) => Some(self.open(AuthenticatedSession::new(connected))),
            Err(why) => {
                self.end_sign_in(Some(why));
                None
            }
        }
    }

    /// The [`ws::Client`] could not be started, and none runs.
    pub fn not_opened(&mut self, attempt: Attempt) {
        if let Phase::Connected { link, .. } = &mut self.phase
            && attempt == self.attempt
        {
            *link = Link::Reconnecting;
        }
    }

    /// Takes `event` of the [`ws::Client`] started for `attempt`, and hands it back for the screen to take, unless that
    /// connection is over. After [`ws::Event::Unauthorized`] the device is signed out.
    #[must_use = "an event not handed back is not to be shown"]
    pub fn event(&mut self, attempt: Attempt, event: ws::Event) -> Option<ws::Event> {
        let Phase::Connected { link, .. } = &mut self.phase else {
            return None;
        };
        if attempt != self.attempt {
            return None;
        }
        match event {
            ws::Event::Connecting => *link = Link::Connecting,
            ws::Event::Connected => *link = Link::Online,
            ws::Event::Reconnecting { .. } => *link = Link::Reconnecting,
            ws::Event::Unauthorized => self.end_sign_in(Some(Error::Unauthorized)),
            ws::Event::Message(_) | ws::Event::Unreadable(_) | ws::Event::Protocol(_) => {}
        }
        Some(event)
    }

    /// The window is come back to, perhaps after a sleep or on another network: a wait ends at once, and a connection
    /// that looks open is asked whether it is (gasho-web's `retryNow`).
    #[must_use = "the connection goes no further until the step is done"]
    pub fn wake(&mut self) -> Option<Step> {
        match self.phase {
            Phase::Connected { .. } => Some(Step::Probe),
            _ => self.try_now(),
        }
    }

    #[must_use = "the connection goes no further until the step is done"]
    pub fn sign_out(&mut self) -> Option<Step> {
        match mem::replace(&mut self.phase, Phase::SignedOut { why: None }) {
            Phase::Connected { session, .. } => {
                self.phase = Phase::SigningOut { session };
                Some(Step::SignOut(self.next()))
            }
            other => {
                self.phase = other;
                None
            }
        }
    }

    /// What [`session::logout`] answered: where it failed, the device is still signed in, and connects again.
    #[must_use = "the connection goes no further until the step is done"]
    pub fn signed_out(&mut self, attempt: Attempt, answer: &Result<(), Error>) -> Option<Step> {
        if attempt != self.attempt {
            return None;
        }
        match mem::replace(&mut self.phase, Phase::SignedOut { why: None }) {
            Phase::SigningOut { session } if answer.is_err() => Some(self.open(session)),
            Phase::SigningOut { .. } => {
                self.end_sign_in(None);
                None
            }
            other => {
                self.phase = other;
                None
            }
        }
    }

    /// Begins another attempt, and so ends the one before.
    fn next(&mut self) -> Attempt {
        self.attempt.0 += 1;
        self.attempt
    }

    fn open(&mut self, session: AuthenticatedSession) -> Step {
        self.phase = Phase::Connected {
            session,
            link: Link::Connecting,
        };
        Step::Open(self.next())
    }

    fn wait(&mut self, why: Error) -> Step {
        self.phase = Phase::Retrying {
            why,
            retry: Retry::Waiting,
        };
        Step::Wait(self.next())
    }

    /// Tries the server at once, where it is waited for.
    fn try_now(&mut self) -> Option<Step> {
        let Phase::Retrying {
            retry: retry @ Retry::Waiting,
            ..
        } = &mut self.phase
        else {
            return None;
        };
        *retry = Retry::Trying;
        Some(Step::Check(self.next()))
    }

    /// Nothing is left to do until the device registers.
    fn end_sign_in(&mut self, why: Option<Error>) {
        self.next();
        self.phase = Phase::SignedOut { why };
    }
}

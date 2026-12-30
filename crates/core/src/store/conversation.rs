// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversation open on the screen: the pages of it asked for, one at a time, and what comes of them. How the screen
//! scrolls to what came is its own.

use super::{Next, Reducer};
use crate::state::{ClientToHub, HubToClient, Transcript, result_lost};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The last entries, with the turns of the whole conversation.
    Latest,
    /// Those before the entries shown.
    Older,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Reading {
    #[default]
    Idle,
    /// Asked for, and not answered yet.
    Waiting(Page),
    /// Not asked again on its own. The entries shown stay.
    Failed { page: Page, error: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conversation {
    transcript: Transcript,
    reading: Reading,
}

#[allow(clippy::large_enum_variant, reason = "moved once, as ws::Event is")]
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// Asks for at most `limit` entries, unless a page is awaited already or there are none before those shown.
    Read {
        page: Page,
        limit: u64,
    },
    /// The page just asked for could not be.
    NotSent {
        error: String,
    },
    /// No answer comes any more to what was asked for.
    ConnectionLost,
    Message(HubToClient),
}

#[allow(clippy::large_enum_variant, reason = "moved once, as ws::Event is")]
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Answered with [`Input::NotSent`] where it cannot be sent.
    Send(ClientToHub),
    /// Of another domain, or of another conversation, whole: to be handed to the one it is for.
    PassOn(HubToClient),
    /// The person gave a new instruction: what it may use that was added since, as the skills, is to be read again.
    TurnBegan,
}

impl Conversation {
    /// `transcript`, a new one or one kept since it was last shown, with no page asked for.
    pub fn new(transcript: Transcript) -> Self {
        Self {
            transcript,
            reading: Reading::Idle,
        }
    }

    pub fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    pub fn into_transcript(self) -> Transcript {
        self.transcript
    }

    pub fn reading(&self) -> &Reading {
        &self.reading
    }

    fn ask(&mut self, page: Page, limit: u64) -> Option<ClientToHub> {
        if matches!(self.reading, Reading::Waiting(_)) {
            return None;
        }
        let transcript = &self.transcript;
        let before = match page {
            Page::Latest => None,
            Page::Older if transcript.loaded && transcript.start > 0 => Some(transcript.start),
            Page::Older => return None,
        };
        self.reading = Reading::Waiting(page);
        Some(ClientToHub::TranscriptGet {
            machine: transcript.machine.clone(),
            session_id: transcript.session_id.clone(),
            before,
            limit,
            turns: page == Page::Latest,
        })
    }

    /// Ends the wait for a page that was sent for. `None` when none was awaited.
    fn answered(&mut self) -> Option<Page> {
        let Reading::Waiting(page) = self.reading else {
            return None;
        };
        self.reading = Reading::Idle;
        self.transcript.asked_turns |= page == Page::Latest;
        Some(page)
    }

    fn take(&mut self, message: HubToClient) -> Option<Effect> {
        match message {
            HubToClient::TranscriptPage {
                machine,
                session_id,
                entries,
                start,
                total,
                error,
                turns,
            } if self.transcript.is_for(&machine, &session_id) => {
                // One not awaited was asked for before the conversation was opened again: another follows it.
                let page = self.answered()?;
                let older = page == Page::Older;
                self.transcript
                    .apply_page(&machine, &session_id, entries, start, total, error.as_deref(), older);
                match error {
                    Some(error) => self.reading = Reading::Failed { page, error },
                    None if turns.is_some() => self.transcript.turns = turns,
                    None => {}
                }
                None
            }
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            } if self.transcript.is_for(&machine, &session_id) => {
                self.transcript.apply_append(&machine, &session_id, entries);
                None
            }
            HubToClient::TranscriptTurn {
                machine,
                session_id,
                turn,
            } if self.transcript.is_for(&machine, &session_id) => {
                let count = |transcript: &Transcript| transcript.turns.as_ref().map_or(0, Vec::len);
                let before = count(&self.transcript);
                self.transcript.apply_turn(&machine, &session_id, turn);
                (count(&self.transcript) > before).then_some(Effect::TurnBegan)
            }
            other => Some(Effect::PassOn(other)),
        }
    }
}

impl Reducer for Conversation {
    type Input = Input;
    type Effect = Effect;

    fn reduce(mut self, input: Input) -> Next<Self, Effect> {
        let effect = match input {
            Input::Read { page, limit } => self.ask(page, limit).map(Effect::Send),
            Input::NotSent { error } => {
                if let Reading::Waiting(page) = self.reading {
                    self.reading = Reading::Failed { page, error };
                }
                None
            }
            Input::ConnectionLost => {
                // The latest page is asked for again as the connection comes back; the older ones are not.
                if self.answered() == Some(Page::Older) {
                    self.reading = Reading::Failed {
                        page: Page::Older,
                        error: result_lost().into(),
                    };
                }
                None
            }
            Input::Message(message) => self.take(message),
        };
        Next::new(self, effect.into_iter().collect())
    }
}

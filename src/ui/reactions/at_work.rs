// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversations of the sessions the posts of a Reaction's conversation are at work in (gasho-web's `RunWorking`,
//! 4rtofl/Gasho.Epic#1134): read apart from the conversation open, from their latest page with their turns and then on
//! before it as far as their latest turn began (`turnEntries`, `loadTranscript(…, from)`), and gone on with as gasho-hub
//! appends to them. Their posts show what they do now with them, as the latest page of a session does.

use std::collections::HashMap;

use gasho_gpui::state::{ClientToHub, HubToClient, Transcript};

use super::super::PAGE;

/// A post's session at its work: its conversation as read, and the page asked for that has not come yet.
struct Kept {
    transcript: Transcript,
    asked: Option<Asked>,
}

/// Which page of a post's session was asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// The latest, with the turns.
    Latest,
    /// The entries before those read, to where its latest turn began.
    Older,
}

/// The sessions the posts shown are at work in, by their working server and id.
#[derive(Default)]
pub(in crate::ui) struct AtWork {
    kept: HashMap<(String, String), Kept>,
}

impl AtWork {
    /// Keeps the sessions `at_work` only, and asks for what is to be read of them: the latest page of one not read yet,
    /// and the entries before it of one whose latest turn began before that page.
    pub(in crate::ui) fn keep(&mut self, at_work: &[(String, String)]) -> Vec<ClientToHub> {
        self.kept.retain(|key, _| at_work.contains(key));
        let mut asks = Vec::new();
        for (machine, session_id) in at_work {
            let kept = (self.kept.entry((machine.clone(), session_id.clone()))).or_insert_with(|| Kept {
                transcript: Transcript::new(machine, session_id),
                asked: None,
            });
            if kept.asked.is_some() || kept.transcript.error.is_some() {
                continue;
            }
            let transcript = &kept.transcript;
            let (asked, before, limit) = if !transcript.loaded {
                (Asked::Latest, None, PAGE)
            } else {
                // Where its latest turn began, when it is before the entries read.
                match (transcript.turns.as_ref()).and_then(|turns| turns.last()) {
                    Some(turn) if turn.index < transcript.start => {
                        (Asked::Older, Some(transcript.start), transcript.start - turn.index)
                    }
                    _ => continue,
                }
            };
            kept.asked = Some(asked);
            asks.push(ClientToHub::TranscriptGet {
                machine: machine.clone(),
                session_id: session_id.clone(),
                before,
                limit,
                turns: asked == Asked::Latest,
            });
        }
        asks
    }

    /// A new connection: they are read again, as what was added meanwhile was not sent.
    pub(in crate::ui) fn forget(&mut self) {
        self.kept.clear();
    }

    /// Whether `message` is a page, a turn or entries of one of them.
    pub(in crate::ui) fn takes(&self, message: &HubToClient) -> bool {
        of_session(message)
            .is_some_and(|(machine, session_id)| (self.kept.keys()).any(|(m, s)| m == machine && s == session_id))
    }

    /// Takes a page, a turn or entries of one of them: whether that changed what it shows. What is of none of them
    /// changes nothing.
    pub(in crate::ui) fn take(&mut self, message: HubToClient) -> bool {
        let Some(key) = of_session(&message).map(|(machine, session_id)| (machine.to_owned(), session_id.to_owned()))
        else {
            return false;
        };
        let Some(kept) = self.kept.get_mut(&key) else {
            return false;
        };
        let (machine, session_id) = key;
        let transcript = &mut kept.transcript;
        match message {
            HubToClient::TranscriptPage {
                entries,
                start,
                total,
                error,
                turns,
                ..
            } => {
                // Asked for before it was kept again: the page asked for since comes after it.
                let Some(asked) = kept.asked.take() else {
                    return false;
                };
                let older = asked == Asked::Older;
                transcript.apply_page(&machine, &session_id, entries, start, total, error.as_deref(), older);
                if asked == Asked::Latest && error.is_none() && turns.is_some() {
                    transcript.turns = turns;
                }
                true
            }
            HubToClient::TranscriptTurn { turn, .. } => transcript.apply_turn(&machine, &session_id, turn),
            HubToClient::TranscriptAppend { entries, .. } => transcript.apply_append(&machine, &session_id, entries),
            _ => false,
        }
    }

    /// The conversation of the session `session_id`, as read.
    pub(in crate::ui) fn transcript(&self, machine: &str, session_id: &str) -> Option<&Transcript> {
        (self.kept.get(&(machine.to_owned(), session_id.to_owned()))).map(|kept| &kept.transcript)
    }
}

/// The session a page, a turn or entries are of: its working server and id.
fn of_session(message: &HubToClient) -> Option<(&str, &str)> {
    match message {
        HubToClient::TranscriptPage {
            machine, session_id, ..
        }
        | HubToClient::TranscriptTurn {
            machine, session_id, ..
        }
        | HubToClient::TranscriptAppend {
            machine, session_id, ..
        } => Some((machine, session_id)),
        _ => None,
    }
}

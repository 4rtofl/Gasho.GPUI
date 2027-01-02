// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whether to trust the folder of a subtask (4rtofl/Gasho.Epic#2185): the cards of an orchestrator's session, by what
//! it asks and how the answers given here go. gasho-daemon takes a request off the session's list as soon as it takes
//! the answer, and tells how it went once the subtask has started, or could not.

pub use gasho_gpui_protocol::orchestration::trust::*;

use crate::i18n;
use crate::state::{CommandResult, SessionInfo};

/// The answers given on this screen, whichever session is open.
// Those taken are kept until the app ends: they are as many as the buttons pressed.
#[derive(Debug, Default)]
pub struct Answers(Vec<Answer>);

#[derive(Debug)]
struct Answer {
    machine: String,
    session_id: String,
    asked: TrustRequest,
    trust: bool,
    step: Step,
}

#[derive(Debug)]
enum Step {
    Sending { request_id: String },
    Taken,
    Failed(String),
}

/// How the card of a request is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State<'a> {
    /// It waits for the person. `changed`: they trusted the folder, and were not taken at their word, as Claude Code
    /// points out something else by now.
    Asking { changed: bool },
    /// The answer is on its way, or the subtask is being started.
    Sending { trust: bool },
    /// Why the answer was not taken: it can be given again.
    Failed(&'a str),
}

/// An answer that came back, and what there is to say of it: why it failed, or what was not as asked.
#[derive(Debug)]
pub struct Told {
    pub asked: TrustRequest,
    pub says: Option<String>,
}

/// `later` is `first` asked again: the same subtask, with other warnings.
fn asked_again(first: &TrustRequest, later: &TrustRequest) -> bool {
    first.id != later.id
        && (&first.name, &first.folder, first.at) == (&later.name, &later.folder, later.at)
        && first.warnings != later.warnings
}

impl Answers {
    /// The cards of `session` of `machine`, the oldest request first. A folder trusted here keeps its card until its
    /// subtask has started, though it is asked no more.
    pub fn cards<'a>(&'a self, machine: &str, session: &'a SessionInfo) -> Vec<(&'a TrustRequest, State<'a>)> {
        let listed = &session.trust_requests;
        let starting = self.0.iter().filter_map(|answer| {
            let goes_on = matches!(answer.step, Step::Sending { .. })
                && (answer.machine.as_str(), &answer.session_id) == (machine, &session.session_id)
                && !(listed.iter()).any(|asked| asked.id == answer.asked.id || asked_again(&answer.asked, asked));
            goes_on.then_some((&answer.asked, State::Sending { trust: answer.trust }))
        });
        let mut cards: Vec<_> = starting
            .chain(listed.iter().filter_map(|asked| Some((asked, self.state(asked)?))))
            .collect();
        cards.sort_by(|(a, _), (b, _)| a.at.total_cmp(&b.at));
        cards
    }

    /// How the card of `asked` is, which its session still asks: none once the answer was taken.
    fn state(&self, asked: &TrustRequest) -> Option<State<'_>> {
        let Some(answer) = self.0.iter().find(|answer| answer.asked.id == asked.id) else {
            let changed = (self.0.iter()).any(|answer| answer.trust && asked_again(&answer.asked, asked));
            return Some(State::Asking { changed });
        };
        match &answer.step {
            Step::Sending { .. } => Some(State::Sending { trust: answer.trust }),
            Step::Taken => None,
            Step::Failed(why) => Some(State::Failed(why)),
        }
    }

    /// `asked`, of the session `session_id` of `machine`, was answered, in place of an answer not taken before: `sent`
    /// is the `requestId` it waits for, or why it could not be sent.
    pub fn sent(
        &mut self,
        machine: &str,
        session_id: &str,
        asked: &TrustRequest,
        trust: bool,
        sent: Result<String, String>,
    ) {
        self.0.retain(|answer| answer.asked.id != asked.id);
        self.0.push(Answer {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
            asked: asked.clone(),
            trust,
            step: match sent {
                Ok(request_id) => Step::Sending { request_id },
                Err(why) => Step::Failed(why),
            },
        });
    }

    /// The `requestId`s of the answers that wait for gasho-daemon's.
    pub fn waiting(&self) -> impl Iterator<Item = &str> {
        self.0.iter().filter_map(|answer| match &answer.step {
            Step::Sending { request_id } => Some(request_id.as_str()),
            Step::Taken | Step::Failed(_) => None,
        })
    }

    /// gasho-daemon's `result` of the answer that waits for `request_id`, if one does.
    pub fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<Told> {
        let answer = (self.0.iter_mut())
            .find(|answer| matches!(&answer.step, Step::Sending { request_id: id } if id == request_id))?;
        let says = if result.ok {
            answer.step = Step::Taken;
            result.warning.clone()
        } else {
            let why = (result.error.clone()).unwrap_or_else(|| i18n::text("orchestration-handoff-failed").into());
            answer.step = Step::Failed(why.clone());
            Some(why)
        };
        Some(Told {
            asked: answer.asked.clone(),
            says,
        })
    }

    /// Whether a card of `session` says that the answer to `asked` was not taken: its own, or that of its being asked
    /// again.
    pub fn tells(&self, machine: &str, session: &SessionInfo, asked: &TrustRequest) -> bool {
        (self.cards(machine, session).into_iter()).any(|(card, state)| match state {
            State::Failed(_) => card.id == asked.id,
            State::Asking { changed } => changed && asked_again(asked, card),
            State::Sending { .. } => false,
        })
    }
}

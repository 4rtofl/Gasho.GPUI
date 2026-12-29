// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The ground of the store: a reducer gives the next state and what is to be done, and only an executor does it.

use gasho_gpui_core::state::{ClientToHub, HubToClient, Machines, Transcript, not_connected};
use gasho_gpui_core::store::conversation::{self, Conversation, Page, Reading};
use gasho_gpui_core::store::{EffectExecutor, Next, Reducer, machines, run};
use serde_json::json;

/// Counts, and says each number it comes to.
#[derive(Debug, Clone, PartialEq)]
struct Counter(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Counted {
    Add(u32),
    Unheard(u32),
}

#[derive(Debug, PartialEq)]
enum Say {
    First(u32),
    Second(u32),
}

impl Reducer for Counter {
    type Input = Counted;
    type Effect = Say;

    fn reduce(self, input: Counted) -> Next<Self, Say> {
        match input {
            Counted::Add(by) => {
                let count = self.0 + by;
                Next::new(Self(count), vec![Say::First(count), Say::Second(count)])
            }
            Counted::Unheard(by) => Next::state(Self(self.0 - by)),
        }
    }
}

/// Keeps what it is asked to do, and answers the effects `answer` has an answer to.
struct Recorder<F> {
    done: Vec<Say>,
    answer: F,
}

impl<F: FnMut(&Say) -> Option<Counted>> EffectExecutor<Counter> for Recorder<F> {
    fn execute(&mut self, effect: Say) -> Option<Counted> {
        let answer = (self.answer)(&effect);
        self.done.push(effect);
        answer
    }
}

#[test]
fn a_reducer_gives_the_next_state_and_what_is_to_be_done_and_the_same_each_time() {
    let next = Counter(1).reduce(Counted::Add(2));
    assert_eq!(next.state, Counter(3));
    assert_eq!(next.effects, [Say::First(3), Say::Second(3)]);
    assert_eq!(Counter(1).reduce(Counted::Add(2)), next);

    let quiet = Counter(3).reduce(Counted::Unheard(1));
    assert_eq!(quiet, Next::state(Counter(2)));
    assert!(quiet.effects.is_empty());
}

#[test]
fn the_effects_are_executed_once_each_in_their_order() {
    let mut executor = Recorder {
        done: vec![],
        answer: |_: &Say| None,
    };
    assert_eq!(run(Counter(0), Counted::Add(1), &mut executor), Counter(1));
    assert_eq!(executor.done, [Say::First(1), Say::Second(1)]);
}

#[test]
fn what_is_known_as_an_effect_is_executed_is_reduced_after_the_others_in_order() {
    // `First(5)` could not be done; `Second(5)` leads on to one more.
    let mut executor = Recorder {
        done: vec![],
        answer: |effect: &Say| match effect {
            Say::First(5) => Some(Counted::Unheard(5)),
            Say::Second(5) => Some(Counted::Add(1)),
            _ => None,
        },
    };
    // 0 + 5, then - 5, then + 1: the other way about, it would have come to 6 in between.
    assert_eq!(run(Counter(0), Counted::Add(5), &mut executor), Counter(1));
    assert_eq!(
        executor.done,
        [Say::First(5), Say::Second(5), Say::First(1), Say::Second(1)]
    );
}

/// The connection as the screen would have it, of which only this knows whether it is open.
#[derive(Default)]
struct Hub {
    open: bool,
    sent: Vec<ClientToHub>,
    /// What a domain did not take, for the next one.
    left: Vec<HubToClient>,
}

impl Hub {
    fn send(&mut self, message: ClientToHub) -> Result<(), String> {
        if !self.open {
            return Err(not_connected().into());
        }
        self.sent.push(message);
        Ok(())
    }
}

impl EffectExecutor<Machines> for Hub {
    fn execute(&mut self, effect: machines::Effect) -> Option<HubToClient> {
        match effect {
            // Lost with the connection: the next one begins with a snapshot.
            machines::Effect::Send(message) => _ = self.send(message),
            machines::Effect::PassOn(message) => self.left.push(message),
        }
        None
    }
}

impl EffectExecutor<Conversation> for Hub {
    fn execute(&mut self, effect: conversation::Effect) -> Option<conversation::Input> {
        match effect {
            conversation::Effect::Send(message) => {
                let error = self.send(message).err()?;
                return Some(conversation::Input::NotSent { error });
            }
            conversation::Effect::PassOn(message) => self.left.push(message),
            conversation::Effect::TurnBegan => {}
        }
        None
    }
}

#[test]
fn a_message_goes_from_domain_to_domain_until_one_takes_it() {
    let mut hub = Hub {
        open: true,
        ..Hub::default()
    };
    let read = conversation::Input::Read {
        page: Page::Latest,
        limit: 50,
    };
    let open = run(Conversation::new(Transcript::new("m1", "s1")), read, &mut hub);
    let message = |json| serde_json::from_value::<HubToClient>(json).expect("a message this app reads");

    let page = message(json!({
        "type": "transcript.page", "machine": "m1", "sessionId": "s1", "total": 1,
        "entries": [{"uuid": "a", "role": "user", "blocks": []}],
    }));
    let known = run(Machines::default(), page, &mut hub);
    assert_eq!(known, Machines::default());
    let page = hub.left.pop().expect("the machines do not take a page");
    let open = run(open, conversation::Input::Message(page), &mut hub);
    assert!(open.transcript().shows("a"));
    assert!(hub.left.is_empty());

    let pong = run(known, message(json!({"type": "pong"})), &mut hub);
    assert_eq!(pong, Machines::default());
    let pong = hub.left.pop().expect("the machines do not take a pong");
    assert_eq!(run(open.clone(), conversation::Input::Message(pong), &mut hub), open);
    assert_eq!(hub.left, [HubToClient::Pong]);
}

#[test]
fn what_could_not_be_sent_comes_back_to_the_state_that_asked() {
    let mut hub = Hub::default();
    let read = conversation::Input::Read {
        page: Page::Latest,
        limit: 50,
    };
    let open = run(Conversation::new(Transcript::new("m1", "s1")), read, &mut hub);
    assert!(hub.sent.is_empty());
    assert_eq!(
        *open.reading(),
        Reading::Failed {
            page: Page::Latest,
            error: not_connected().into()
        }
    );
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the reducers of the store ([`gasho_gpui::store`]) are given of gasho-hub's messages, and the one place that does
//! what they leave to do (4rtofl/Gasho.Epic#2031).

use gasho_gpui::state::{HubToClient, Machines, Transcript};
use gasho_gpui::store::conversation::{self, Conversation};
use gasho_gpui::store::{EffectExecutor, machines, run};

use super::Live;

/// Does the effects over the connection of `live`, whose state being reduced is out of it meanwhile: what needs that
/// state is left to do once it is back.
struct Executor<'a> {
    live: &'a Live,
    /// The message the domain did not take.
    passed_on: Option<HubToClient>,
    turn_began: bool,
}

impl<'a> Executor<'a> {
    fn new(live: &'a Live) -> Self {
        Self {
            live,
            passed_on: None,
            turn_began: false,
        }
    }
}

impl EffectExecutor<Machines> for Executor<'_> {
    fn execute(&mut self, effect: machines::Effect) -> Option<HubToClient> {
        match effect {
            // Lost with the connection: the next one begins with a snapshot.
            machines::Effect::Send(message) => _ = self.live.send(&message),
            machines::Effect::PassOn(message) => self.passed_on = Some(message),
        }
        None
    }
}

impl EffectExecutor<Conversation> for Executor<'_> {
    fn execute(&mut self, effect: conversation::Effect) -> Option<conversation::Input> {
        match effect {
            conversation::Effect::Send(message) => {
                let error = self.live.send(&message).err()?.to_string();
                return Some(conversation::Input::NotSent { error });
            }
            conversation::Effect::PassOn(message) => self.passed_on = Some(message),
            conversation::Effect::TurnBegan => self.turn_began = true,
        }
        None
    }
}

impl Live {
    /// Has the working servers take `message` in. Returns it when it is of another domain.
    pub(super) fn machines_take(&mut self, message: HubToClient) -> Option<HubToClient> {
        // Moved out and back, not copied: the list keeps its version, and what is worked out of it.
        let machines = std::mem::take(&mut self.machines);
        let mut executor = Executor::new(self);
        let machines = run(machines, message, &mut executor);
        let passed_on = executor.passed_on;
        self.machines = machines;
        passed_on
    }

    /// Has the open conversation take `input` in. Returns the message when it is of another domain or conversation.
    pub(super) fn conversation_takes(&mut self, input: conversation::Input) -> Option<HubToClient> {
        let Some(detail) = &mut self.detail else {
            return match input {
                conversation::Input::Message(message) => Some(message),
                _ => None,
            };
        };
        // Moved out and back, as the working servers: a long conversation is not copied for each message.
        let out = Conversation::new(Transcript::default());
        let conversation = std::mem::replace(&mut detail.conversation, out);
        let mut executor = Executor::new(self);
        let conversation = run(conversation, input, &mut executor);
        let Executor {
            passed_on, turn_began, ..
        } = executor;
        if let Some(detail) = &mut self.detail {
            detail.conversation = conversation;
        }
        // It may use a skill added since the skills were read, as gasho-web has it.
        if turn_began {
            self.read_skills();
        }
        passed_on
    }
}

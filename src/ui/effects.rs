// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the reducers of the store ([`gasho_gpui::store`]) are given of gasho-hub's messages, and the one place that does
//! what they leave to do (4rtofl/Gasho.Epic#2031).

use gasho_gpui::state::{HubToClient, Machines};
use gasho_gpui::store::{EffectExecutor, machines, run};

use super::Live;

/// Does the effects over the connection of `live`, whose state being reduced is out of it meanwhile.
struct Executor<'a> {
    live: &'a Live,
    /// The message the domain did not take.
    passed_on: Option<HubToClient>,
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

impl Live {
    /// Has the working servers take `message` in. Returns it when it is of another domain.
    pub(super) fn machines_take(&mut self, message: HubToClient) -> Option<HubToClient> {
        // Moved out and back, not copied: the list keeps its version, and what is worked out of it.
        let machines = std::mem::take(&mut self.machines);
        let mut executor = Executor {
            live: self,
            passed_on: None,
        };
        let machines = run(machines, message, &mut executor);
        let passed_on = executor.passed_on;
        self.machines = machines;
        passed_on
    }
}

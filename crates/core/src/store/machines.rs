// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-hub tells of the working servers, and besides them: the rules are [`Machines::apply`]'s, which this gives
//! what the messages leave to ask gasho-hub for.

use super::{Next, Reducer};
use crate::state::{ClientToHub, HubToClient, Machines};

#[allow(clippy::large_enum_variant, reason = "moved once, as ws::Event is")]
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Send(ClientToHub),
    /// Of another domain, whole: to be handed to the one it is for.
    PassOn(HubToClient),
}

impl Reducer for Machines {
    type Input = HubToClient;
    type Effect = Effect;

    fn reduce(mut self, message: HubToClient) -> Next<Self, Effect> {
        let snapshot = matches!(message, HubToClient::Snapshot { .. });
        if let Some(message) = self.apply(message) {
            return Next::new(self, vec![Effect::PassOn(message)]);
        }
        let stale = self.take_stale().into_iter();
        let mut effects: Vec<Effect> = stale
            .map(|machine| Effect::Send(ClientToHub::MachineGet { machine }))
            .collect();
        if snapshot {
            // Told again only on being asked, on each connection.
            effects.push(Effect::Send(ClientToHub::TokenDaysGet));
        }
        Next::new(self, effects)
    }
}

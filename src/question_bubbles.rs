// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions whose tab still owes its bubble 「✋質問」, as gasho-web's `lib/question-bubbles.ts` follows them (the
//! Beta feature [`TAB_QUESTION_BUBBLE`], 4rtofl/Gasho.Epic#958). A session owes one when it comes to wait for an answer
//! (a question of Claude's, or a permission it asks for) while this app follows the working servers: not when it was
//! already waiting as the app first saw it, its dot tells. It owes it until its tab has shown it, once in view, and no
//! longer once it stops waiting. So it shows once each time the session comes to wait. While the Beta feature is off,
//! none owes one.

use std::collections::{HashMap, HashSet};

use crate::state::{Machines, SessionStatus, TAB_QUESTION_BUBBLE};

/// A session: its working server's id and its own.
type Key = (String, String);

/// Which sessions' tabs owe their bubble.
#[derive(Debug, Default)]
pub struct QuestionBubbles {
    /// Whether each session was waiting in the machines last followed; one not in it was not seen (or has gone).
    waited_before: HashMap<Key, bool>,
    owed: HashSet<Key>,
}

impl QuestionBubbles {
    /// Follows the working servers as `machines` now has them.
    pub fn follow(&mut self, machines: &Machines) {
        let on = machines.beta_enabled(TAB_QUESTION_BUBBLE);
        let mut seen = HashSet::new();
        for machine in machines.list.iter() {
            for session in &machine.sessions {
                let key = (machine.id.clone(), session.session_id.clone());
                let waits = session.status == SessionStatus::Waiting;
                // Not while its working server is away: what it said last may be stale. Its status as said is still
                // kept, so that a session that waited on while the working server was away owes none once it is back.
                if !(machine.connected && waits) {
                    self.owed.remove(&key);
                } else if on && self.waited_before.get(&key) == Some(&false) {
                    self.owed.insert(key.clone());
                }
                self.waited_before.insert(key.clone(), waits);
                seen.insert(key);
            }
        }
        self.waited_before.retain(|key, _| seen.contains(key));
        self.owed.retain(|key| on && seen.contains(key));
    }

    /// Whether the tab of the session `session_id` of `machine` owes its bubble.
    pub fn owes(&self, machine: &str, session_id: &str) -> bool {
        self.owed.contains(&(machine.to_owned(), session_id.to_owned()))
    }

    /// The tab has shown it: it is not owed again until the session comes to wait once more. Whether it was owed.
    pub fn shown(&mut self, machine: &str, session_id: &str) -> bool {
        self.owed.remove(&(machine.to_owned(), session_id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::state::Machines;

    /// m1, `connected` or not, with `sessions` (an id and a status each), and the Beta feature `on` or not.
    fn machines(connected: bool, sessions: &[(&str, &str)], on: bool) -> Machines {
        let sessions: Vec<Value> = sessions
            .iter()
            .map(|(id, status)| json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": status}))
            .collect();
        let mut machines = Machines::default();
        machines.list = vec![
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": connected, "sessions": sessions}))
                .expect("a machine"),
        ]
        .into();
        machines.beta = serde_json::from_value(json!({"channel": "beta", "features": [{
            "id": TAB_QUESTION_BUBBLE, "name": "タブの吹き出し", "description": "", "epic": "4rtofl/Gasho.Epic#958",
            "status": "trial", "default": false, "on": on, "chosen": on, "enabled": on,
        }]}))
        .expect("the Beta features");
        machines
    }

    /// `bubbles` after following m1, connected and with the Beta feature on, with `sessions`.
    fn follow(bubbles: &mut QuestionBubbles, sessions: &[(&str, &str)]) {
        bubbles.follow(&machines(true, sessions, true));
    }

    #[test]
    fn a_session_that_comes_to_wait_owes_its_bubble_until_its_tab_shows_it_once() {
        let mut bubbles = QuestionBubbles::default();
        follow(&mut bubbles, &[("s1", "busy"), ("s2", "idle")]);
        assert!(!bubbles.owes("m1", "s1"));
        follow(&mut bubbles, &[("s1", "waiting"), ("s2", "idle")]);
        assert!(bubbles.owes("m1", "s1"));
        assert!(!bubbles.owes("m1", "s2"));
        assert!(!bubbles.owes("m2", "s1"), "another working server's");
        assert!(bubbles.shown("m1", "s1"));
        assert!(!bubbles.owes("m1", "s1"));
        assert!(!bubbles.shown("m1", "s1"), "shown once");
        // Still waiting: not again.
        follow(&mut bubbles, &[("s1", "waiting"), ("s2", "idle")]);
        assert!(!bubbles.owes("m1", "s1"));
        // Answered, then waiting again: once more.
        follow(&mut bubbles, &[("s1", "busy"), ("s2", "idle")]);
        follow(&mut bubbles, &[("s1", "waiting"), ("s2", "idle")]);
        assert!(bubbles.owes("m1", "s1"));
    }

    #[test]
    fn a_session_waiting_as_it_is_first_seen_owes_none() {
        let mut bubbles = QuestionBubbles::default();
        follow(&mut bubbles, &[("s1", "waiting")]);
        assert!(!bubbles.owes("m1", "s1"));
        // One that starts already waiting, as well.
        follow(&mut bubbles, &[("s1", "waiting"), ("s2", "waiting")]);
        assert!(!bubbles.owes("m1", "s2"));
    }

    #[test]
    fn a_session_that_stops_waiting_or_goes_owes_its_bubble_no_longer() {
        let mut bubbles = QuestionBubbles::default();
        follow(&mut bubbles, &[("s1", "idle"), ("s2", "idle")]);
        follow(&mut bubbles, &[("s1", "waiting"), ("s2", "waiting")]);
        follow(&mut bubbles, &[("s1", "busy"), ("s2", "waiting")]);
        assert!(!bubbles.owes("m1", "s1"), "answered");
        follow(&mut bubbles, &[("s1", "busy")]);
        assert!(!bubbles.owes("m1", "s2"), "gone");
        // Back, waiting: as if first seen.
        follow(&mut bubbles, &[("s1", "busy"), ("s2", "waiting")]);
        assert!(!bubbles.owes("m1", "s2"));
    }

    #[test]
    fn none_owes_a_bubble_while_the_beta_feature_is_off() {
        let mut bubbles = QuestionBubbles::default();
        bubbles.follow(&machines(true, &[("s1", "idle")], false));
        bubbles.follow(&machines(true, &[("s1", "waiting")], false));
        assert!(!bubbles.owes("m1", "s1"));
        // Turned on while it waits: it came to wait before.
        bubbles.follow(&machines(true, &[("s1", "waiting")], true));
        assert!(!bubbles.owes("m1", "s1"));
        // Turned off while one is owed: owed no longer.
        bubbles.follow(&machines(true, &[("s1", "idle")], true));
        bubbles.follow(&machines(true, &[("s1", "waiting")], true));
        assert!(bubbles.owes("m1", "s1"));
        bubbles.follow(&machines(true, &[("s1", "waiting")], false));
        assert!(!bubbles.owes("m1", "s1"));
        // Off the Beta channel, none either.
        let mut off = machines(true, &[("s1", "idle")], true);
        off.beta = None;
        bubbles.follow(&off);
        off.list = machines(true, &[("s1", "waiting")], true).list;
        bubbles.follow(&off);
        assert!(!bubbles.owes("m1", "s1"));
    }

    #[test]
    fn a_session_that_came_to_wait_while_its_working_server_was_away_owes_none_once_it_is_back() {
        let mut bubbles = QuestionBubbles::default();
        bubbles.follow(&machines(true, &[("s1", "idle"), ("s2", "idle")], true));
        // What an offline working server said last may be stale.
        bubbles.follow(&machines(false, &[("s1", "waiting"), ("s2", "idle")], true));
        assert!(!bubbles.owes("m1", "s1"));
        bubbles.follow(&machines(true, &[("s1", "waiting"), ("s2", "idle")], true));
        assert!(!bubbles.owes("m1", "s1"));
        // One that comes to wait once it is back owes one.
        bubbles.follow(&machines(true, &[("s1", "waiting"), ("s2", "waiting")], true));
        assert!(bubbles.owes("m1", "s2"));
        // Owed as its working server goes away: owed no longer.
        bubbles.follow(&machines(false, &[("s1", "waiting"), ("s2", "waiting")], true));
        assert!(!bubbles.owes("m1", "s2"));
    }
}

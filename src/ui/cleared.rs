// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! After /clear, Claude Code goes on in the same process under a new session ID (the session's
//! `previous_session_ids`): what its message box holds goes with it, as gasho-web's `moveDrafts` (`lib/store.ts`)
//! moves the draft, what is picked, the messages sent that are not typed yet and the texts sent before, and the page
//! open on the old ID goes to the new one (`App.tsx`'s `movedTo`), the cursor where it was (`lib/drafts.ts`'s
//! `moveDraft`).

use super::{INPUT, Live, PendingState, Root, Route, Screen, SidePanel, trial};
use gpui::Context;

/// A session's key: its machine's id and its session ID.
type Key = (String, String);

impl Live {
    /// Each ID a session had before /clear that its working server no longer lists, with the ID it goes on under
    /// (gasho-web's `movedSession`).
    pub(super) fn cleared_sessions(&self) -> Vec<(Key, Key)> {
        let mut moved: Vec<(Key, Key)> = vec![];
        for machine in self.machines.list.iter() {
            for session in &machine.sessions {
                for old in &session.previous_session_ids {
                    let from = (machine.id.clone(), old.clone());
                    if machine.sessions.iter().any(|s| s.session_id == *old) || moved.iter().any(|(f, _)| *f == from) {
                        continue;
                    }
                    moved.push((from, (machine.id.clone(), session.session_id.clone())));
                }
            }
        }
        moved
    }
}

impl Root {
    /// Moves what was kept under the IDs /clear replaced to the new ones, and the page open on one of them to its new
    /// ID, with what its box holds as it was being typed.
    pub(super) fn follow_cleared(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let moved = live.cleared_sessions();
        if moved.is_empty() {
            return;
        }
        let open = match &live.route {
            Route::Session { machine, session_id } => Some((machine.clone(), session_id.clone())),
            _ => None,
        };
        for (from, to) in moved {
            // Before a view is open for the new ID.
            trial::plugin_session_changed(self, &from.0, &from.1, &to.1, cx);
            let shown = open.as_ref() == Some(&from)
                && self.detail_ref().is_some_and(|d| d.transcript.is_for(&from.0, &from.1));
            // gasho-web's `movedTo`: the page goes on with the panel it showed beside it, but a terminal, which was the
            // old session's.
            let panel = shown
                .then(|| self.panel.clone())
                .filter(|panel| !matches!(panel, SidePanel::None | SidePanel::Terminal));
            // Nor does a card of the old conversation's.
            #[cfg(feature = "canary")]
            let panel = panel.filter(|panel| *panel != SidePanel::Html);
            let kept = shown.then(|| {
                let cursor = self.inputs[INPUT].read(cx).selected_range().end;
                let picks = self.detail_ref().map(|d| d.picks.clone()).unwrap_or_default();
                // The box's text and files, kept under the old ID to go with the rest.
                self.keep_draft(cx);
                (cursor, picks)
            });
            #[cfg(feature = "canary")]
            self.move_comments(&from, &to, cx);
            self.move_session_state(&from, &to);
            if let Some((cursor, picks)) = kept {
                self.replacing(cx, |this, cx| {
                    this.open_session(&to.0, &to.1, cx);
                    if let Some(panel) = panel {
                        this.open_panel(panel, cx);
                    }
                });
                // Leaving the old page kept its text again under its ID.
                self.drafts.remove(&from);
                self.inputs[INPUT].update(cx, |input, cx| {
                    let text = input.text().to_owned();
                    input.set_text_at(&text, cursor.min(text.len()), cx);
                });
                if let Some(detail) = self.detail_mut() {
                    detail.picks = picks;
                }
            }
        }
    }

    /// What is kept by session under `from`, put under `to`: what was there is of a session that ended (whose
    /// conversation the new one opened again), and gives way (gasho-web's `moveDraft` and `movePending`).
    fn move_session_state(&mut self, from: &Key, to: &Key) {
        if let Some(draft) = self.drafts.remove(from) {
            self.drafts.insert(to.clone(), draft);
        }
        if let Some(picks) = self.kept_picks.remove(from) {
            self.kept_picks.insert(to.clone(), picks);
        }
        self.files.move_drafts(&from.0, &from.1, &to.1);
        if let Some(history) = self.prompt_histories.remove(from) {
            self.prompt_histories.insert(to.clone(), history);
        }
        for sending in self.sending_inputs.iter_mut().filter(|s| s.key == *from) {
            sending.key = to.clone();
            sending.after = 0;
        }
        if let Some(mut list) = self.unsent.remove(from) {
            // Looked for in the new conversation from its first entry.
            for unsent in &mut list {
                unsent.after = 0;
            }
            self.unsent.entry(to.clone()).or_default().extend(list);
        }
        if let Some(list) = self.pending_inputs.remove(from) {
            // One typed in already is not looked for in the new conversation; the others are, from its first entry.
            let moving: Vec<_> = list
                .into_iter()
                .filter(|p| p.state != PendingState::Sent)
                .map(|mut p| {
                    p.after = 0;
                    p
                })
                .collect();
            if !moving.is_empty() {
                self.pending_inputs.entry(to.clone()).or_default().extend(moving);
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::super::tests::root_for_test;
    use super::super::{Draft, Pending, Picks, PromptHistory};
    use super::*;
    use gasho_gpui::attachment::AttachmentQueue;
    use gpui::AppContext as _;
    use serde_json::json;
    use std::collections::HashMap;

    fn key(session: &str) -> Key {
        ("m1".to_owned(), session.to_owned())
    }

    fn pending(state: PendingState, after: u64) -> Pending {
        Pending {
            text: "続き".into(),
            files: vec![],
            state,
            request_id: format!("r{after}"),
            after,
            while_working: false,
            sent_at: None,
            page: false,
            at: 0.,
        }
    }

    // gasho-web's moveDrafts: after /clear (s1 goes on as s2, s3 as s4), the open page goes to s2 with the text being
    // typed and its cursor, and what the other one kept goes under s4.
    #[test]
    fn a_cleared_session_takes_its_box_and_page_to_its_new_id() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                live.machines.list = serde_json::from_value(json!([{
                    "id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "s2", "cwd": "/repo", "status": "idle", "managed": true, "previousSessionIds": ["s1"]},
                        {"sessionId": "s4", "cwd": "/repo", "status": "idle", "managed": true, "previousSessionIds": ["s0", "s3"]},
                        {"sessionId": "s0", "cwd": "/repo", "status": "idle", "managed": true}
                    ]
                }]))
                .unwrap();
                root.inputs[INPUT].update(cx, |input, cx| input.set_text_at("書きかけの指示", 6, cx));
                root.detail_mut().unwrap().picks.ultracode = Some(true);
                root.prompt_histories.entry(key("s1")).or_default().push("前に送った文");
                root.pending_inputs.insert(
                    key("s1"),
                    vec![pending(PendingState::Sent, 3), pending(PendingState::Queued, 4)],
                );
                root.drafts.insert(
                    key("s3"),
                    Draft {
                        text: "s3 の下書き".into(),
                        attachments: AttachmentQueue::default(),
                        thumbs: HashMap::new(),
                    },
                );

                root.follow_cleared(cx);

                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                assert!(matches!(&live.route, Route::Session { session_id, .. } if session_id == "s2"));
                assert!(root.detail_ref().unwrap().transcript.is_for("m1", "s2"));
                let input = root.inputs[INPUT].read(cx);
                assert_eq!(input.text(), "書きかけの指示");
                assert_eq!(input.selected_range(), 6..6);
                assert_eq!(root.detail_ref().unwrap().picks.ultracode, Some(true));
                assert!(!root.drafts.contains_key(&key("s1")));
                assert_eq!(
                    root.prompt_histories.get(&key("s2")).map(PromptHistory::entries),
                    Some(&["前に送った文".to_owned()][..])
                );
                // The one typed in already is not looked for again; the one waiting is, from the first entry.
                let moved = &root.pending_inputs[&key("s2")];
                assert_eq!(moved.len(), 1);
                assert_eq!((moved[0].state, moved[0].after), (PendingState::Queued, 0));
                assert!(!root.pending_inputs.contains_key(&key("s1")));
                // s0 is still listed: it is not s4's to take.
                assert_eq!(root.drafts.get(&key("s4")).map(|d| d.text.as_str()), Some("s3 の下書き"));
                assert!(!root.drafts.contains_key(&key("s3")));

                // Nothing is left to move: it changes nothing again.
                root.follow_cleared(cx);
                assert_eq!(root.inputs[INPUT].read(cx).text(), "書きかけの指示");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's moveDraft: what is picked in a session goes with it after /clear also while another is open (s1 goes
    // on as s2), and nothing is made up for one with nothing picked (s3 goes on as s4).
    #[test]
    fn a_cleared_session_not_open_takes_what_is_picked_to_its_new_id() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let listed = |root: &mut Root, sessions: serde_json::Value| {
                    let Screen::Connected(live) = &mut root.screen else {
                        unreachable!()
                    };
                    live.machines.list = serde_json::from_value(json!([{
                        "id": "m1", "name": "box", "connected": true, "sessions": sessions
                    }]))
                    .unwrap();
                };
                listed(
                    root,
                    json!([
                        {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true},
                        {"sessionId": "s3", "cwd": "/repo", "status": "idle", "managed": true},
                        {"sessionId": "s5", "cwd": "/repo", "status": "idle", "managed": true}
                    ]),
                );
                let picked = Picks {
                    model: Some("sonnet".into()),
                    effort: Some("max".into()),
                    ultracode: Some(true),
                    fast: Some(true),
                    ..Picks::default()
                };
                root.detail_mut().unwrap().picks = picked.clone();
                root.open_session("m1", "s3", cx);
                root.open_session("m1", "s5", cx);

                listed(
                    root,
                    json!([
                        {"sessionId": "s2", "cwd": "/repo", "status": "idle", "managed": true, "previousSessionIds": ["s1"]},
                        {"sessionId": "s4", "cwd": "/repo", "status": "idle", "managed": true, "previousSessionIds": ["s3"]},
                        {"sessionId": "s5", "cwd": "/repo", "status": "idle", "managed": true}
                    ]),
                );
                root.follow_cleared(cx);
                let moved = HashMap::from([(key("s2"), picked.clone())]);
                assert_eq!(root.kept_picks, moved);
                // The list still tells the old IDs as it changes again: what is under the new one stays.
                root.follow_cleared(cx);
                assert_eq!(root.kept_picks, moved);

                root.open_session("m1", "s2", cx);
                assert_eq!(root.detail_ref().unwrap().picks, picked);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

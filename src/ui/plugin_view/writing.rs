// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What was being written to a session in the message box of a view, once that box is gone: its view shows another
//! conversation, or is closed. It waits for the next view with a box of that session, as gasho-web's `promptDraft`, for
//! as long as the app is open.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gasho_gpui::plugin_tree::SessionRef;

/// The texts that wait, by the working server and the session. All the views of a connection share them.
#[derive(Clone, Default)]
pub(super) struct Writing(Rc<RefCell<HashMap<(String, String), String>>>);

fn key(of: &SessionRef) -> (String, String) {
    (of.machine.clone(), of.session_id.clone())
}

impl Writing {
    /// `text` waits for the next box of the session `of`, after what does already.
    pub(super) fn put(&self, of: &SessionRef, text: &str) {
        if text.is_empty() {
            return;
        }
        let mut texts = self.0.borrow_mut();
        let waiting = texts.entry(key(of)).or_default();
        if waiting.trim().is_empty() {
            text.clone_into(waiting);
        } else {
            *waiting = format!("{}\n{text}", waiting.trim_end());
        }
    }

    /// What waits for a box of the session `of`, which has it from now on.
    pub(super) fn take(&self, of: &SessionRef) -> Option<String> {
        self.0.borrow_mut().remove(&key(of))
    }

    /// `text` was sent to the session `of` and not taken: it waits, unless something written since does already.
    pub(super) fn put_back(&self, of: &SessionRef, text: &str) {
        self.0.borrow_mut().entry(key(of)).or_insert_with(|| text.to_owned());
    }

    /// The session `from` goes on as `to` (`/clear`).
    pub(super) fn goes_on(&self, from: &SessionRef, to: &SessionRef) {
        if let Some(text) = self.take(from) {
            self.put(to, &text);
        }
    }

    /// Whether anything waits that the app would lose as it ends.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn any(&self) -> bool {
        self.0.borrow().values().any(|text| !text.trim().is_empty())
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the message box of a view says of what was sent from it: in the bubble over the session's own box
//! ([`super::super::composer::bubble`]), which looks, comes and goes here as it does there.

use gasho_gpui::session_ui_state;
use gpui::{App, IntoElement, div, prelude::*};

use super::super::composer::bubble::{Press, Said, Source, over_box};
use super::super::tab_stops::BUTTON_KEYS;
use super::talk::Talk;
use super::{Act, Drawing, NodeId};

impl Talk {
    /// What the bubble over its message box says: what was not sent, what may not have been, then what the last message
    /// comes with. What the session's state is, is said under the box.
    pub(in crate::ui) fn bubble(&self) -> Option<Said> {
        let said = |source, failed: bool| {
            let (words, _) = self.said.as_ref().filter(|(_, was)| *was == failed)?;
            Some(Said {
                source,
                text: words.clone().into(),
                put_back: None,
            })
        };
        said(Source::Failed, true)
            .or_else(|| self.unsent.map(|unsent| session_ui_state::Said::unsent(unsent).into()))
            .or_else(|| said(Source::Notice, false))
    }
}

impl Drawing {
    /// The bubble over the message box `id` of `talk`, in the room it has while there is something to say.
    pub(super) fn said_over(&self, id: NodeId, talk: &Talk, cx: &App) -> impl IntoElement + use<> {
        let said = talk.bubble();
        let shown = said.is_some();
        // Of the session: what was said of another is not seen to go.
        let of = &talk.session;
        let key = format!("{}-{}-{}", self.id("said", id), of.machine, of.session_id).into();
        let bubble = over_box(key, said, &talk.last_said, |press, button, enabled| match press {
            Press::PutBack => self.keyed(
                button,
                ("putback", id),
                BUTTON_KEYS,
                enabled.then_some(|| Act::PutBack),
                cx,
            ),
            Press::Close(source) => self.changes(button, ("closesaid", id), move || Act::CloseSaid(source), cx),
        });
        div()
            .id(self.id("over", id))
            .when(shown, |b| b.debug_selector(|| "plugin-view-bubble".into()))
            .child(bubble)
    }
}

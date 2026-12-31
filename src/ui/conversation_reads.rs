// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of the open conversation: which one is awaited or could not be read, as the reducer has it
//! ([`Conversation`](gasho_gpui::store::conversation::Conversation)), and how the screen scrolls to what comes
//! (4rtofl/Gasho.Epic#2031).

use gasho_gpui::state::{HubToClient, Transcript};
use gasho_gpui::store::conversation::{Input, Page, Reading};
use gpui::{Pixels, px};

use super::{Detail, Live, PAGE, detail};

impl Detail {
    pub(super) fn transcript(&self) -> &Transcript {
        self.conversation.transcript()
    }

    /// The page asked for and not answered yet.
    pub(super) fn awaited(&self) -> Option<Page> {
        match self.conversation.reading() {
            Reading::Waiting(page) => Some(*page),
            Reading::Idle | Reading::Failed { .. } => None,
        }
    }

    /// Why `page` could not be read, when it is what was asked for last.
    pub(super) fn not_read(&self, page: Page) -> Option<&str> {
        match self.conversation.reading() {
            Reading::Failed { page: failed, error } if *failed == page => Some(error),
            _ => None,
        }
    }

    /// Whether `y` is the very end of the conversation, as it was drawn last, or below it. Nearer than
    /// [`Self::near_end`], for what is to leave the conversation where it is read anywhere above (4rtofl/Gasho.Epic#1807).
    fn is_end(&self, y: Pixels) -> bool {
        y <= -self.scroll.max_offset().y + px(1.)
    }

    /// Whether the conversation is at its end only for want of room, its images but their names while the working server
    /// is away: it was read above that.
    fn is_cut_short(&self) -> bool {
        self.read_above.get().is_some_and(|above| self.is_end(above))
    }

    /// The working server goes: its images are but their names from the next frame on, and the conversation may be too
    /// short to stay where it is read above its end.
    pub(super) fn images_go(&self) {
        // Gone again before it was drawn with them, it is still where it was cut short.
        if self.is_cut_short() {
            return;
        }
        let y = self.scroll.offset().y;
        let above = self.glide.get().is_none() && !self.is_end(y);
        self.read_above.set(above.then_some(y));
    }

    /// The conversation is drawn, its working server `online` or not. It is read where it is from then on once it has its
    /// room again, or was scrolled off the end it was cut short to.
    pub(super) fn forget_cut_short(&self, online: bool) {
        let over = if self.is_cut_short() {
            !self.is_end(self.scroll.offset().y)
        } else {
            online
        };
        if over {
            self.read_above.set(None);
        }
    }

    /// The working server is back: its images take their room again in the next frame, before any is read. At its end or
    /// on its way there, the conversation is at its end then; cut short, it was read above, and is left alone.
    pub(super) fn images_come_back(&mut self) {
        if self.is_cut_short() {
            return;
        }
        self.read_above.set(None);
        let to_end = match self.glide.get() {
            Some(_) => self.jumping.is_none(),
            None => self.is_end(self.scroll.offset().y),
        };
        if to_end {
            self.glide.set(None);
            // The message box may grow as it is back: the conversation stays at its end then too.
            self.composer_online = true;
            self.scroll_to_bottom();
        }
    }
}

/// How the screen follows a message of the open conversation, told before it is taken.
enum Follow {
    /// The entries on screen stay where they are, below the older ones.
    Stay {
        rows: Vec<detail::RowId>,
        entries: usize,
    },
    ToEnd,
    /// The conversation changes, with nothing to scroll.
    Still,
}

impl Follow {
    /// `None` when `message` leaves the conversation as it is, but for why a page could not be read.
    fn of(detail: &Detail, message: &HubToClient, layout: detail::Layout) -> Option<Self> {
        let transcript = detail.transcript();
        match message {
            HubToClient::TranscriptPage {
                machine,
                session_id,
                error: None,
                ..
            } if transcript.is_for(machine, session_id) => detail.awaited().map(|page| match page {
                Page::Latest => Self::ToEnd,
                Page::Older => Self::Stay {
                    rows: detail::row_ids(&transcript.entries, layout),
                    entries: transcript.entries.len(),
                },
            }),
            HubToClient::TranscriptAppend {
                machine, session_id, ..
            } if transcript.is_for(machine, session_id) => {
                Some(if detail.near_end() { Self::ToEnd } else { Self::Still })
            }
            HubToClient::TranscriptTurn {
                machine, session_id, ..
            } if transcript.is_for(machine, session_id) && transcript.turns.is_some() => Some(Self::Still),
            _ => None,
        }
    }

    /// Whether the conversation is told to have changed.
    fn follow(self, detail: &mut Detail, layout: detail::Layout) -> bool {
        match self {
            Self::Stay { rows, entries } => {
                let transcript = detail.transcript();
                let added = transcript.entries.len() - entries;
                let now = detail::row_ids(&transcript.entries, layout);
                let anchor = detail::prepend_anchor(&detail.scroll, &rows, &now, added);
                detail.prepend_anchor.set(anchor);
                return false;
            }
            Self::ToEnd => detail.scroll_to_bottom(),
            Self::Still => {}
        }
        true
    }
}

impl Live {
    /// Asks for the last entries of the open transcript, or for those before the ones shown.
    pub(super) fn load(&mut self, page: Page) {
        self.conversation_takes(Input::Read { page, limit: PAGE });
    }

    /// Asks for `limit` entries before the ones shown.
    pub(super) fn load_older(&mut self, limit: u64) {
        self.conversation_takes(Input::Read {
            page: Page::Older,
            limit,
        });
    }

    /// Reads the open transcript again on a new connection, on which no answer comes to what was asked before.
    pub(super) fn load_again(&mut self) {
        self.conversation_takes(Input::ConnectionLost);
        self.load(Page::Latest);
    }

    /// The answers waited for on the open session's screen do not come.
    pub(super) fn detail_connection_lost(&mut self) {
        if let Some(detail) = &mut self.detail {
            detail.connection_lost();
            detail.github_refs_lost();
        }
        self.conversation_takes(Input::ConnectionLost);
    }

    /// Has the open conversation take `message`: whether it changed, and the message when it is not of it.
    pub(super) fn conversation_message(&mut self, message: HubToClient) -> (bool, Option<HubToClient>) {
        let layout = detail::Layout::of(self);
        let follow = (self.detail.as_ref()).and_then(|detail| Follow::of(detail, &message, layout));
        let passed_on = self.conversation_takes(Input::Message(message));
        let changed = (follow.zip(self.detail.as_mut())).is_some_and(|(follow, detail)| follow.follow(detail, layout));
        (changed, passed_on)
    }
}

/// What a test writes of the conversation without its pages, as they would have brought it.
#[cfg(test)]
pub(super) mod written {
    use std::ops::{Deref, DerefMut};

    use gasho_gpui::state::Transcript;
    use gasho_gpui::store::Reducer;
    use gasho_gpui::store::conversation::{Conversation, Input, Page, Reading};

    use super::super::{Detail, PAGE};

    /// The transcript, put back with the page awaited or failed as it was.
    pub struct Written<'a> {
        conversation: &'a mut Conversation,
        transcript: Transcript,
    }

    impl Deref for Written<'_> {
        type Target = Transcript;

        fn deref(&self) -> &Transcript {
            &self.transcript
        }
    }

    impl DerefMut for Written<'_> {
        fn deref_mut(&mut self) -> &mut Transcript {
            &mut self.transcript
        }
    }

    impl Drop for Written<'_> {
        fn drop(&mut self) {
            let transcript = std::mem::take(&mut self.transcript);
            *self.conversation = with(transcript, self.conversation.reading().clone());
        }
    }

    fn with(transcript: Transcript, reading: Reading) -> Conversation {
        let taken = |conversation: Conversation, input| conversation.reduce(input).state;
        let asked = |page| taken(Conversation::new(transcript.clone()), Input::Read { page, limit: PAGE });
        let conversation = match reading.clone() {
            Reading::Idle => Conversation::new(transcript.clone()),
            Reading::Waiting(page) => asked(page),
            Reading::Failed { page, error } => taken(asked(page), Input::NotSent { error }),
        };
        if !std::thread::panicking() {
            assert_eq!(
                *conversation.reading(),
                reading,
                "older entries are read only where there are some"
            );
        }
        conversation
    }

    impl Detail {
        pub fn transcript_mut(&mut self) -> Written<'_> {
            let transcript = self.conversation.transcript().clone();
            Written {
                conversation: &mut self.conversation,
                transcript,
            }
        }

        /// As [`Live::conversation_takes`](super::super::Live::conversation_takes) does, with nothing done of what it
        /// leaves to do.
        pub fn take_in(&mut self, input: Input) {
            self.conversation = self.conversation.clone().reduce(input).state;
        }

        fn set_reading(&mut self, reading: Reading) {
            self.conversation = with(self.conversation.transcript().clone(), reading);
        }

        /// No page is awaited, nor failed.
        pub fn set_idle(&mut self) {
            self.set_reading(Reading::Idle);
        }

        pub fn set_awaited(&mut self, page: Page) {
            self.set_reading(Reading::Waiting(page));
        }

        pub fn set_not_read(&mut self, page: Page, error: &str) {
            self.set_reading(Reading::Failed {
                page,
                error: error.into(),
            });
        }
    }
}

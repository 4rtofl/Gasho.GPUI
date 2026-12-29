// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images of the open conversation, those sent in it and those of its replies: which are being read, and what came
//! of the others (4rtofl/Gasho.Epic#1873). They last as long as the conversation is open, whatever the screen shows
//! beside it: an answer is taken with the dock closed as well.
//!
//! It reads and decodes nothing: what to read is given back, and the caller brings what came of it. Whether the working
//! server is there to be asked is the caller's to know. The pictures are of the screen's type `P`, which is not known
//! here. Those let go are given back, for the caller to free where they were drawn.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::reply_image::ReplyImage;

/// The session a conversation is of, on its working server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversation {
    pub machine: String,
    pub session_id: String,
}

/// One read of an image, which its answer is brought back with: one of the same image after it is another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// No two of a run of the app are the same, whichever controller they are of.
    id: u64,
    conversation: Conversation,
    image: ReplyImage,
}

impl Read {
    pub fn conversation(&self) -> &Conversation {
        &self.conversation
    }

    pub fn image(&self) -> &ReplyImage {
        &self.image
    }

    /// Whether it is asked for with `file.get`, over the connection to gasho-hub, and lost with it. The others are read
    /// over HTTP.
    fn goes_with_the_connection(&self) -> bool {
        matches!(self.image, ReplyImage::Local { rel: Some(_), .. })
    }
}

/// What came of a read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<P> {
    Loaded(P),
    /// Read, in a type the screen does not draw.
    Unsupported(String),
    /// Not asked for, not read, or not decoded.
    Failed,
}

/// An image that was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Media<P> {
    Reading(Read),
    Done(Outcome<P>),
}

impl<P> Media<P> {
    fn into_picture(self) -> Option<P> {
        match self {
            Self::Done(Outcome::Loaded(picture)) => Some(picture),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Open<P> {
    conversation: Conversation,
    /// By [`ReplyImage::key`].
    media: BTreeMap<String, Media<P>>,
}

/// The images of the open conversation. A screen of several conversations may keep one for each, and make a new one for
/// the next: none takes the answer to a read of another.
#[derive(Debug)]
pub struct MediaController<P> {
    open: Option<Open<P>>,
}

impl<P> Default for MediaController<P> {
    fn default() -> Self {
        Self { open: None }
    }
}

impl<P> MediaController<P> {
    /// `conversation` is the one open from now on: the pictures of the one before, unless it is the same.
    #[must_use = "the pictures are to be freed"]
    pub fn open(&mut self, conversation: Conversation) -> Vec<P> {
        if self.open.as_ref().is_some_and(|open| open.conversation == conversation) {
            return Vec::new();
        }
        let let_go = self.close();
        self.open = Some(Open {
            conversation,
            media: BTreeMap::new(),
        });
        let_go
    }

    /// No conversation is open from now on: the pictures of the one that was.
    #[must_use = "the pictures are to be freed"]
    pub fn close(&mut self) -> Vec<P> {
        self.open.take().map_or_else(Vec::new, |open| {
            open.media.into_values().filter_map(Media::into_picture).collect()
        })
    }

    /// The image kept as `key` ([`ReplyImage::key`]), once asked for.
    pub fn media(&self, key: &str) -> Option<&Media<P>> {
        self.open.as_ref()?.media.get(key)
    }

    /// `image` is shown in the conversation: what to read, unless it was asked for already.
    #[must_use = "the image is to be read"]
    pub fn want(&mut self, image: ReplyImage) -> Option<Read> {
        if self.media(image.key()).is_some() {
            return None;
        }
        self.read(image)
    }

    /// The user opens `image` by itself: what to read, also when it failed before.
    #[must_use = "the image is to be read"]
    pub fn want_opened(&mut self, image: ReplyImage) -> Option<Read> {
        match self.media(image.key()) {
            None | Some(Media::Done(Outcome::Failed)) => self.read(image),
            Some(_) => None,
        }
    }

    fn read(&mut self, image: ReplyImage) -> Option<Read> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let open = self.open.as_mut()?;
        let read = Read {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            conversation: open.conversation.clone(),
            image,
        };
        open.media
            .insert(read.image.key().to_owned(), Media::Reading(read.clone()));
        Some(read)
    }

    /// Keeps what came of `read`, unless its image is no longer waited for or is read by another since: whether it was
    /// kept. A picture that was not was never drawn, and there is nothing to free.
    pub fn finish(&mut self, read: &Read, outcome: Outcome<P>) -> bool {
        let slot = self
            .open
            .as_mut()
            .and_then(|open| open.media.get_mut(read.image.key()))
            .filter(|media| matches!(media, Media::Reading(current) if current.id == read.id));
        let Some(slot) = slot else {
            return false;
        };
        *slot = Media::Done(outcome);
        true
    }

    /// The file at `path` was sent again, and may be another picture: it is read again as it is wanted next. The
    /// picture it was.
    #[must_use = "the picture is to be freed"]
    pub fn sent_again(&mut self, path: &str) -> Option<P> {
        self.open.as_mut()?.media.remove(path)?.into_picture()
    }

    /// gasho-hub or the working server is connected again: the images that failed, maybe only because it was away, and
    /// those whose answer may not come over the lost connection are read again as they are wanted next.
    pub fn connected_again(&mut self) {
        if let Some(open) = &mut self.open {
            open.media.retain(|_, media| match media {
                Media::Reading(read) => !read.goes_with_the_connection(),
                Media::Done(outcome) => !matches!(outcome, Outcome::Failed),
            });
        }
    }
}

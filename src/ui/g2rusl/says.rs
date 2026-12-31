// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a card says of itself in the person's language: why its message was not sent, why its sound is not heard, and why
//! its text cannot go on.
//! They are kept by their kinds, as the language changes while the app runs.

use g2rusl::{RefusedSend, StopReason};
use gasho_gpui::{i18n, not_shown};
use gpui::SharedString;

use crate::ui::reply_card::NotSent;
use crate::ui::sound_output::Unplayed;

/// Why a card's message was not sent, or is not known to have been.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::ui) enum Unsent {
    NotConnected,
    /// It may have come to the session: the card can be sent from again, once the conversation was looked at.
    Maybe,
    /// It would do more than say something.
    Refused(RefusedSend),
    /// As gasho-hub says it.
    Said(SharedString),
}

/// What gasho-hub says of a message its working server did not answer.
const UNANSWERED: [&str; 2] = not_shown!([
    "working server から応答がありません。",
    "working server との接続が切れました。",
]);

impl From<&NotSent> for Unsent {
    fn from(why: &NotSent) -> Self {
        match why {
            NotSent::NoAnswer | NotSent::Lost => Self::Maybe,
            NotSent::Said(error) if UNANSWERED.contains(&error.as_str()) => Self::Maybe,
            NotSent::Said(error) => Self::Said(error.clone().into()),
        }
    }
}

impl Unsent {
    pub(super) fn text(&self) -> SharedString {
        match self {
            Self::NotConnected => i18n::text("g2rusl-not-connected"),
            Self::Maybe => i18n::text("g2rusl-maybe-sent"),
            Self::Refused(RefusedSend::Shell) => i18n::text("g2rusl-refused-shell"),
            Self::Refused(RefusedSend::Command) => i18n::text("g2rusl-refused-command"),
            Self::Refused(RefusedSend::File) => i18n::text("g2rusl-refused-file"),
            Self::Said(error) => return error.clone(),
        }
        .into()
    }
}

/// Why a sound of a card is not heard, as the Viewer says it of its own.
pub(super) fn unplayed(why: &Unplayed) -> String {
    match why {
        Unplayed::NoDevice => i18n::text("viewer-sound-no-device"),
        Unplayed::Busy => i18n::text("viewer-sound-device-busy"),
        Unplayed::NoLibrary => i18n::text("viewer-sound-no-library"),
        Unplayed::NoAnswer => i18n::text("g2rusl-sound-no-answer"),
        Unplayed::Failed(error) => {
            return i18n::text_with("viewer-sound-device-failed", [("error", error.clone().into())]);
        }
    }
    .into_owned()
}

/// Why the text of a card cannot go on with a value.
pub(super) fn stopped(why: &StopReason) -> String {
    let most = |id, most: usize| i18n::text_with(id, [("most", most.into())]);
    match why {
        StopReason::Steps { most: n } => most("g2rusl-stop-steps", *n),
        StopReason::Calls => i18n::text("g2rusl-stop-calls").into_owned(),
        StopReason::Range { most: n } => most("g2rusl-stop-range", *n),
        StopReason::Scan { most: n } => most("g2rusl-stop-scan", *n),
        StopReason::Unit { most: n } => most("g2rusl-stop-unit", *n),
        StopReason::Nesting { most: n } => most("g2rusl-stop-nesting", *n),
        StopReason::Text { most_kb } => most("g2rusl-stop-text", *most_kb),
        StopReason::Parts { most: n } => most("g2rusl-stop-parts", *n),
        StopReason::PartCalls { most: n } => most("g2rusl-stop-part-calls", *n),
        StopReason::Sends { most: n } => most("g2rusl-stop-sends", *n),
        StopReason::Bounds { most } => i18n::text_with("g2rusl-stop-bounds", [("most", (*most).into())]),
        StopReason::SharedInput { name } => {
            i18n::text_with("g2rusl-stop-shared-input", [("name", name.to_string().into())])
        }
        StopReason::Shapes { most: n } => most("g2rusl-stop-shapes", *n),
        StopReason::Sound { notes, seconds } => i18n::text_with(
            "g2rusl-stop-sound",
            [("notes", (*notes).into()), ("seconds", (*seconds).into())],
        ),
    }
}

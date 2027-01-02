// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app's own updates ([`gasho_gpui::self_update`]), told of and asked for in this app's card on the 端末 screen
//! (4rtofl/Gasho.Epic#1752): a newer version, how far its download is, and what went wrong. Nothing is downloaded before
//! the person says to. The other screens tell of it by 端末's badge in the sidebar alone.

use std::time::Duration;

use gasho_gpui::devices_cards::{CardNote, Missed, NotUpdated, Part, Tone};
use gasho_gpui::edition;
use gasho_gpui::http::on_worker;
use gasho_gpui::i18n;
pub use gasho_gpui::self_update::Back;
use gasho_gpui::self_update::feed::{self, Feed, Version};
use gasho_gpui::self_update::place::{ByHand, Place};
use gasho_gpui::self_update::replace::Limits;
use gasho_gpui::self_update::{self, How, Identity, Offer, Ready, Step};
use gpui::{AnyElement, App, Context, Task, Window, prelude::*, px};

use super::devices::{AppUpdate, UpdateAsk, UpdateDialog};
use super::dialogs::{Dialog, primary, secondary};
use super::tab_stops::{KeyedExt, Stops, act};
use super::{Root, Screen, trial};

/// How long after a look the next one is: also after one that did not go (offline, no release yet).
const EVERY: Duration = Duration::from_secs(60 * 60);
/// How long the process that replaced the app is waited for, to take away what it left.
const CLEAN_UP: Duration = Duration::from_secs(5 * 60);

/// The app's own updates.
#[derive(Default)]
pub(super) struct Updates {
    /// Where releases are told of, and where the app is: none in a build that is not released, which does not look.
    feed: Option<Feed>,
    place: Option<Place>,
    state: State,
    /// Looks for a newer version, every [`EVERY`].
    looking: Option<Task<()>>,
    /// The update under way: one, however often the button is pressed.
    work: Option<Task<()>>,
}

#[derive(Default)]
enum State {
    #[default]
    Quiet,
    /// The version before is there again.
    Back(Back),
    Offered(Offer),
    Working(Offer, Step),
    /// Downloaded and checked, while something written would be lost: put in once the person says so.
    Waiting(Offer, Box<Ready>),
    /// Handing over to the process that replaces the app, which then ends.
    Leaving(Version),
    Failed(Offer, String),
}

/// What the card says of a [`State`], and its button.
struct Card {
    note: Option<CardNote>,
    action: Option<Action>,
    /// How much of the new version is downloaded (0 to 1): a bar over the note.
    done: Option<f32>,
}

/// What the card's button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    /// Asks whether to update to the version.
    Update(Version),
    Retry,
    /// Opens the page of the version's release.
    Release(Version),
    /// Opens the new version, ready, although something written is lost.
    Leave,
}

impl Action {
    fn label(self) -> String {
        match self {
            Self::Update(version) => of_version("devices-menu-update", version),
            Self::Retry => i18n::text("app-update-again").into(),
            Self::Release(_) => i18n::text("app-update-open-release").into(),
            Self::Leave => i18n::text("app-update-leave").into(),
        }
    }
}

impl State {
    /// `unsaved`: a file's changes are not saved, which opening the new version loses.
    fn card(&self, unsaved: bool) -> Card {
        let said = |tone, text| {
            Some(CardNote {
                tone,
                text,
                detail: None,
                command: None,
            })
        };
        let (note, action, done) = match self {
            Self::Quiet => (None, None, None),
            Self::Back(back) => (
                said(Tone::Warn, back_text(back)),
                Version::parse(&back.version).map(Action::Release),
                None,
            ),
            Self::Offered(Offer { version, how }) => match how {
                How::Replace(_) => (None, Some(Action::Update(*version)), None),
                How::ByHand(ByHand::Package(package)) => (
                    Some(CardNote {
                        tone: Tone::Muted,
                        text: of_version("app-update-by-package", *version),
                        detail: None,
                        command: package.command(),
                    }),
                    None,
                    None,
                ),
                How::ByHand(why) => (
                    said(Tone::Muted, by_hand_text(*version, *why)),
                    Some(Action::Release(*version)),
                    None,
                ),
            },
            Self::Working(Offer { version, .. }, step) => {
                let (text, done) = match step {
                    Step::Downloading { done, total } => {
                        let percent = (done * 100).checked_div(*total).unwrap_or_default().min(100);
                        let text = i18n::text_with(
                            "app-update-downloading",
                            [("version", version.to_string().into()), ("percent", percent.into())],
                        );
                        (text, percent as f32 / 100.)
                    }
                    Step::Checking => (of_version("app-update-checking", *version), 1.),
                };
                (said(Tone::Muted, text), None, Some(done))
            }
            Self::Waiting(Offer { version, .. }, _) => {
                let id = if unsaved {
                    "app-update-ready-unsaved"
                } else {
                    "app-update-ready"
                };
                let text = of_version(id, *version);
                (said(Tone::Warn, text), Some(Action::Leave), None)
            }
            Self::Leaving(version) => (
                said(Tone::Muted, of_version("app-update-leaving", *version)),
                None,
                None,
            ),
            Self::Failed(Offer { version, .. }, why) => {
                // What the system said of it comes after a colon ([`self_update::Error`]), Chinese's own or one with a
                // space before it in French: under the sentence.
                let colon = why.split_once(gasho_gpui::not_shown!('：'));
                let (why, detail) = match colon.or_else(|| why.split_once(": ")) {
                    // Without the marks around what is filled in, in a language read from right to left: it is alone here.
                    Some((why, detail)) => (
                        why.trim_end(),
                        Some(detail.trim_matches(['\u{2068}', '\u{2069}']).to_owned()),
                    ),
                    None => (why.as_str(), None),
                };
                // The last is Hindi's and Bengali's full stop.
                let why = why.trim_end_matches(gasho_gpui::not_shown!(['。', '.', '\u{0964}']));
                let note = CardNote {
                    tone: Tone::Error,
                    text: i18n::text_with(
                        "app-update-failed",
                        [("version", version.to_string().into()), ("why", why.into())],
                    ),
                    detail,
                    command: None,
                };
                (Some(note), Some(Action::Retry), None)
            }
        };
        Card { note, action, done }
    }
}

impl Updates {
    /// The updates of this build, opened after `back`, if an update did not go through.
    pub(super) fn of_this_build(back: Option<Back>) -> Self {
        Self::new(Feed::of_this_build(), Place::here().ok(), back)
    }

    fn new(feed: Option<Feed>, place: Option<Place>, back: Option<Back>) -> Self {
        Self {
            feed,
            place,
            state: back.map_or(State::Quiet, State::Back),
            ..Self::default()
        }
    }

    /// Whether a newer version is out: 端末's badge in the sidebar.
    pub(super) fn newer(&self) -> bool {
        !matches!(self.state, State::Quiet)
    }

    /// Where this app stands, as the sentence at the top of the 端末 screen tells of it: none while it is the latest.
    fn part(&self) -> Option<Part> {
        let not_updated = |version: String, how| Part {
            not_updated: Some(NotUpdated {
                version: Some(version),
                how,
            }),
            ..Part::default()
        };
        let part = match &self.state {
            State::Quiet => return None,
            State::Back(back) => not_updated(back.version.clone(), Missed::RolledBack),
            State::Failed(offer, _) => not_updated(offer.version.to_string(), Missed::Failed),
            State::Offered(Offer { version, .. })
            | State::Working(Offer { version, .. }, _)
            | State::Waiting(Offer { version, .. }, _)
            | State::Leaving(version) => Part {
                to: Some(version.to_string()),
                ..Part::default()
            },
        };
        Some(Part {
            name: "GPUI".into(),
            ..part
        })
    }
}

impl Root {
    /// Looks for a newer version now and from time to time, and takes away what the last update left.
    pub(super) fn watch_updates(&mut self, cx: &mut Context<Self>) {
        let place = self.updates.place.clone();
        if let Some(place) = place.clone() {
            cx.background_executor()
                .spawn(async move { self_update::clean_up(&place, CLEAN_UP) })
                .detach();
        }
        let Some(feed) = self.updates.feed.clone() else {
            return;
        };
        self.updates.looking = Some(cx.spawn(async move |this, cx| {
            loop {
                let (feed, place) = (feed.clone(), place.clone());
                let look = move || self_update::look(&feed, place.as_ref(), &Identity::of_this_build().version);
                let found = on_worker(look).await;
                // One that could not be read says nothing: it is looked for again.
                if let Ok(Some(offer)) = found
                    && this.update(cx, |this, cx| this.update_found(offer, cx)).is_err()
                {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
        }));
    }

    fn update_found(&mut self, offer: Offer, cx: &mut Context<Self>) {
        // The person is asked about the version offered before: this one is found again at the next look.
        if self.app_update_asked(cx) {
            return;
        }
        let updates = &mut self.updates;
        let tells = match &updates.state {
            State::Quiet | State::Offered(_) => true,
            State::Back(back) => Version::parse(&back.version) != Some(offer.version),
            State::Failed(failed, _) => failed.version < offer.version,
            State::Working(..) | State::Waiting(..) | State::Leaving(_) => false,
        };
        if tells {
            updates.state = State::Offered(offer);
            cx.notify();
        }
    }

    /// Whether a dialog that asks whether to update this app is open.
    fn app_update_asked(&self, cx: &App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        match live.dialog(cx) {
            Some(Dialog::DeviceUpdate(UpdateDialog { ask, .. })) => match ask {
                UpdateAsk::App(_) => true,
                // Gasho Canary's 「すべて更新」 asks of this app with the rest.
                UpdateAsk::Together(ask) => trial::update_together_asks_app(ask),
                UpdateAsk::One(_) | UpdateAsk::All(_) => false,
            },
            _ => false,
        }
    }

    /// Downloads the version offered, or the one that failed again.
    pub(super) fn start_update(&mut self, cx: &mut Context<Self>) {
        let (State::Offered(offer) | State::Failed(offer, _)) = &self.updates.state else {
            return;
        };
        let offer = offer.clone();
        let (Some(feed), Some(place), How::Replace(archive)) =
            (self.updates.feed.clone(), self.updates.place.clone(), offer.how.clone())
        else {
            return;
        };
        let version = offer.version;
        let total = archive.size;
        let (told, steps) = async_channel::unbounded();
        let work = on_worker(move || {
            self_update::prepare(
                &feed,
                &place,
                version,
                &archive,
                &Identity::of_this_build(),
                Limits::default(),
                &mut |step| {
                    told.try_send(step).ok();
                },
            )
        });
        self.updates.state = State::Working(offer, Step::Downloading { done: 0, total });
        self.updates.work = Some(cx.spawn(async move |this, cx| {
            // Until the work is done and lets go of its end.
            while let Ok(now) = steps.recv().await {
                this.update(cx, |this, cx| {
                    if let State::Working(_, step) = &mut this.updates.state {
                        *step = now;
                        cx.notify();
                    }
                })
                .ok();
            }
            let done = work.await;
            this.update(cx, |this, cx| {
                this.updates.work = None;
                let State::Working(offer, _) = std::mem::take(&mut this.updates.state) else {
                    return;
                };
                match done {
                    Err(why) => this.updates.state = State::Failed(offer, why.to_string()),
                    // Before the rest are updated too (Gasho Canary's update-together), it waits for them.
                    Ok(ready) if trial::update_together_holds_app(this) || this.something_written(cx) => {
                        this.updates.state = State::Waiting(offer, Box::new(ready));
                    }
                    Ok(ready) => this.hand_over(offer, ready, cx),
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Opens the new version although something written is lost.
    fn leave_for_update(&mut self, cx: &mut Context<Self>) {
        match std::mem::take(&mut self.updates.state) {
            State::Waiting(offer, ready) => self.hand_over(offer, *ready, cx),
            other => self.updates.state = other,
        }
        cx.notify();
    }

    fn hand_over(&mut self, offer: Offer, ready: Ready, cx: &mut Context<Self>) {
        self.updates.state = State::Leaving(offer.version);
        let work = cx.background_executor().spawn(async move { ready.hand_over() });
        self.updates.work = Some(cx.spawn(async move |this, cx| {
            let left = work.await;
            this.update(cx, |this, cx| {
                this.updates.work = None;
                match left {
                    Ok(leaving) => {
                        leaving.until_the_end();
                        cx.quit();
                    }
                    Err(why) => this.updates.state = State::Failed(offer, why.to_string()),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Whether something is written and not sent or saved, which the app does not keep as it ends: a message, an answer,
    /// what a plugin's view asks for, an API connection's form, a file, a comment on a page. Not looked at are the
    /// searches, the names, places and codes of the other dialogs and the settings, and what is picked rather than
    /// written (docs/self-update.md).
    pub(super) fn something_written(&self, cx: &App) -> bool {
        let on_the_screen = match &self.screen {
            Screen::Connected(live) => {
                live.plugin_views.written(cx)
                    || matches!(live.dialog(cx), Some(Dialog::AccountAdd(d, fields)) if d.form_written(fields, cx))
                    || (live.detail.as_ref())
                        .is_some_and(|detail| !detail.attachments.is_empty() || detail.answer_written(cx))
            }
            _ => false,
        };
        let composer = self.composer.read(cx);
        on_the_screen
            || !composer.input.read(cx).text().trim().is_empty()
            || !composer.drafts.is_empty()
            || !composer.sending_inputs.is_empty()
            || composer.unsent.values().any(|list| !list.is_empty())
            || self.unsaved_files(cx)
            || trial::comments_written(self, cx)
    }

    /// What this app's card on the 端末 screen shows of its update.
    pub(super) fn app_update(&self, stops: &Stops, cx: &Context<Self>) -> AppUpdate {
        let Card { note, action, done } = self.updates.state.card(self.unsaved_files(cx));
        AppUpdate {
            part: self.updates.part(),
            note,
            action: action.map(|action| self.app_update_button(action, stops, cx)),
            done,
        }
    }

    fn app_update_button(&self, action: Action, stops: &Stops, cx: &Context<Self>) -> AnyElement {
        let label = action.label();
        let id = match action {
            Action::Update(_) => "app-update",
            Action::Retry => "app-retry",
            Action::Release(_) => "app-release",
            Action::Leave => "app-leave",
        };
        let button = if action == Action::Leave {
            primary(id, label, true).debug_selector(move || id.into())
        } else {
            secondary(id, label, true)
        };
        button
            .h_8()
            .px_3()
            .text_size(px(13.))
            .on_click(cx.listener(move |this, _, window, cx| this.press_app_update(action, window, cx)))
            .keyed(
                &stops.stop(id, cx),
                act(cx, move |this, window, cx| this.press_app_update(action, window, cx)),
            )
            .into_any_element()
    }

    fn press_app_update(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::Update(version) => {
                self.confirm_device_action(trial::app_update_ask(version.to_string()), window, cx);
            }
            Action::Retry => self.start_update(cx),
            Action::Release(version) => cx.open_url(&feed::page(version)),
            Action::Leave => self.leave_for_update(cx),
        }
    }

    /// Where the update is, for the tests.
    #[cfg(all(test, target_os = "linux"))]
    fn update_state(&self) -> &'static str {
        match &self.updates.state {
            State::Quiet => "quiet",
            State::Back(_) => "back",
            State::Offered(_) => "offered",
            State::Working(..) => "working",
            State::Waiting(..) => "waiting",
            State::Leaving(_) => "leaving",
            State::Failed(..) => "failed",
        }
    }
}

fn back_text(back: &Back) -> String {
    let (to, this) = (&back.version, Identity::of_this_build().version);
    let id = if back.was_put {
        "app-update-did-not-start"
    } else {
        "app-update-not-put"
    };
    i18n::text_with(id, [("version", to.as_str().into()), ("this", this.into())])
}

fn by_hand_text(version: Version, why: ByHand) -> String {
    match why {
        ByHand::Elsewhere | ByHand::Package(_) => of_version("app-update-by-hand", version),
        ByHand::Translocated => i18n::text_with(
            "app-update-move-app",
            [("version", version.to_string().into()), ("app", edition::NAME.into())],
        ),
    }
}

/// The text `id`, which names a version.
fn of_version(id: &str, version: Version) -> String {
    i18n::text_with(id, [("version", version.to_string().into())])
}

/// What Gasho Canary's update-together asks of this app's update.
#[cfg(feature = "canary")]
mod together;

#[cfg(all(test, target_os = "linux"))]
mod tests;

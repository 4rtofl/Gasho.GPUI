// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The band that tells of a newer version of the app, and has the app replaced by it once its button is pressed
//! ([`gasho_gpui::self_update`]). Nothing is downloaded before that.

use std::time::Duration;

use crate::ui::theme::rgb;
use gasho_gpui::edition;
use gasho_gpui::i18n;
pub use gasho_gpui::self_update::Back;
use gasho_gpui::self_update::feed::{self, Feed, Version};
use gasho_gpui::self_update::place::{ByHand, Place};
use gasho_gpui::self_update::replace::Limits;
use gasho_gpui::self_update::{self, How, Identity, Offer, Ready, Step};
use gpui::{App, Context, FontWeight, SharedString, Task, Window, div, prelude::*, px, rgba};

use super::anim::HoverColorsExt;
use super::dialogs::Dialog;
use super::icons::icon;
use super::pages::{BAND_BG, BAND_BUTTON, BAND_BUTTON_BORDER, BAND_TEXT, band};
use super::tab_stops::{KeyedExt, Stops, act};
use super::theme::*;
use super::{INPUT, Root, Screen};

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
    /// The version whose band was closed: not told of again until the app is opened anew.
    closed: Option<Version>,
    pub(super) stops: Stops,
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

impl Updates {
    /// The updates of this build, opened after `back`, if an update did not go through.
    pub(super) fn of_this_build(back: Option<Back>) -> Self {
        Self::new(Feed::of_this_build(), Place::here().ok(), back)
    }

    fn new(feed: Option<Feed>, place: Option<Place>, back: Option<Back>) -> Self {
        Self {
            feed,
            place,
            closed: back.as_ref().and_then(|back| Version::parse(&back.version)),
            state: back.map_or(State::Quiet, State::Back),
            ..Self::default()
        }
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
                let found = cx
                    .background_executor()
                    .spawn(async move { self_update::look(&feed, place.as_ref(), &Identity::of_this_build().version) })
                    .await;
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
        let updates = &mut self.updates;
        let tells = match &updates.state {
            State::Quiet | State::Offered(_) | State::Back(_) => updates.closed != Some(offer.version),
            State::Failed(failed, _) => failed.version < offer.version,
            State::Working(..) | State::Waiting(..) | State::Leaving(_) => false,
        };
        if tells {
            updates.state = State::Offered(offer);
            cx.notify();
        }
    }

    fn close_update(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.updates.closed = match &self.updates.state {
            State::Offered(offer) | State::Failed(offer, _) | State::Waiting(offer, _) => Some(offer.version),
            State::Back(_) => self.updates.closed,
            State::Quiet | State::Working(..) | State::Leaving(_) => return,
        };
        self.updates.state = State::Quiet;
        cx.notify();
    }

    fn open_release(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let version = match &self.updates.state {
            State::Offered(offer) => Some(offer.version),
            State::Back(_) => self.updates.closed,
            _ => None,
        };
        if let Some(version) = version {
            cx.open_url(&feed::page(version));
        }
    }

    /// Downloads the version offered, or the one that failed again.
    fn start_update(&mut self, _: &mut Window, cx: &mut Context<Self>) {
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
        let work = cx.background_executor().spawn(async move {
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
                    Ok(ready) if this.something_written(cx) => {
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
    fn leave_for_update(&mut self, _: &mut Window, cx: &mut Context<Self>) {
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
    /// what a plugin's view asks for, an API connection's form, a file. Not looked at are the searches, the names,
    /// places and codes of the other dialogs and the settings, and what is picked rather than written
    /// (docs/self-update.md).
    fn something_written(&self, cx: &App) -> bool {
        let on_the_screen = match &self.screen {
            Screen::Connected(live) => {
                live.plugin_views.written(cx)
                    || matches!(&live.dialog, Some(Dialog::AccountAdd(d)) if d.form_written(&self.inputs, cx))
                    || (live.detail.as_ref())
                        .is_some_and(|detail| !detail.attachments.is_empty() || detail.answer_written(cx))
            }
            _ => false,
        };
        on_the_screen
            || !self.inputs[INPUT].read(cx).text().trim().is_empty()
            || !self.drafts.is_empty()
            || !self.sending_inputs.is_empty()
            || self.unsent.values().any(|list| !list.is_empty())
            || self.unsaved_files(cx)
    }

    /// The band, while there is something to tell.
    pub(super) fn render_update(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let stops = &self.updates.stops;
        let release = || button("update-release", "app-open-releases", stops, Self::open_release, cx);
        let (text, action, closes) = match &self.updates.state {
            State::Quiet => return None,
            State::Back(back) => (back_text(back), self.updates.closed.map(|_| release()), true),
            State::Offered(Offer { version, how }) => match how {
                How::Replace(_) => (
                    released("app-update-available", *version),
                    Some(button(
                        "update-start",
                        "app-update-start",
                        stops,
                        Self::start_update,
                        cx,
                    )),
                    true,
                ),
                How::ByHand(why) => (by_hand_text(*version, *why), Some(release()), true),
            },
            State::Working(Offer { version, .. }, step) => (step_text(*version, *step), None, false),
            State::Waiting(Offer { version, .. }, _) => (
                of_version("app-update-ready", *version),
                Some(button(
                    "update-leave",
                    "app-update-leave",
                    stops,
                    Self::leave_for_update,
                    cx,
                )),
                true,
            ),
            State::Leaving(version) => (of_version("app-update-leaving", *version), None, false),
            State::Failed(Offer { version, .. }, why) => (
                i18n::text_with(
                    "app-update-failed",
                    [("version", version.to_string().into()), ("why", why.as_str().into())],
                ),
                Some(button(
                    "update-start",
                    "app-update-again",
                    stops,
                    Self::start_update,
                    cx,
                )),
                true,
            ),
        };
        Some(
            band(self.sidebar.narrow)
                // As high as with its button, while it has none.
                .min_h(px(43.))
                .flex_wrap()
                .gap_y_1()
                .debug_selector(|| "update".into())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(rgb(BAND_TEXT))
                        .debug_selector(|| "update-text".into())
                        .child(SharedString::from(text)),
                )
                .children(action)
                .children(closes.then(|| close(stops, cx))),
        )
    }

    /// What the band says, for the tests.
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
    let id = match why {
        ByHand::Elsewhere => "app-update-by-hand",
        ByHand::Translocated => "app-update-move-app",
    };
    released(id, version)
}

/// The text `id` of this app's (`$app`) release `version`.
fn released(id: &str, version: Version) -> String {
    i18n::text_with(
        id,
        [("app", edition::NAME.into()), ("version", version.to_string().into())],
    )
}

/// The text `id` of the version `version`.
fn of_version(id: &str, version: Version) -> String {
    i18n::text_with(id, [("version", version.to_string().into())])
}

fn step_text(version: Version, step: Step) -> String {
    match step {
        Step::Downloading { done, total } => {
            let percent = (done * 100).checked_div(total).unwrap_or_default().min(100);
            i18n::text_with(
                "app-update-downloading",
                [("version", version.to_string().into()), ("percent", percent.into())],
            )
        }
        Step::Checking => of_version("app-update-checking", version),
    }
}

type Press = fn(&mut Root, &mut Window, &mut Context<Root>);

/// A button of the band, `id` its selector too, with the text `label`.
fn button(id: &'static str, label: &str, stops: &Stops, press: Press, cx: &Context<Root>) -> gpui::AnyElement {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .px(px(10.))
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(rgba(BAND_BUTTON_BORDER))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(BAND_BUTTON))
        .cursor_pointer()
        .hover_now(|b| b.bg(rgba(BAND_BG)))
        .child(i18n::text(label))
        .on_click(cx.listener(move |this, _, window, cx| press(this, window, cx)))
        .keyed(&stops.stop(id, cx), act(cx, press))
        .into_any_element()
}

fn close(stops: &Stops, cx: &Context<Root>) -> gpui::AnyElement {
    const ID: &str = "update-close";
    div()
        .id(ID)
        .debug_selector(|| ID.into())
        .flex_none()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .cursor_pointer()
        .hover_now(|b| b.bg(rgba(BAND_BG)))
        .child(icon("x", 14., rgb(BAND_BUTTON)))
        .on_click(cx.listener(|this, _, window, cx| this.close_update(window, cx)))
        .keyed(&stops.stop(ID, cx), act(cx, Root::close_update))
        .into_any_element()
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

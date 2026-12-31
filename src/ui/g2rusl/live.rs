// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a card shows of now (`live`): a pull request, read with the working server's `gh` through gasho-daemon
//! (`github.refs`), and the session it is in, which the app knows. Read while the card is seen, and no more, nor once a
//! message was sent from it: it stays as it was then.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use g2rusl::{Github, Live, Now, Session};
use gasho_gpui::i18n;
use gasho_gpui::state::{
    ClientToHub, CommandResult, GitHubRefItem, GitHubRefKey, GitHubRefKind, GitHubRefState, GitHubRefsError,
    SessionStatus, TranscriptBlock, display_name,
};
use gasho_gpui::work_steps::{WorkStepStatus, plan_of};
use gpui::{App, Context, WeakEntity};
use web_time::Instant;

use super::card::{self, Card};
use crate::ui::{Detail, Root, Screen};

/// How often the session is looked at, and GitHub is read: it answers so many times an hour alone.
const LOOK: Duration = Duration::from_secs(2);
const READ: Duration = Duration::from_secs(60);

/// How far the reading of a card is.
#[derive(Default)]
pub(super) struct Reading {
    /// Someone looks at it every [`LOOK`].
    looking: Cell<bool>,
    /// When GitHub was asked last, and the request not answered yet.
    pub(super) asked_at: Cell<Option<Instant>>,
    request: RefCell<Option<String>>,
    /// Why it is not read, said under the card.
    pub(super) trouble: Cell<Option<Trouble>>,
}

/// Why a pull request is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trouble {
    /// This working server's gasho-daemon does not read GitHub.
    NotHere,
    NotConnected,
    Missing,
    Failed(GitHubRefsError),
}

impl Trouble {
    pub(super) fn text(self) -> String {
        let why = match self {
            Self::NotHere => return i18n::text("g2rusl-pr-not-here").into_owned(),
            Self::NotConnected => return i18n::text("g2rusl-pr-not-connected").into_owned(),
            Self::Missing => return i18n::text("g2rusl-pr-missing").into_owned(),
            Self::Failed(GitHubRefsError::Failed) => return i18n::text("g2rusl-pr-failed").into_owned(),
            // As the card of an issue says it.
            Self::Failed(GitHubRefsError::GhMissing) => i18n::text("app-ref-gh-missing"),
            Self::Failed(GitHubRefsError::GhAuth) => i18n::text("app-ref-gh-logged-out"),
            Self::Failed(GitHubRefsError::RateLimit) => i18n::text("app-ref-rate-limit"),
        };
        i18n::text_with("g2rusl-pr-unread", [("why", why.into())])
    }
}

/// "owner/repository#number".
fn key_of(name: &str) -> Option<GitHubRefKey> {
    let (repo, number) = name.rsplit_once('#')?;
    let (owner, repo) = repo.split_once('/')?;
    Some(GitHubRefKey {
        owner: owner.to_owned(),
        repo: repo.to_owned(),
        number: number.parse().ok()?,
    })
}

fn pulls(card: &Card) -> Vec<(String, GitHubRefKey)> {
    (card.lives().into_iter())
        .filter_map(|live| match live {
            Live::Github(name) => key_of(&name).map(|key| (name, key)),
            _ => None,
        })
        .collect()
}

/// Looks at what `card` shows of now for as long as it is seen: from where it is drawn, so once drawn.
pub(super) fn look(card: &Rc<Card>, root: &WeakEntity<Root>, cx: &mut App) {
    if card.live.looking.get() || !card.seen.get() || card.is_sent() || card.lives().is_empty() {
        return;
    }
    card.live.looking.set(true);
    let (card, root) = (Rc::downgrade(card), root.clone());
    cx.spawn(async move |cx| {
        while let Some(card) = card.upgrade() {
            let looked_at = card.seen.get() && !card.is_sent();
            if !looked_at || !root.update(cx, |root, cx| root.look_at(&card, cx)).unwrap_or(false) {
                card.live.looking.set(false);
                return;
            }
            drop(card);
            cx.background_executor().timer(LOOK).await;
        }
    })
    .detach();
}

impl Root {
    /// Tells `card` of its session as it is now, and asks for its pull requests once they were read a while ago.
    /// Whether the session it is in is on the screen: open, or in the panel beside it.
    fn look_at(&mut self, card: &Rc<Card>, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let is_in = |detail: &&Detail| detail.transcript().is_for(&card.key.machine, &card.key.session);
        let Some(transcript) = self.details().find(is_in).map(Detail::transcript) else {
            return false;
        };
        if card.lives().contains(&Live::Session) {
            let info = live.machines.session(&card.key.machine, &card.key.session);
            let plan = (transcript.entries.iter().rev())
                .flat_map(|entry| entry.blocks.iter().rev())
                .find_map(|block| match block {
                    TranscriptBlock::ToolUse { name, input, .. } => plan_of(name, input),
                    _ => None,
                });
            let now = Session {
                state: info.map(|(_, session)| {
                    match session.status {
                        SessionStatus::Busy => "busy",
                        SessionStatus::Waiting => "waiting",
                        SessionStatus::Idle => "idle",
                        SessionStatus::Unknown => "unknown",
                    }
                    .to_owned()
                }),
                title: info.map(|(_, session)| display_name(session)),
                model: info.and_then(|(_, session)| session.model.clone()),
                step: (plan.iter().flatten())
                    .find(|step| step.status == WorkStepStatus::InProgress)
                    .map(|step| step.title.clone()),
                steps_done: (plan.as_ref()).map(|plan| {
                    let done = plan.iter().filter(|step| step.status == WorkStepStatus::Completed);
                    done.count() as f64
                }),
                steps_total: plan.as_ref().map(|plan| plan.len() as f64),
            };
            card.tell(cx, |known| known.session = Some(now));
        }
        self.read_pulls(card, cx);
        true
    }

    fn read_pulls(&mut self, card: &Rc<Card>, cx: &mut Context<Self>) {
        let refs: Vec<GitHubRefKey> = pulls(card).into_iter().map(|(_, key)| key).collect();
        let now = cx.background_executor().now();
        let asked = card.live.asked_at.get();
        if refs.is_empty() || asked.is_some_and(|at| now.saturating_duration_since(at) < READ) {
            return;
        }
        card.live.asked_at.set(Some(now));
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let machine = live.machines.list.iter().find(|machine| machine.id == card.key.machine);
        let trouble = if !machine.is_some_and(|machine| machine.can_read_github_refs) {
            Some(Trouble::NotHere)
        } else {
            let sent = live.send(&ClientToHub::GitHubRefs {
                request_id: request_id.clone(),
                machine: card.key.machine.clone(),
                refs,
            });
            sent.is_err().then_some(Trouble::NotConnected)
        };
        *card.live.request.borrow_mut() = trouble.is_none().then_some(request_id);
        if let Some(trouble) = trouble {
            say(card, Some(trouble), cx);
        }
    }
}

fn say(card: &Card, trouble: Option<Trouble>, cx: &mut App) {
    if card.live.trouble.replace(trouble) != trouble {
        card.redraw(cx);
    }
}

/// The answer to a `github.refs` of a card: what it read is shown, and why it was not is said, with what was read
/// before still shown.
pub(in crate::ui) fn answered(_: &mut Root, request_id: &str, result: &CommandResult, cx: &mut Context<Root>) {
    let asked = |card: &Rc<Card>| card.live.request.borrow().as_deref() == Some(request_id);
    let Some(card) = card::all().into_iter().find(asked) else {
        return;
    };
    card.live.request.take();
    if card.is_sent() {
        // Read again at once, if that is not sent.
        card.live.asked_at.set(None);
        return;
    }
    let Some(read) = result.github_refs.as_ref().filter(|_| result.ok) else {
        let why = result.github_error.unwrap_or(GitHubRefsError::Failed);
        say(&card, Some(Trouble::Failed(why)), cx);
        return;
    };
    let mut missing = false;
    let mut found = Vec::new();
    for (name, key) in pulls(&card) {
        let of = read.iter().find(|of| {
            of.number == key.number
                && of.owner.eq_ignore_ascii_case(&key.owner)
                && of.repo.eq_ignore_ascii_case(&key.repo)
        });
        match of.and_then(|of| of.item.as_ref()) {
            Some(item) => found.push((name, github(item))),
            None => missing = true,
        }
    }
    card.tell(cx, |now: &mut Now| now.github.extend(found));
    say(&card, missing.then_some(Trouble::Missing), cx);
}

fn github(item: &GitHubRefItem) -> Github {
    let number = |n: Option<u64>| n.map(|n| n as f64);
    Github {
        state: Some(
            match item.state {
                GitHubRefState::Open => "open",
                GitHubRefState::Merged => "merged",
                GitHubRefState::Closed => "closed",
            }
            .to_owned(),
        ),
        title: Some(item.title.clone()),
        draft: (item.kind == GitHubRefKind::Pr).then_some(item.draft),
        url: Some(item.url.clone()).filter(|url| !url.is_empty()),
        comments: Some(item.comments as f64),
        additions: number(item.additions),
        deletions: number(item.deletions),
        changed_files: number(item.changed_files),
        checks: item.checks.as_ref().map(|checks| checks.state.clone()),
        checks_done: item.checks.as_ref().map(|checks| checks.done as f64),
        checks_total: item.checks.as_ref().map(|checks| checks.total as f64),
    }
}

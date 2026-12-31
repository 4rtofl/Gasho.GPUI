// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The card of a number of an issue or a pull request in a reply (4rtofl/Gasho.Epic#1156), as the prototype draws it
//! in EasyUI's Peek Card: its state's icon, `owner/repo` and `#n`; its title; who opened it and when; then a pull
//! request's lines, files and branches, or an issue's labels, sub-issues, comments and when it closed. Its skeleton
//! while it is read; that it is not found, or that GitHub could not be read and why. The card's frame and its opening
//! are [`super::rich_text`]'s: this is what it holds, and how the session's screen reads it (`github.refs`).

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use egpui::motion::{Easing, keyframes};
use gasho_gpui::github_refs::{self, Block, Card, ItemCard, Look, RefCache};
use gasho_gpui::hub;
use gasho_gpui::local_time;
use gasho_gpui::media_controller::Outcome;
use gasho_gpui::state::{ClientToHub, CommandResult, GitHubRefKey};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, FontWeight, Hsla, ParentElement, RenderImage, Rgba, Styled,
    Window, div, img, prelude::*, px, relative,
};

use super::anim::motion_reduced;
use super::icons::icon;
use super::markdown_view::ref_key;
use super::media::decoded;
use super::rich_text::{PeekKey, Peeks};
use super::theme::*;
use super::{Detail, Root};

/// The colors of a state's icon, and of its pill's ground and words.
fn colors(look: Look) -> (Rgba, Rgba, Rgba) {
    match look {
        Look::IssueOpen | Look::PrOpen => (rgb(EMERALD), alpha(EMERALD, 0x24), rgb(EMERALD_300)),
        Look::IssueDone | Look::PrMerged => (rgb(VIOLET_400), alpha(VIOLET, 0x29), rgb(VIOLET_300)),
        Look::PrClosed => (rgb(RED_400), alpha(RED_400, 0x21), rgb(RED_300)),
        Look::IssueNotPlanned | Look::PrDraft => (SUBTLE_FG(), overlay(0x0f), MUTED_ON_GRAY()),
    }
}

/// The colors the initial of an author without an icon is drawn on, by its name.
const HUES: [Shade; 6] = [SKY_300, EMERALD_300, AMBER_300, VIOLET_300, RED_300, CYAN_300];

/// A row of the card's small words (`text-xs`, the muted color).
fn row() -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.))
        .gap_y(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(MUTED_FG())
}

/// The line across the card, from edge to edge.
fn rule() -> Div {
    div().h(px(1.)).mx(px(-12.)).my(px(10.)).bg(border())
}

/// The first line: the state's icon (or what stands for it), `owner/repo` and `#n`.
fn top(repo: &str, number: &str, mark: Option<AnyElement>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(MUTED_FG())
        .children(mark)
        .child(div().min_w_0().truncate().child(repo.to_owned()))
        .child(div().flex_none().text_color(SUBTLE_FG()).child(number.to_owned()))
}

/// What the card of `key` holds, as `cache` knows it, the authors' icons from `avatars`.
pub(super) fn content(
    key: &GitHubRefKey,
    cache: &RefCache,
    avatars: &std::collections::HashMap<String, Arc<RenderImage>>,
    cx: &App,
) -> AnyElement {
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let card = github_refs::card(key, cache.get(key), local_time::offset_seconds(now));
    let repo = format!("{}/{}", key.owner, key.repo);
    let number = format!("#{}", key.number);
    match card {
        Card::Loading => skeleton(&repo, &number, motion_reduced(cx)),
        Card::Item(card) => {
            let avatar = card.author.avatar.as_ref().and_then(|url| avatars.get(url)).cloned();
            item(&card, avatar)
        }
        Card::Missing(said) => trouble(&repo, &number, said, None),
        Card::Failed { title, why } => trouble(&repo, &number, title, why),
    }
}

fn item(card: &ItemCard, avatar: Option<Arc<RenderImage>>) -> AnyElement {
    let (mark, ground, words) = colors(card.look);
    let author = &card.author;
    let face = match avatar {
        Some(image) => img(image)
            .size(px(16.))
            .flex_none()
            .rounded(px(if author.bot { 4. } else { 8. }))
            .into_any_element(),
        None => {
            let hue = HUES[author.name.chars().map(|c| c as usize).sum::<usize>() % HUES.len()];
            div()
                .size(px(16.))
                .flex_none()
                .rounded(px(if author.bot { 4. } else { 8. }))
                .bg(rgb(hue))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(9.))
                .line_height(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(Shade::new(0x0a0a0a, 0xffffff)))
                .child(
                    author
                        .name
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().to_string())
                        .unwrap_or_default(),
                )
                .into_any_element()
        }
    };
    let pill = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .h(px(20.))
        .px(px(8.))
        .rounded_full()
        .bg(ground)
        .text_color(words)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(icon(card.look.icon(), 12., words))
        .child(card.look.word());
    let facts: Vec<AnyElement> = match (&card.pr, &card.issue) {
        (Some(pr), _) => {
            let squares = div().flex().gap(px(2.)).children(pr.blocks.iter().map(|square| {
                let color = match square {
                    Block::Added => rgb(EMERALD),
                    Block::Deleted => rgb(RED_400),
                    Block::Empty => NEUTRAL_700(),
                };
                div().size(px(8.)).rounded(px(2.)).bg(color)
            }));
            let lines = pr.changed.then(|| {
                div()
                    .flex()
                    .gap(px(4.))
                    .child(div().text_color(rgb(EMERALD_400)).child(pr.added.clone()))
                    .child(div().text_color(rgb(RED_400)).child(pr.deleted.clone()))
            });
            vec![
                row()
                    .child(pill)
                    .children(lines)
                    .children(pr.changed.then_some(squares))
                    .child(pr.files.clone())
                    .into_any_element(),
                row()
                    .mt(px(8.))
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .child(pr.branches.clone()),
                    )
                    .into_any_element(),
            ]
        }
        (None, Some(issue)) => {
            let labels = issue.labels.iter().map(|label| {
                div()
                    .flex()
                    .items_center()
                    .h(px(20.))
                    .px(px(7.))
                    .rounded_full()
                    .border_1()
                    .border_color(border())
                    .text_size(px(11.))
                    .text_color(NEUTRAL_300())
                    .child(label.clone())
            });
            let subs = div()
                .flex()
                .items_center()
                .gap(px(4.))
                .when(issue.has_sub_issues, |subs| {
                    subs.child(icon("list-checks", 16., MUTED_FG()))
                })
                .child(issue.sub_issues.clone());
            vec![
                row().child(pill).children(labels).into_any_element(),
                row()
                    .mt(px(8.))
                    .child(subs)
                    .children(issue.comments.clone())
                    .children(issue.closed.clone())
                    .into_any_element(),
            ]
        }
        (None, None) => vec![row().child(pill).into_any_element()],
    };
    div()
        .flex()
        .flex_col()
        .child(top(
            &card.repo,
            &card.number,
            Some(icon(card.look.icon(), 14., rgb(mark)).into_any_element()),
        ))
        .child(
            div()
                .mt(px(6.))
                .mb(px(8.))
                .text_size(px(13.))
                .line_height(relative(1.5))
                .font_weight(FontWeight::MEDIUM)
                .line_clamp(3)
                .text_ellipsis()
                .child(card.title.clone()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(MUTED_FG())
                .child(face)
                .child(
                    div()
                        .flex_none()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(Hsla::from(rgb(FOREGROUND())).opacity(0.9))
                        .child(author.name.clone()),
                )
                .child(div().min_w_0().child(card.when.clone())),
        )
        .child(rule())
        .children(facts)
        .into_any_element()
}

/// That it is not found, or that GitHub could not be read, and why.
fn trouble(repo: &str, number: &str, title: String, why: Option<String>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(top(repo, number, None))
        .child(rule().mt(px(8.)))
        .child(
            div()
                .flex()
                .gap(px(8.))
                .text_size(px(12.))
                .line_height(relative(1.5))
                .text_color(MUTED_FG())
                .child(div().mt(px(1.)).child(icon("triangle-alert", 14., rgb(AMBER))))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .child(title),
                        )
                        .children(why),
                ),
        )
        .into_any_element()
}

/// The card's lines in gray, as they are laid out once read, pulsing (`animate-pulse`) unless the OS asks for less
/// motion.
fn skeleton(repo: &str, number: &str, reduced: bool) -> AnyElement {
    let bar = |height: f32| div().h(px(height)).rounded_full().bg(SECONDARY());
    let bars = div()
        .flex()
        .flex_col()
        .child(top(
            repo,
            number,
            Some(bar(14.).w(px(14.)).flex_none().into_any_element()),
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .mt(px(9.))
                .mb(px(10.))
                .child(bar(10.).w(relative(0.92)))
                .child(bar(10.).w(relative(0.64))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(bar(16.).w(px(16.)).flex_none())
                .child(bar(8.).w(relative(0.55))),
        )
        .child(rule())
        .child(row().child(bar(20.).w(px(72.))).child(bar(8.).w(px(90.))));
    if reduced {
        return bars.into_any_element();
    }
    bars.with_animation(
        "ref-card-pulse",
        Animation::new(Duration::from_secs(2)).repeat(),
        |bars, t| bars.opacity(keyframes(&[1., 0.5, 1.], t, Easing::CubicBezier(0.4, 0., 0.6, 1.))),
    )
    .into_any_element()
}

/// Peek card callbacks shared by agent replies and user messages.
pub(super) fn peeks_for(detail: &Detail, cx: &Context<Root>) -> Peeks {
    let cache = detail.github_refs.clone();
    let avatars = detail.ref_avatars.clone();
    let root = cx.entity().downgrade();
    Peeks {
        content: Rc::new(move |key: &PeekKey, _: &mut Window, cx: &mut App| {
            content(&ref_key(key), &cache, &avatars, cx)
        }),
        opened: Rc::new(move |keys: Vec<PeekKey>, cx: &mut App| {
            let keys: Vec<GitHubRefKey> = keys.iter().map(ref_key).collect();
            root.update(cx, |root, cx| root.read_github_refs(&keys, cx)).ok();
        }),
    }
}

impl super::markdown_view::Reply<'_> {
    /// The cards of the numbers of a reply's text: what they hold as the session's screen knows it, and what reads
    /// them once one opens.
    pub(super) fn peeks(&self) -> Peeks {
        peeks_for(self.detail, self.cx)
    }
}

impl Root {
    /// Reads those of `keys` the open session's screen does not know yet (or failed to read), in one `github.refs`.
    pub(super) fn read_github_refs(&mut self, keys: &[GitHubRefKey], cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        let ask = detail.github_refs.to_ask(keys);
        if ask.is_empty() {
            return;
        }
        let machine = detail.transcript().machine.clone();
        let sent = live.send(&ClientToHub::GitHubRefs {
            request_id: request_id.clone(),
            machine,
            refs: ask.clone(),
        });
        let Some(detail) = &mut live.detail else {
            return;
        };
        let refs = Rc::make_mut(&mut detail.github_refs);
        refs.asked(&ask, &request_id);
        if sent.is_err() {
            refs.connection_lost();
        }
        self.conversation_shows(cx);
    }

    /// The answer to a `github.refs`: what it read is kept, and the icons of those who opened them are read.
    pub(super) fn github_refs_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if !Rc::make_mut(&mut detail.github_refs).answered(request_id, result) {
            return;
        }
        let wanted: Vec<String> = (detail.github_refs.avatars())
            .filter(|url| !detail.ref_avatars.contains_key(*url) && !detail.asked_avatars.contains(*url))
            .map(str::to_owned)
            .collect();
        for url in wanted {
            self.read_ref_avatar(url, cx);
        }
        self.conversation_shows(cx);
    }

    /// Requests context-based `#number` repository inference for uncached messages in the open conversation, bounded
    /// to at most a few concurrent requests (newest messages first) so opening a long history does not flood Haiku.
    #[cfg(feature = "canary")]
    pub(super) fn resolve_github_refs(&mut self, cx: &mut Context<Self>) {
        use gasho_gpui::attachment::{MessagePart, message_parts};
        use gasho_gpui::state::{GitHubRefRepo, SessionStatus, TranscriptBlock, TranscriptRole};

        const MAX_IN_FLIGHT: usize = 3;

        let enabled = self.ref_context.on;
        let (machine, session_id, default_repo, repos, pending) = {
            let super::Screen::Connected(live) = &self.screen else {
                return;
            };
            let Some(detail) = &live.detail else {
                return;
            };
            let machine = detail.transcript().machine.clone();
            let session_id = detail.transcript().session_id.clone();
            if !github_refs::resolves_for(&live.machines, &machine, &session_id, enabled) {
                return;
            }
            let remaining = MAX_IN_FLIGHT.saturating_sub(detail.ref_resolutions.in_flight_count());
            if remaining == 0 {
                return;
            }
            let busy = live
                .machines
                .session(&machine, &session_id)
                .is_some_and(|(_, s)| s.status == SessionStatus::Busy);
            let default_repo = detail.reading.home.as_ref().map(|h| GitHubRefRepo {
                owner: h.owner.clone(),
                repo: h.name.clone(),
            });
            let repos: Vec<GitHubRefRepo> = detail
                .reading
                .repos
                .iter()
                .take(github_refs::MAX_RESOLVE_REPOS)
                .map(|r| GitHubRefRepo {
                    owner: r.owner.clone(),
                    repo: r.name.clone(),
                })
                .collect();
            let transcript = detail.transcript();
            let entries = &transcript.entries;
            let start = transcript.start;
            let mut pending = Vec::new();
            for (idx, entry) in entries.iter().enumerate().rev() {
                if pending.len() >= remaining {
                    break;
                }
                if !matches!(entry.role, TranscriptRole::User | TranscriptRole::Assistant) {
                    continue;
                }
                if busy && idx + 1 == entries.len() && entry.role == TranscriptRole::Assistant {
                    continue;
                }
                let msg_key = github_refs::entry_key(start, idx, entry);
                if !detail.ref_resolutions.needs_ask(&msg_key) {
                    continue;
                }
                let mut numbers = Vec::new();
                let mut raw_parts = Vec::new();
                for block in &entry.blocks {
                    let TranscriptBlock::Text { text, .. } = block else {
                        continue;
                    };
                    raw_parts.push(text.as_str());
                    if entry.role == TranscriptRole::User {
                        for part in message_parts(text) {
                            if let MessagePart::Text(typed) = part {
                                let blocks = detail.transcript_cache.user_markdown(&typed);
                                for n in github_refs::bare_numbers(&blocks) {
                                    if numbers.len() < github_refs::MAX_REFS && !numbers.contains(&n) {
                                        numbers.push(n);
                                    }
                                }
                            }
                        }
                    } else {
                        let blocks = detail.transcript_cache.markdown(text);
                        for n in github_refs::bare_numbers(&blocks) {
                            if numbers.len() < github_refs::MAX_REFS && !numbers.contains(&n) {
                                numbers.push(n);
                            }
                        }
                    }
                }
                if numbers.is_empty() {
                    continue;
                }
                let context = github_refs::context_before(entries, idx);
                let text = github_refs::clip_resolve_text(&raw_parts.join("\n"));
                pending.push((msg_key, text, numbers, context));
            }
            (machine, session_id, default_repo, repos, pending)
        };
        if pending.is_empty() {
            return;
        }
        let mut changed = false;
        for (message_key, text, numbers, context) in pending {
            let request_id = self.request_id();
            let Some(live) = self.live_mut() else {
                break;
            };
            let sent = live.send(&ClientToHub::GitHubRefsResolve {
                request_id: request_id.clone(),
                machine: machine.clone(),
                session_id: session_id.clone(),
                message_key: message_key.clone(),
                text,
                numbers,
                context,
                default_repo: default_repo.clone(),
                repos: repos.clone(),
            });
            let Some(detail) = &mut live.detail else {
                break;
            };
            let resolutions = Rc::make_mut(&mut detail.ref_resolutions);
            resolutions.asked(message_key, request_id);
            if sent.is_err() {
                resolutions.connection_lost();
            }
            changed = true;
        }
        if changed {
            self.conversation_shows(cx);
        }
    }

    /// Applies the answer to a `github.refs.resolve` request and redraws the conversation.
    #[cfg(feature = "canary")]
    pub(super) fn github_refs_resolve_result(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if !Rc::make_mut(&mut detail.ref_resolutions).answered(request_id, result) {
            return;
        }
        self.resolve_github_refs(cx);
        self.conversation_shows(cx);
    }

    /// Reads the GitHub icon at `url` as a picture of Claude's reply is read from the web (`fetch_web_image`).
    fn read_ref_avatar(&mut self, url: String, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.asked_avatars.insert(url.clone());
        let detail_id = detail.id;
        let agent = self.agent.clone();
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            match hub::fetch_web_image(&agent, &url).await {
                Ok(media) => {
                    let icon = decoded(&url, &media.mime, media.bytes, svg_renderer);
                    (url, icon)
                }
                Err(e) => {
                    eprintln!("GitHub のアイコンを読めませんでした（{url}）: {e}");
                    (url, Outcome::Failed)
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let (url, icon) = work.await;
            this.update(cx, |this, cx| {
                let Some(detail) = this.detail_mut().filter(|d| d.id == detail_id) else {
                    return;
                };
                if let Outcome::Loaded(image) = icon {
                    Rc::make_mut(&mut detail.ref_avatars).insert(url, image.clone());
                    this.images.push(image);
                    this.conversation_shows(cx);
                }
            })
            .ok();
        })
        .detach();
    }
}

impl Detail {
    /// The connection to gasho-hub was lost: the numbers asked for fail, and are asked for again as their cards open.
    pub(super) fn github_refs_lost(&mut self) {
        Rc::make_mut(&mut self.github_refs).connection_lost();
        Rc::make_mut(&mut self.ref_resolutions).connection_lost();
    }

    /// Context-resolved overrides for bare `#number` references of `message_key`, when context resolution is enabled.
    pub(super) fn ref_overrides(&self, message_key: &str) -> Option<&github_refs::Overrides> {
        self.ref_context
            .then(|| self.ref_resolutions.overrides(message_key))
            .flatten()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{AvailableSpace, TestAppContext, point, size};
    use serde_json::json;

    use super::super::detail::layer_tests::Written;
    use super::*;

    // 4rtofl/Gasho.Epic#1239 (V2): a title longer than the card's three lines says so.
    #[test]
    fn a_title_past_three_lines_is_cut_with_an_ellipsis() {
        let long = "プラグインの画面に残った見た目と文言の差を、Gasho.Web に揃える。".repeat(8);
        for (title, cut) in [("差を揃える", false), (long.as_str(), true)] {
            let key = GitHubRefKey {
                owner: "4rtofl".into(),
                repo: "Gasho.Epic".into(),
                number: 1,
            };
            let mut cache = RefCache::default();
            cache.asked(std::slice::from_ref(&key), "r1");
            let answer: CommandResult = serde_json::from_value(json!({"ok": true, "githubRefs": [{
                "owner": "4rtofl", "repo": "Gasho.Epic", "number": 1, "item": {
                    "kind": "issue", "title": title, "url": "https://github.com/4rtofl/Gasho.Epic/issues/1",
                    "state": "open", "author": {"login": "octocat"}, "createdAt": "2026-12-20T00:00:00Z"
                }
            }]}))
            .expect("an answer");
            assert!(cache.answered("r1", &answer));
            let written = Arc::new(Written::default());
            let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
            app.add_empty_window().draw(
                point(px(0.), px(0.)),
                size(AvailableSpace::Definite(px(320.)), AvailableSpace::MinContent),
                |_, cx| div().w(px(320.)).child(content(&key, &cache, &Default::default(), cx)),
            );
            assert_eq!(written.cut(title), cut, "{title}");
        }
    }

    // 4rtofl/Gasho.GPUI#1166 conditions 1, 2: Canary sends github.refs.resolve for bare `#123` in replies and user
    // messages and updates cached overrides when the answer arrives.
    #[cfg(feature = "canary")]
    #[test]
    fn context_resolution_requests_haiku_and_updates_links_in_reply_and_user_messages() {
        use super::super::parts::window_for_test;
        use super::super::test_hub::ws_hub;
        use super::super::tests::{connect_for_test, root_for_test};
        use super::super::{Screen, detail};

        let (url, next) = ws_hub(&["github.refs.resolve"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        let machine = json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.170.0",
            "canReadGitHubRefs": true, "canResolveGitHubRefs": true,
            "repos": [{"path": "/gpui", "github": {"owner": "4rtofl", "name": "Gasho.GPUI", "url": "https://github.com/4rtofl/Gasho.GPUI"}}],
            "sessions": [{
                "sessionId": "s1", "cwd": "/epic", "managed": true, "status": "idle", "startedAt": 1,
                "github": {"owner": "4rtofl", "name": "Gasho.Epic", "url": "https://github.com/4rtofl/Gasho.Epic"}
            }]
        });
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("connected");
            };
            live.machines.list = vec![serde_json::from_value(machine).expect("machine")].into();
            live.follow_open_session();
            let entries = vec![
                serde_json::from_value(json!({
                    "uuid": "u1", "role": "user",
                    "blocks": [{"type": "text", "text": "Gasho.GPUI の #123 を見て"}]
                }))
                .unwrap(),
                serde_json::from_value(json!({
                    "uuid": "a1", "role": "assistant",
                    "blocks": [{"type": "text", "text": "#123 と手順 #1 を確認しました"}]
                }))
                .unwrap(),
            ];
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.apply_page("m1", "s1", entries, 0, 2, None, false);
            transcript.loaded = true;
            drop(transcript);
            root.resolve_github_refs(cx);
        });

        let req1 = next();
        let req2 = next();
        let mut by_key = std::collections::HashMap::new();
        for req in [req1, req2] {
            assert_eq!(req["type"], "github.refs.resolve");
            assert_eq!(req["sessionId"], "s1");
            by_key.insert(req["messageKey"].as_str().unwrap().to_owned(), req);
        }
        assert_eq!(by_key["u1"]["numbers"], json!([123]));
        assert_eq!(by_key["a1"]["numbers"], json!([123, 1]));

        let a1_req_id = by_key["a1"]["requestId"].as_str().unwrap().to_owned();
        let answer: CommandResult = serde_json::from_value(json!({
            "ok": true,
            "resolvedGitHubRefs": [
                {"number": 123, "repo": {"owner": "4rtofl", "repo": "Gasho.GPUI"}},
                {"number": 1, "repo": null},
            ],
        }))
        .unwrap();
        root.update(cx, |root, cx| {
            root.github_refs_resolve_result(&a1_req_id, &answer, cx);
            let detail = root.detail_ref().unwrap();
            let overrides = detail.ref_overrides("a1").expect("resolved overrides for a1");
            assert_eq!(
                overrides.get(&123),
                Some(&Some(gasho_gpui::github_refs::Home {
                    owner: "4rtofl".into(),
                    name: "Gasho.GPUI".into(),
                }))
            );
            assert_eq!(overrides.get(&1), Some(&None));
            let _ = detail::Files::of(match &root.screen {
                Screen::Connected(live) => live,
                _ => unreachable!(),
            });
        });
    }

    // 4rtofl/Gasho.GPUI#1166 conditions 3, 5, 6: explicit refs only, disabled setting, or unsupported daemon never
    // sends github.refs.resolve.
    #[cfg(feature = "canary")]
    #[test]
    fn explicit_refs_and_disabled_or_unsupported_never_send_resolve() {
        use super::super::Screen;
        use super::super::parts::window_for_test;
        use super::super::tests::root_for_test;

        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        let set_machine = |root: &mut Root, can_resolve: bool| {
            let machine = json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.170.0",
                "canReadGitHubRefs": true, "canResolveGitHubRefs": can_resolve,
                "sessions": [{
                    "sessionId": "s1", "cwd": "/epic", "managed": true, "status": "idle", "startedAt": 1,
                    "github": {"owner": "4rtofl", "name": "Gasho.Epic", "url": "https://github.com/4rtofl/Gasho.Epic"}
                }]
            });
            let Screen::Connected(live) = &mut root.screen else {
                panic!("connected");
            };
            live.machines.list = vec![serde_json::from_value(machine).expect("machine")].into();
            live.follow_open_session();
        };

        root.update(cx, |root, cx| {
            set_machine(root, true);
            // Condition 3: explicit refs and GitHub URLs only -> nothing queued in ResolveCache.
            let entries = vec![
                serde_json::from_value(json!({
                    "uuid": "e1", "role": "user",
                    "blocks": [{"type": "text", "text": "4rtofl/Gasho.GPUI#123 と https://github.com/4rtofl/Gasho.Epic/issues/2117"}]
                }))
                .unwrap(),
            ];
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.apply_page("m1", "s1", entries, 0, 1, None, false);
            transcript.loaded = true;
            drop(transcript);
            root.resolve_github_refs(cx);
            assert!(root.detail_ref().unwrap().ref_resolutions.state("e1").is_none());

            // Condition 5: setting OFF -> bare `#123` is not requested and overrides stay None.
            let bare = vec![
                serde_json::from_value(json!({
                    "uuid": "e2", "role": "assistant",
                    "blocks": [{"type": "text", "text": "#123 を直す"}]
                }))
                .unwrap(),
            ];
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.apply_page("m1", "s1", bare, 0, 1, None, false);
            transcript.loaded = true;
            drop(transcript);
            root.set_github_ref_context(false, cx);
            root.resolve_github_refs(cx);
            assert!(root.detail_ref().unwrap().ref_resolutions.state("e2").is_none());
            assert!(root.detail_ref().unwrap().ref_overrides("e2").is_none());

            // Condition 6: unsupported working server -> not requested even when setting is ON.
            root.set_github_ref_context(true, cx);
            set_machine(root, false);
            root.resolve_github_refs(cx);
            assert!(root.detail_ref().unwrap().ref_resolutions.state("e2").is_none());
        });
    }
}

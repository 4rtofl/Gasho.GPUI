// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers of GitHub's issues and pull requests in an agent's reply (4rtofl/Gasho.Epic#1156), as the prototype
//! reads them: `#123` of the session's repository, `Gasho.Web#123` of its owner, `owner/repo#123`, and GitHub's
//! address of an issue or a pull request, also as a link's. Each is a link whose card, once the pointer rests on it,
//! says what the working server's `gh` read of it (`github.refs`): what a session's screen keeps while it is open
//! ([`RefCache`]), and what the card says of it ([`card`]).

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;

use crate::i18n::{self, dates};
use crate::state::{
    CommandResult, GitHubRefItem, GitHubRefKey, GitHubRefKind, GitHubRefState, GitHubRefsError, GitHubStateReason,
    Machines,
};
use crate::trial::GITHUB_REF_CARDS;

/// The most numbers one `github.refs` asks for.
pub const MAX_REFS: usize = 20;

/// GitHub's address, before an owner.
const GITHUB: &str = "https://github.com/";

/// The repository `#123` is of: the session's (`SessionInfo.github`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    pub owner: String,
    pub name: String,
}

/// The numbers of a session's replies are read: with the trial feature [`GITHUB_REF_CARDS`], on a working server that
/// reads GitHub ([`cards_for`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    /// Without, `#123` and `Gasho.X#123` are not read: only the numbers that name their owner and repository.
    pub home: Option<Home>,
}

/// Whether the numbers of the replies of the session `session_id` on `machine` are read, and as of which repository.
pub fn cards_for(machines: &Machines, machine: &str, session_id: &str) -> Option<Reading> {
    let (machine, session) = machines.session(machine, session_id)?;
    if !machine.can_read_github_refs || !GITHUB_REF_CARDS {
        return None;
    }
    Some(Reading {
        home: session.github.as_ref().map(|repo| Home {
            owner: repo.owner.clone(),
            name: repo.name.clone(),
        }),
    })
}

/// A number found in a text: where it is written, and what it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub range: Range<usize>,
    pub key: GitHubRefKey,
}

/// JavaScript's `\w`.
fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// A name of GitHub's: an owner's (`[\w-]`) or, with dots, a repository's (`[\w.-]`).
fn name_byte(b: u8, dots: bool) -> bool {
    word(b) || b == b'-' || (dots && b == b'.')
}

/// The digits at the start of `text`, as a number that can be an issue's: none for `0`.
fn number_at(text: &str) -> Option<(usize, u64)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let number: u64 = text[..digits].parse().ok().filter(|n| *n > 0)?;
    Some((digits, number))
}

/// A repository's name as the prototype reads one before `#`: a letter, then letters, digits, `_` and `-`, once with a
/// dot among them (`Gasho.Web`).
fn repo_name(name: &str) -> bool {
    let mut parts = name.split('.');
    let part =
        |p: &str| p.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && p.bytes().all(|b| name_byte(b, false));
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), None, _) => part(a),
        (Some(a), Some(b), None) => part(a) && part(b),
        _ => false,
    }
}

/// The issue or pull request of the address `url`, as GitHub writes it: `https://github.com/<owner>/<repo>/issues/<n>`
/// or `/pull/<n>`, nothing after it.
pub fn of_url(url: &str) -> Option<GitHubRefKey> {
    let (key, end) = url_at(url)?;
    (end == url.len()).then_some(key)
}

/// The address of an issue or a pull request at the start of `text`, and where it ends.
fn url_at(text: &str) -> Option<(GitHubRefKey, usize)> {
    let rest = text.strip_prefix(GITHUB)?;
    let mut parts = rest.splitn(4, '/');
    let (owner, repo, what, tail) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let named = |name: &str, dots: bool| !name.is_empty() && name.bytes().all(|b| name_byte(b, dots));
    if !named(owner, false) || !named(repo, true) || !matches!(what, "issues" | "pull") {
        return None;
    }
    let (digits, number) = number_at(tail)?;
    let end = GITHUB.len() + owner.len() + repo.len() + what.len() + 3 + digits;
    Some((
        GitHubRefKey {
            owner: owner.to_owned(),
            repo: repo.to_owned(),
            number,
        },
        end,
    ))
}

/// The address a number opens: its issue's, which GitHub sends on to the pull request of that number.
pub fn url_of(key: &GitHubRefKey) -> String {
    format!("{GITHUB}{}/{}/issues/{}", key.owner, key.repo, key.number)
}

/// The numbers written in `text`, in order: GitHub's addresses of issues and pull requests, and `#123`, `Gasho.X#123`
/// and `owner/repo#123`, each not right after a word, a `/`, a `#` or a `.`, nor right before a word. `#123` and
/// `Gasho.X#123` are of `home`, and not read without it; `x#123` names no repository of ours.
pub fn find(text: &str, home: Option<&Home>) -> Vec<Found> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let next_url = text[at..].find(GITHUB).map(|i| at + i);
        let next_hash = text[at..].find('#').map(|i| at + i);
        match (next_url, next_hash) {
            (Some(url), hash) if hash.is_none_or(|hash| url < hash) => {
                let before_ok = url == 0 || !word(bytes[url - 1]);
                match url_at(&text[url..]).filter(|_| before_ok) {
                    Some((key, len)) if !bytes.get(url + len).is_some_and(|&b| word(b) || b == b'/') => {
                        found.push(Found {
                            range: url..url + len,
                            key,
                        });
                        at = url + len;
                    }
                    // Not one: what follows its scheme is read on (an address has no `#123` of ours in it).
                    _ => at = url + GITHUB.len(),
                }
            }
            (_, Some(hash)) => {
                at = hash + 1;
                if let Some((range, key)) = number_before(text, hash, home) {
                    at = range.end;
                    found.push(Found { range, key });
                }
            }
            _ => break,
        }
    }
    found
}

/// The number whose `#` is at `hash` in `text`, with what names its repository before it.
fn number_before(text: &str, hash: usize, home: Option<&Home>) -> Option<(Range<usize>, GitHubRefKey)> {
    let bytes = text.as_bytes();
    let (digits, number) = number_at(&text[hash + 1..])?;
    let end = hash + 1 + digits;
    if bytes.get(end).copied().is_some_and(word) {
        return None;
    }
    let repo_start = (0..hash)
        .rev()
        .take_while(|&i| name_byte(bytes[i], true))
        .last()
        .unwrap_or(hash);
    let repo = &text[repo_start..hash];
    let (start, owner) = if repo_start > 0 && bytes[repo_start - 1] == b'/' && !repo.is_empty() {
        let slash = repo_start - 1;
        let owner_start = (0..slash).rev().take_while(|&i| name_byte(bytes[i], false)).last()?;
        (owner_start, Some(&text[owner_start..slash]))
    } else {
        (repo_start, None)
    };
    if start > 0 && matches!(bytes[start - 1], b'/' | b'#' | b'.') {
        return None;
    }
    if !repo.is_empty() && !repo_name(repo) {
        return None;
    }
    let (owner, repo) = match (owner, repo) {
        (Some(owner), repo) => (owner.to_owned(), repo.to_owned()),
        (None, "") => {
            let home = home?;
            (home.owner.clone(), home.name.clone())
        }
        (None, repo) if repo.starts_with("Gasho.") => (home?.owner.clone(), repo.to_owned()),
        (None, _) => return None,
    };
    Some((start..end, GitHubRefKey { owner, repo, number }))
}

/// What a session's screen knows of a number.
#[derive(Debug, Clone, PartialEq)]
pub enum Kept {
    /// Asked for, by the `requestId` of the `github.refs`.
    Asked(String),
    Found(Box<GitHubRefItem>),
    /// The repository has no issue nor pull request of it, or cannot be seen.
    Missing,
    /// Asked for again as its card opens next.
    Failed(GitHubRefsError),
}

/// What a session's screen read of the numbers, kept while it is open: gasho-daemon keeps them a minute for all.
#[derive(Debug, Clone, Default)]
pub struct RefCache {
    kept: HashMap<GitHubRefKey, Kept>,
}

impl RefCache {
    pub fn get(&self, key: &GitHubRefKey) -> Option<&Kept> {
        self.kept.get(key)
    }

    /// Those of `keys` to ask for: not asked yet, or failed; each once, in order, as many as one `github.refs` takes.
    pub fn to_ask(&self, keys: &[GitHubRefKey]) -> Vec<GitHubRefKey> {
        let mut ask: Vec<GitHubRefKey> = Vec::new();
        for key in keys {
            let wanted = matches!(self.kept.get(key), None | Some(Kept::Failed(_)));
            if wanted && !ask.contains(key) && ask.len() < MAX_REFS {
                ask.push(key.clone());
            }
        }
        ask
    }

    /// `keys` were asked for as `request_id`.
    pub fn asked(&mut self, keys: &[GitHubRefKey], request_id: &str) {
        for key in keys {
            self.kept.insert(key.clone(), Kept::Asked(request_id.to_owned()));
        }
    }

    /// The answer to `request_id`: whether it was one. A number it does not say failed.
    pub fn answered(&mut self, request_id: &str, result: &CommandResult) -> bool {
        let asked: Vec<GitHubRefKey> = (self.kept.iter())
            .filter(|(_, kept)| matches!(kept, Kept::Asked(r) if r == request_id))
            .map(|(key, _)| key.clone())
            .collect();
        if asked.is_empty() {
            return false;
        }
        let read = result.github_refs.as_deref().filter(|_| result.ok);
        for key in asked {
            let said = read.and_then(|read| {
                read.iter()
                    .find(|r| r.owner == key.owner && r.repo == key.repo && r.number == key.number)
            });
            let kept = match (read, said) {
                (Some(_), Some(said)) => match &said.item {
                    Some(item) => Kept::Found(Box::new(item.clone())),
                    None => Kept::Missing,
                },
                (Some(_), None) => Kept::Failed(GitHubRefsError::Failed),
                (None, _) => Kept::Failed(result.github_error.unwrap_or(GitHubRefsError::Failed)),
            };
            self.kept.insert(key, kept);
        }
        true
    }

    /// The connection to gasho-hub was lost: no answer comes to the numbers asked for, which fail.
    pub fn connection_lost(&mut self) {
        for kept in self.kept.values_mut() {
            if matches!(kept, Kept::Asked(_)) {
                *kept = Kept::Failed(GitHubRefsError::Failed);
            }
        }
    }

    /// The addresses of the icons of those who opened the numbers read.
    pub fn avatars(&self) -> impl Iterator<Item = &str> {
        self.kept.values().filter_map(|kept| match kept {
            Kept::Found(item) => item
                .author
                .as_ref()
                .map(|a| a.avatar_url.as_str())
                .filter(|url| !url.is_empty()),
            _ => None,
        })
    }
}

/// An issue's or a pull request's state, as its card shows it: its icon, and the word of its pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    IssueOpen,
    /// Closed as completed.
    IssueDone,
    /// Closed as not planned, or as a duplicate.
    IssueNotPlanned,
    PrOpen,
    PrMerged,
    PrClosed,
    PrDraft,
}

impl Look {
    fn of(item: &GitHubRefItem) -> Self {
        match (item.kind, item.state) {
            (GitHubRefKind::Issue, GitHubRefState::Open) => Self::IssueOpen,
            (GitHubRefKind::Issue, _) => match item.state_reason {
                Some(GitHubStateReason::NotPlanned | GitHubStateReason::Duplicate) => Self::IssueNotPlanned,
                _ => Self::IssueDone,
            },
            (GitHubRefKind::Pr, GitHubRefState::Open) if item.draft => Self::PrDraft,
            (GitHubRefKind::Pr, GitHubRefState::Open) => Self::PrOpen,
            (GitHubRefKind::Pr, GitHubRefState::Merged) => Self::PrMerged,
            (GitHubRefKind::Pr, GitHubRefState::Closed) => Self::PrClosed,
        }
    }

    pub fn word(self) -> Cow<'static, str> {
        match self {
            Self::IssueOpen | Self::PrOpen => "Open".into(),
            Self::IssueDone => i18n::text("app-ref-done"),
            Self::IssueNotPlanned => i18n::text("app-ref-not-planned"),
            Self::PrMerged => i18n::text("app-ref-merged"),
            Self::PrClosed => i18n::text("app-ref-closed"),
            Self::PrDraft => "Draft".into(),
        }
    }

    /// Lucide's icon of it.
    pub fn icon(self) -> &'static str {
        match self {
            Self::IssueOpen => "circle-dot",
            Self::IssueDone => "circle-check",
            Self::IssueNotPlanned => "circle-slash",
            Self::PrOpen => "git-pull-request",
            Self::PrMerged => "git-merge",
            Self::PrClosed => "git-pull-request-closed",
            Self::PrDraft => "git-pull-request-draft",
        }
    }
}

/// Who opened it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    /// As GitHub says it: a bot's with `[bot]`.
    pub name: String,
    /// Its GitHub icon's address: none for an account that is gone.
    pub avatar: Option<String>,
    /// Its icon is a rounded square.
    pub bot: bool,
}

/// One of the five squares of a pull request's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Added,
    Deleted,
    Empty,
}

/// What a pull request's card says under its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrFacts {
    /// `+2,625`.
    pub added: String,
    /// `−1`.
    pub deleted: String,
    pub blocks: [Block; 5],
    /// `12 ファイル`, or `差分なし`.
    pub files: String,
    /// Some file changed: the lines and the squares are shown.
    pub changed: bool,
    /// `head → base`.
    pub branches: String,
}

/// What an issue's card says under its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueFacts {
    pub labels: Vec<String>,
    /// `sub-issue 3/3`, or `sub-issue なし`.
    pub sub_issues: String,
    /// It has sub-issues: their icon is shown.
    pub has_sub_issues: bool,
    /// `コメント 2`: none without comments.
    pub comments: Option<String>,
    /// `<日時> に閉じた`.
    pub closed: Option<String>,
}

/// The card of an issue or a pull request that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemCard {
    pub look: Look,
    /// `owner/repo`.
    pub repo: String,
    /// `#123`.
    pub number: String,
    pub title: String,
    pub author: Author,
    /// After the author's name: 「が <日時> に起票しました」, 「が <日時> に開きました」, or for a merged pull request
    /// 「· <日時> に閉じました」 (the auto-merge closed it, not its author).
    pub when: String,
    pub pr: Option<PrFacts>,
    pub issue: Option<IssueFacts>,
}

/// What a number's card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card {
    /// Not read yet: its skeleton.
    Loading,
    Item(Box<ItemCard>),
    /// 「#n は見つかりません」.
    Missing(String),
    Failed {
        title: String,
        why: Option<String>,
    },
}

/// The card of `key`, as `kept` says it, its times `offset` seconds east of UTC.
pub fn card(key: &GitHubRefKey, kept: Option<&Kept>, offset: i64) -> Card {
    match kept {
        None | Some(Kept::Asked(_)) => Card::Loading,
        Some(Kept::Missing) => Card::Missing(i18n::text_with(
            "app-ref-missing",
            [("number", i18n::plain(key.number))],
        )),
        Some(Kept::Failed(error)) => Card::Failed {
            title: i18n::text("app-ref-failed").into(),
            why: match error {
                GitHubRefsError::GhAuth => Some(i18n::text("app-ref-gh-logged-out").into()),
                GitHubRefsError::RateLimit => Some(i18n::text("app-ref-rate-limit").into()),
                GitHubRefsError::GhMissing => Some(i18n::text("app-ref-gh-missing").into()),
                GitHubRefsError::Failed => None,
            },
        },
        Some(Kept::Found(item)) => Card::Item(Box::new(item_card(key, item, offset))),
    }
}

fn item_card(key: &GitHubRefKey, item: &GitHubRefItem, offset: i64) -> ItemCard {
    let look = Look::of(item);
    // The text `id` with the time `iso`.
    let when = |id: &str, iso: &str| {
        let date = day(iso, offset).unwrap_or_else(|| iso.to_owned());
        i18n::text_with(id, [("date", date.into())])
    };
    let author = match &item.author {
        Some(a) => Author {
            name: if a.bot && !a.login.ends_with("[bot]") {
                format!("{}[bot]", a.login)
            } else {
                a.login.clone()
            },
            avatar: Some(a.avatar_url.clone()).filter(|url| !url.is_empty()),
            bot: a.bot,
        },
        None => Author {
            name: "ghost".into(),
            avatar: None,
            bot: false,
        },
    };
    let said = match (&item.merged_at, item.kind) {
        (Some(merged), GitHubRefKind::Pr) if look == Look::PrMerged => when("app-ref-pr-merged", merged),
        (_, GitHubRefKind::Pr) => when("app-ref-pr-opened", &item.created_at),
        (_, GitHubRefKind::Issue) => when("app-ref-issue-opened", &item.created_at),
    };
    let (pr, issue) = match item.kind {
        GitHubRefKind::Pr => {
            let (add, del, files) = (
                item.additions.unwrap_or(0),
                item.deletions.unwrap_or(0),
                item.changed_files.unwrap_or(0),
            );
            let head = item.head_ref_name.as_deref().unwrap_or_default();
            let base = item.base_ref_name.as_deref().unwrap_or_default();
            let pr = PrFacts {
                added: format!("+{}", grouped(add)),
                deleted: format!("−{}", grouped(del)),
                blocks: blocks(add, del),
                files: if files > 0 {
                    i18n::text_with("app-ref-files", [("count", i18n::plain(files))])
                } else {
                    i18n::text("app-ref-no-changes").into()
                },
                changed: files > 0,
                branches: format!("{head} → {base}"),
            };
            (Some(pr), None)
        }
        GitHubRefKind::Issue => {
            let subs = item.sub_issues.unwrap_or_default();
            let issue = IssueFacts {
                labels: item.labels.clone(),
                sub_issues: if subs.total > 0 {
                    i18n::text_with(
                        "app-ref-sub-issues",
                        [
                            ("done", i18n::plain(subs.completed)),
                            ("total", i18n::plain(subs.total)),
                        ],
                    )
                } else {
                    i18n::text("app-ref-no-sub-issues").into()
                },
                has_sub_issues: subs.total > 0,
                comments: (item.comments > 0)
                    .then(|| i18n::text_with("app-ref-comments", [("count", i18n::plain(item.comments))])),
                closed: (item.state != GitHubRefState::Open)
                    .then_some(item.closed_at.as_deref())
                    .flatten()
                    .map(|closed| when("app-ref-closed-on", closed)),
            };
            (None, Some(issue))
        }
    };
    ItemCard {
        look,
        repo: format!("{}/{}", key.owner, key.repo),
        number: format!("#{}", key.number),
        title: item.title.clone(),
        author,
        when: said,
        pr,
        issue,
    }
}

/// The five squares of `add` lines added and `del` removed: their shares of them, each at least one where there are
/// any.
pub fn blocks(add: u64, del: u64) -> [Block; 5] {
    let sum = add + del;
    let (mut a, mut d) = if sum == 0 {
        (0, 0)
    } else {
        let a = ((add as f64 / sum as f64) * 5.).round() as usize;
        (a, 5 - a)
    };
    if sum > 0 && del > 0 && d == 0 {
        (a, d) = (4, 1);
    }
    if sum > 0 && add > 0 && a == 0 {
        (a, d) = (1, 4);
    }
    let mut squares = [Block::Empty; 5];
    for (i, square) in squares.iter_mut().enumerate() {
        *square = if i < a {
            Block::Added
        } else if i < a + d {
            Block::Deleted
        } else {
            Block::Empty
        };
    }
    squares
}

/// `n` with a comma every three digits (`toLocaleString`).
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The ISO 8601 time `iso` as its month, day and time of day `offset` seconds east of UTC: 「12月20日 17:22」, "Dec 20,
/// 17:22".
pub fn day(iso: &str, offset: i64) -> Option<String> {
    let at = crate::usage::parse_iso(iso)?;
    let seconds = (at / 1000.).floor() as i64 + offset;
    let (_, month, day) = crate::dashboard::civil_from_days(seconds.div_euclid(86_400));
    let of_day = seconds.rem_euclid(86_400);
    let time = format!("{}:{:02}", of_day / 3600, of_day / 60 % 60);
    Some(i18n::text_with(
        "time-date-time",
        [("date", dates::month_day(month, day).into()), ("time", time.into())],
    ))
}

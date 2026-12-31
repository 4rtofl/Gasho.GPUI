// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers of GitHub's issues and pull requests in an agent's reply (4rtofl/Gasho.Epic#1156), as the prototype
//! reads them: `#123` of the session's repository, `Gasho.Web#123` of its owner, `owner/repo#123`, and GitHub's
//! address of an issue or a pull request, also as a link's; and `#123` of the repository named before it, as in
//! 「Hub の PR #73」 (4rtofl/Gasho.Epic#1775, [`Paragraph`]). Each is a link whose card, once the pointer rests on it,
//! says what the working server's `gh` read of it (`github.refs`): what a session's screen keeps while it is open
//! ([`RefCache`]), and what the card says of it ([`card`]).

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;

use crate::calendar::{civil_from_days, day_and_second};
use crate::i18n::{self, dates, grouped};
use crate::markdown;
use crate::state::{
    CommandResult, GitHubRefContextRole, GitHubRefContextTurn, GitHubRefItem, GitHubRefKey, GitHubRefKind,
    GitHubRefState, GitHubRefsError, GitHubRepo, GitHubStateReason, MachineInfo, Machines, SessionInfo,
    TranscriptBlock, TranscriptEntry, TranscriptRole,
};
use crate::trial::GITHUB_REF_CARDS;

/// The most numbers one `github.refs` or `github.refs.resolve` asks for.
pub const MAX_REFS: usize = 20;
/// Maximum UTF-16 length of the target message text sent to `github.refs.resolve` (well within gasho-hub's 16,000 cap).
pub const MAX_RESOLVE_TEXT_CHARS: usize = 8_000;
/// Maximum number of known repositories sent to `github.refs.resolve` (matching gasho-hub's 100 cap).
pub const MAX_RESOLVE_REPOS: usize = 100;
const MAX_MESSAGE_KEY_CHARS: usize = 256;
const MAX_CONTEXT_TURNS: usize = 6;
const MAX_CONTEXT_TURN_CHARS: usize = 1_500;

/// Per-number overrides resolved from conversation context (`Some(home)` -> link to that repo, `None` -> not a link).
pub type Overrides = HashMap<u64, Option<Home>>;

/// GitHub's address, before an owner.
const GITHUB: &str = "https://github.com/";

/// What the names of our repositories start with, by which one is told from a word.
const OURS: &str = "Gasho.";

/// What may stand between a repository's name and its number, but spaces, 「の」 and an opening bracket: in any case, a
/// longer one before those it ends with.
const BETWEEN: [&str; 15] = [
    "pull requests",
    "pull request",
    "sub-issues",
    "sub-issue",
    "sub issues",
    "sub issue",
    "sub-prs",
    "sub prs",
    "sub-pr",
    "sub pr",
    "issues",
    "issue",
    "prs",
    "pr",
    "draft",
];

/// What joins the numbers of a row (`#73・#74`), with or without spaces.
const JOINS: [char; 7] = crate::not_shown!(['・', '、', ',', '，', '〜', '～', '~']);

/// What a branch's name or a file's path begins with, not an owner's: `feat/usage` and `docs/canary.md` are no
/// repositories, unless they are known.
const NOT_OWNERS: [&str; 34] = [
    "apps", "assets", "bin", "bugfix", "build", "chore", "ci", "crates", "doc", "docs", "epic", "examples", "feat",
    "feature", "fix", "hotfix", "infra", "issue", "lib", "main", "origin", "packages", "perf", "pr", "refactor",
    "release", "revert", "scripts", "src", "style", "test", "tests", "tools", "upstream",
];

/// A repository on GitHub, as the numbers are read: `#123` is of the session's (`SessionInfo.github`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    pub owner: String,
    pub name: String,
}

impl Home {
    fn of(repo: &GitHubRepo) -> Self {
        Self {
            owner: repo.owner.clone(),
            name: repo.name.clone(),
        }
    }

    /// GitHub tells no upper case from lower.
    fn same(&self, other: &Self) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }

    /// Whether `name` is its name, or the last part of it (`Hub` of `Gasho.Hub`).
    fn is_called(&self, name: &str) -> bool {
        let short = self.name.rsplit('.').next().unwrap_or_default();
        name.eq_ignore_ascii_case(&self.name) || name.eq_ignore_ascii_case(short)
    }
}

/// How the numbers of a session's replies are read: with the trial feature [`GITHUB_REF_CARDS`], on a working server
/// that reads GitHub ([`cards_for`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    /// Without, `#123` and `Gasho.X#123` are not read, unless the repositories known tell which they are of.
    pub home: Option<Home>,
    /// The other repositories a name before a number may be of: those registered with the working server, and those the
    /// session touches.
    pub repos: Vec<Home>,
}

/// Of which repository a number is.
#[derive(Debug, Clone)]
enum Of {
    Repo(Home),
    /// A repository's name is before it, which does not tell which: it is no link, rather than one to another's.
    Untold,
}

impl Reading {
    /// How the numbers of the replies of `session`, on `machine`, are read.
    pub fn of(machine: &MachineInfo, session: &SessionInfo) -> Self {
        let home = session.github.as_ref().map(Home::of);
        let registered = machine.repos.iter().flatten().filter_map(|repo| repo.github.as_ref());
        let touched = session.repos.iter().filter_map(|repo| repo.github.as_ref());
        let mut repos: Vec<Home> = Vec::new();
        for repo in registered.chain(touched).map(Home::of) {
            if !home.iter().chain(&repos).any(|known| known.same(&repo)) {
                repos.push(repo);
            }
        }
        Self { home, repos }
    }

    fn known(&self) -> impl Iterator<Item = &Home> {
        self.home.iter().chain(&self.repos)
    }

    /// The repository known as `name`: none where none is.
    fn named(&self, name: &str) -> Option<Of> {
        let mut called = self.known().filter(|repo| repo.is_called(name));
        let first = called.next()?;
        Some(if called.all(|other| other.same(first)) {
            Of::Repo(first.clone())
        } else {
            Of::Untold
        })
    }
}

/// How the numbers of the replies of the session `session_id` on `machine` are read: none where they are not.
pub fn cards_for(machines: &Machines, machine: &str, session_id: &str) -> Option<Reading> {
    let (machine, session) = machines.session(machine, session_id)?;
    (machine.can_read_github_refs && GITHUB_REF_CARDS).then(|| Reading::of(machine, session))
}

/// Whether bare `#number` references in `session_id` on `machine` should be resolved with Haiku: only in Gasho Canary,
/// when the setting is on, and when the working server supports both `github.refs` and `github.refs.resolve`.
pub fn resolves_for(machines: &Machines, machine: &str, session_id: &str, enabled: bool) -> bool {
    enabled
        && GITHUB_REF_CARDS
        && machines
            .session(machine, session_id)
            .is_some_and(|(m, _)| m.can_read_github_refs && m.can_resolve_github_refs)
}

/// Stable per-message key for caching context resolutions across full-transcript and paged views, bounded to
/// gasho-hub's 256-character `messageKey` limit.
pub fn entry_key(start: u64, index: usize, entry: &TranscriptEntry) -> String {
    if !entry.uuid.is_empty() && entry.uuid.encode_utf16().count() <= MAX_MESSAGE_KEY_CHARS {
        entry.uuid.clone()
    } else {
        format!("entry-{}", start + index as u64)
    }
}

/// Clips target message text for `github.refs.resolve` so long replies stay within gasho-hub's validation limit.
pub fn clip_resolve_text(text: &str) -> String {
    clip_turn(text, MAX_RESOLVE_TEXT_CHARS)
}

/// Bare `#number` references (with no explicit `owner/repo#` or `repo#` prefix, not inside code, links, or tables)
/// in `blocks`, deduplicated in order of appearance, up to [`MAX_REFS`].
pub fn bare_numbers(blocks: &[markdown::Block]) -> Vec<u64> {
    let mut out = Vec::new();
    collect_bare_blocks(blocks, &mut out);
    out
}

fn collect_bare_blocks(blocks: &[markdown::Block], out: &mut Vec<u64>) {
    for block in blocks {
        if out.len() >= MAX_REFS {
            return;
        }
        match block {
            markdown::Block::Heading { spans, .. } | markdown::Block::Paragraph(spans) => {
                collect_bare_inlines(spans, out);
            }
            markdown::Block::List(list) => {
                for item in &list.items {
                    collect_bare_blocks(&item.blocks, out);
                }
            }
            markdown::Block::Quote(inner) => collect_bare_blocks(inner, out),
            markdown::Block::CodeBlock { .. }
            | markdown::Block::Table(_)
            | markdown::Block::Rule
            | markdown::Block::Html(_) => {}
        }
    }
}

fn collect_bare_inlines(spans: &[markdown::Inline], out: &mut Vec<u64>) {
    for span in spans {
        if out.len() >= MAX_REFS {
            return;
        }
        match span {
            markdown::Inline::Text(text) => collect_bare_text(text, out),
            markdown::Inline::Strong(children)
            | markdown::Inline::Emphasis(children)
            | markdown::Inline::Strike(children) => collect_bare_inlines(children, out),
            markdown::Inline::Break
            | markdown::Inline::Code(_)
            | markdown::Inline::Link { .. }
            | markdown::Inline::Image { .. } => {}
        }
    }
}

fn collect_bare_text(text: &str, out: &mut Vec<u64>) {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < text.len() && out.len() < MAX_REFS {
        let next_url = text[at..].find(GITHUB).map(|i| at + i);
        let next_hash = text[at..].find('#').map(|i| at + i);
        match (next_url, next_hash) {
            (Some(url), hash) if hash.is_none_or(|hash| url < hash) => {
                let before_ok = url == 0 || !word(bytes[url - 1]);
                match url_at(&text[url..]).filter(|_| before_ok) {
                    Some((_, len)) if !bytes.get(url + len).is_some_and(|&b| word(b) || b == b'/') => {
                        at = url + len;
                    }
                    _ => at = url + GITHUB.len(),
                }
            }
            (_, Some(hash)) => {
                at = hash + 1;
                if let Some((digits, number)) = number_at(&text[hash + 1..]) {
                    let end = hash + 1 + digits;
                    if !bytes.get(end).copied().is_some_and(word) {
                        let repo = name_at_end(&text[..hash], true);
                        let bare = repo.is_empty() && (hash == 0 || !matches!(bytes[hash - 1], b'/' | b'#' | b'.'));
                        if bare && number <= i32::MAX as u64 && !out.contains(&number) {
                            out.push(number);
                        }
                        at = end;
                    }
                }
            }
            _ => break,
        }
    }
}

/// Preceding user/assistant turns before `target_index` in chronological order (up to 6 turns), clipped to keep
/// requests compact.
pub fn context_before(entries: &[TranscriptEntry], target_index: usize) -> Vec<GitHubRefContextTurn> {
    let mut turns = Vec::new();
    for entry in entries[..target_index.min(entries.len())].iter().rev() {
        let role = match entry.role {
            TranscriptRole::User => GitHubRefContextRole::User,
            TranscriptRole::Assistant => GitHubRefContextRole::Assistant,
            _ => continue,
        };
        let text: String = entry
            .blocks
            .iter()
            .filter_map(|block| match block {
                TranscriptBlock::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }
        turns.push(GitHubRefContextTurn {
            role,
            text: clip_turn(trimmed, MAX_CONTEXT_TURN_CHARS),
        });
        if turns.len() >= MAX_CONTEXT_TURNS {
            break;
        }
    }
    turns.reverse();
    turns
}

fn clip_turn(text: &str, max_chars: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= max_chars {
        return text.to_owned();
    }
    let half = max_chars / 2;
    format!(
        "{}\n…\n{}",
        String::from_utf16_lossy(&units[..half]),
        String::from_utf16_lossy(&units[units.len() - half..])
    )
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

/// The numbers written in `text`, a paragraph of one piece ([`Paragraph::text`]).
pub fn find(text: &str, reading: &Reading) -> Vec<Found> {
    Paragraph::new(reading).text(text)
}

/// A paragraph whose numbers are read piece by piece, as it is drawn: what is before a piece names the repository of
/// its numbers too (`**Hub** の #73`).
#[derive(Debug)]
pub struct Paragraph<'a> {
    reading: &'a Reading,
    overrides: Option<&'a Overrides>,
    /// Its text so far.
    text: String,
    /// Where the last number in it ends, and of which repository it is: those of its row are of the same.
    last: Option<(usize, Of)>,
}

impl<'a> Paragraph<'a> {
    pub fn new(reading: &'a Reading) -> Self {
        Self::with_overrides(reading, None)
    }

    pub fn with_overrides(reading: &'a Reading, overrides: Option<&'a Overrides>) -> Self {
        Self {
            reading,
            overrides,
            text: String::new(),
            last: None,
        }
    }

    /// A piece whose numbers are not read, as inline code or a link's text: it may name the repository of those after
    /// it.
    pub fn skip(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// The text so far ends with a link to `key`: where it is written as its number, a row may go on from it.
    pub fn linked(&mut self, key: &GitHubRefKey) {
        if self.text.ends_with(&key.number.to_string()) {
            self.last = Some((self.text.len(), Of::Repo(repo_of(key))));
        }
    }

    /// The numbers written in the next piece, `text`, in order, each where it is in it: GitHub's addresses of issues and
    /// pull requests, and `#123`, `Gasho.X#123` and `owner/repo#123`, each not right after a word, a `/`, a `#` or a `.`,
    /// nor right before a word.
    ///
    /// `#123` is of the repository named before it ([`Self::repository_before`]), or else the session's; `Gasho.X#123`
    /// of the one known by that name, or else the session's owner's; `X#123` of the one known by that name, and else no
    /// number. Where more than one is known by a name, its number is none.
    pub fn text(&mut self, text: &str) -> Vec<Found> {
        let from = self.text.len();
        self.text.push_str(text);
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
                            at = url + len;
                            self.last = Some((from + at, Of::Repo(repo_of(&key))));
                            found.push(Found { range: url..at, key });
                        }
                        // Not one: what follows its scheme is read on (an address has no `#123` of ours in it).
                        _ => at = url + GITHUB.len(),
                    }
                }
                (_, Some(hash)) => {
                    at = hash + 1;
                    if let Some((range, number, of)) = self.number_at_hash(from, hash) {
                        at = range.end;
                        if let Of::Repo(repo) = &of {
                            let key = GitHubRefKey {
                                owner: repo.owner.clone(),
                                repo: repo.name.clone(),
                                number,
                            };
                            found.push(Found { range, key });
                        }
                        self.last = Some((from + at, of));
                    }
                }
                _ => break,
            }
        }
        found
    }

    /// The number whose `#` is at `hash` in the piece that starts at `from`: where it is in the piece, with what is
    /// right before it of its repository's name, and of which repository it is.
    fn number_at_hash(&self, from: usize, hash: usize) -> Option<(Range<usize>, u64, Of)> {
        let text = &self.text[from..];
        let bytes = text.as_bytes();
        let (digits, number) = number_at(&text[hash + 1..])?;
        let end = hash + 1 + digits;
        if bytes.get(end).copied().is_some_and(word) {
            return None;
        }
        let repo = name_at_end(&text[..hash], true);
        let repo_start = hash - repo.len();
        let (start, owner) = match text[..repo_start].strip_suffix('/') {
            Some(before) if !repo.is_empty() => {
                let owner = name_at_end(before, false);
                if owner.is_empty() {
                    return None;
                }
                (before.len() - owner.len(), Some(owner))
            }
            _ => (repo_start, None),
        };
        if start > 0 && matches!(bytes[start - 1], b'/' | b'#' | b'.') {
            return None;
        }
        if !repo.is_empty() && !repo_name(repo) {
            return None;
        }
        let of = match (owner, repo) {
            (Some(owner), repo) => Of::Repo(Home {
                owner: owner.to_owned(),
                name: repo.to_owned(),
            }),
            (None, "") => match self.overrides.and_then(|map| map.get(&number)) {
                Some(Some(repo)) => Of::Repo(repo.clone()),
                Some(None) => Of::Untold,
                None => self.repository_before(from + hash)?,
            },
            (None, repo) => match self.reading.named(repo) {
                Some(of) => of,
                None if repo.starts_with(OURS) => Of::Repo(Home {
                    owner: self.reading.home.as_ref()?.owner.clone(),
                    name: repo.to_owned(),
                }),
                None => return None,
            },
        };
        Some((start..end, number, of))
    }

    /// Of which repository the number is whose `#` is at `hash`, with no name right before it in its piece: the one of
    /// the number it is in a row with, the one whose name is before it in its sentence with nothing but [`BETWEEN`]
    /// between them, or the session's. None where the session has none.
    fn repository_before(&self, hash: usize) -> Option<Of> {
        if let Some((end, of)) = &self.last {
            let between = &self.text[*end..hash];
            if between.contains(JOINS) && between.chars().all(|c| space(c) || JOINS.contains(&c)) {
                return Some(of.clone());
            }
        }
        let home = || self.reading.home.clone().map(Of::Repo);
        let before = without_between(&self.text[..hash]);
        let name = name_at_end(before, true);
        let before = &before[..before.len() - name.len()];
        // A sentence's end, or another number.
        if name.is_empty() || name.ends_with('.') || before.ends_with('#') {
            return home();
        }
        if let Some(before) = before.strip_suffix('/') {
            let owner = name_at_end(before, false);
            let repo = Home {
                owner: owner.to_owned(),
                name: name.to_owned(),
            };
            // More before it: a path.
            let whole = !owner.is_empty() && !before[..before.len() - owner.len()].ends_with(['/', '.', '@', '~']);
            let known = self.reading.known().any(|known| known.same(&repo));
            let looks = repo_name(name) && !NOT_OWNERS.iter().any(|not| not.eq_ignore_ascii_case(owner));
            return if whole && (known || looks) {
                Some(Of::Repo(repo))
            } else {
                home()
            };
        }
        match self.reading.named(name) {
            Some(of) => Some(of),
            None if name.starts_with(OURS) => Some(Of::Untold),
            // Only a word.
            None => home(),
        }
    }
}

/// The repository `key` is of.
fn repo_of(key: &GitHubRefKey) -> Home {
    Home {
        owner: key.owner.clone(),
        name: key.repo.clone(),
    }
}

/// A space within a line.
fn space(c: char) -> bool {
    c.is_whitespace() && c != '\n'
}

/// The name `text` ends with, a repository's with `dots`, or an owner's: empty where there is none.
fn name_at_end(text: &str, dots: bool) -> &str {
    let len = text.bytes().rev().take_while(|&b| name_byte(b, dots)).count();
    &text[text.len() - len..]
}

/// `text` without what may stand between a repository's name and its number at its end ([`BETWEEN`]).
fn without_between(mut text: &str) -> &str {
    loop {
        text = text.trim_end_matches(|c: char| {
            space(c) || crate::not_shown!(matches!(c, 'の' | '（' | '(' | '「' | '『' | '【' | '['))
        });
        let before = BETWEEN.iter().find_map(|between| {
            let at = text.len().checked_sub(between.len())?;
            let word = text.get(at..)?.eq_ignore_ascii_case(between) && name_at_end(&text[..at], true).is_empty();
            word.then(|| &text[..at])
        });
        match before {
            Some(before) => text = before,
            None => return text,
        }
    }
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

/// Resolution state of bare `#number` references for one message (`github.refs.resolve`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedState {
    Asked(String),
    Resolved(Overrides),
    Failed,
}

/// Per-session cache of `github.refs.resolve` results keyed by message key.
#[derive(Debug, Clone, Default)]
pub struct ResolveCache {
    kept: HashMap<String, ResolvedState>,
}

impl ResolveCache {
    pub fn state(&self, message_key: &str) -> Option<&ResolvedState> {
        self.kept.get(message_key)
    }

    pub fn overrides(&self, message_key: &str) -> Option<&Overrides> {
        match self.kept.get(message_key) {
            Some(ResolvedState::Resolved(map)) => Some(map),
            _ => None,
        }
    }

    pub fn needs_ask(&self, message_key: &str) -> bool {
        !self.kept.contains_key(message_key)
    }

    pub fn in_flight_count(&self) -> usize {
        self.kept
            .values()
            .filter(|v| matches!(v, ResolvedState::Asked(_)))
            .count()
    }

    pub fn asked(&mut self, message_key: String, request_id: String) {
        self.kept.insert(message_key, ResolvedState::Asked(request_id));
    }

    pub fn answered(&mut self, request_id: &str, result: &CommandResult) -> bool {
        let Some(key) = self
            .kept
            .iter()
            .find_map(|(k, v)| matches!(v, ResolvedState::Asked(r) if r == request_id).then(|| k.clone()))
        else {
            return false;
        };
        let next = match result.resolved_github_refs.as_deref().filter(|_| result.ok) {
            Some(list) => {
                let mut map = Overrides::with_capacity(list.len());
                for item in list {
                    map.insert(
                        item.number,
                        item.repo.as_ref().map(|r| Home {
                            owner: r.owner.clone(),
                            name: r.repo.clone(),
                        }),
                    );
                }
                ResolvedState::Resolved(map)
            }
            None => ResolvedState::Failed,
        };
        self.kept.insert(key, next);
        true
    }

    /// Drops in-flight requests on disconnect so reconnect retries them while keeping resolved entries.
    pub fn connection_lost(&mut self) {
        self.kept.retain(|_, v| !matches!(v, ResolvedState::Asked(_)));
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
            Self::IssueOpen | Self::PrOpen => i18n::text("app-ref-open"),
            Self::IssueDone => i18n::text("app-ref-done"),
            Self::IssueNotPlanned => i18n::text("app-ref-not-planned"),
            Self::PrMerged => i18n::text("app-ref-merged"),
            Self::PrClosed => i18n::text("app-ref-closed"),
            Self::PrDraft => i18n::text("app-ref-draft"),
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

/// The ISO 8601 time `iso` as its month, day and time of day `offset` seconds east of UTC: 「12月20日 17:22」, "Dec 20,
/// 17:22".
pub fn day(iso: &str, offset: i64) -> Option<String> {
    let at = crate::usage::parse_iso(iso)?;
    let (day, of_day) = day_and_second(at, offset);
    let (_, month, day) = civil_from_days(day);
    let time = format!("{}:{:02}", of_day / 3600, of_day / 60 % 60);
    Some(i18n::text_with(
        "time-date-time",
        [("date", dates::month_day(month, day).into()), ("time", time.into())],
    ))
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The GitHub repositories that the working servers' `gh` can clone, for the clone palette, as gasho-web's `lib/cloneable.ts` keeps them: read from each working server when the palette opens
//! (`repo.cloneable`) and kept while Gasho is connected; read again when it opens a minute later, so that a repository
//! made meanwhile is there the next time.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::i18n;
use crate::palette::fold;
use crate::state::CloneableRepo;

/// How long a list read is used without reading it again (`FRESH_MS`).
pub const FRESH: Duration = Duration::from_secs(60);

/// What is known of one working server's repositories.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CloneableList {
    /// Absent until first read.
    pub list: Option<Vec<CloneableRepo>>,
    /// Why the last read failed (the list, if any, is from before).
    pub error: Option<String>,
    /// The `requestId` of the read waited for.
    pub loading: Option<String>,
    /// When it was last read.
    pub at: Option<Instant>,
}

/// What the palette shows: the repositories of every working server, each once, and whether any is still read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CloneableRepos {
    pub repos: Vec<CloneableRepo>,
    /// No list yet, and one is being read.
    pub loading: bool,
    /// No list, and none is being read: why the first one failed.
    pub error: Option<String>,
}

/// The lists of the working servers, by id.
#[derive(Debug, Clone, Default)]
pub struct Cloneable {
    kept: HashMap<String, CloneableList>,
}

impl Cloneable {
    /// Whether the repositories of `machine` are to be read: not while they are read, nor within the minute of a read
    /// that did not fail (`loadCloneable`).
    pub fn wants(&self, machine: &str, now: Instant) -> bool {
        match self.kept.get(machine) {
            Some(kept) if kept.loading.is_some() => false,
            Some(CloneableList {
                list: Some(_),
                error: None,
                at: Some(at),
                ..
            }) => now.saturating_duration_since(*at) >= FRESH,
            _ => true,
        }
    }

    /// The read of `machine`'s repositories was sent as `request_id`: what was read before stays meanwhile.
    pub fn sent(&mut self, machine: &str, request_id: String) {
        self.kept.entry(machine.to_owned()).or_default().loading = Some(request_id);
    }

    /// The answer to a read: whether it was one. Failed, the list read before stays, with why.
    pub fn answered(&mut self, request_id: &str, result: Result<Vec<CloneableRepo>, String>, now: Instant) -> bool {
        let Some(kept) = self
            .kept
            .values_mut()
            .find(|k| k.loading.as_deref() == Some(request_id))
        else {
            return false;
        };
        kept.loading = None;
        kept.at = Some(now);
        match result {
            Ok(list) => {
                kept.list = Some(list);
                kept.error = None;
            }
            Err(error) => kept.error = Some(error),
        }
        true
    }

    /// The connection to gasho-hub was lost: no answer comes to the reads sent, which fail.
    pub fn connection_lost(&mut self, now: Instant) {
        for kept in self.kept.values_mut() {
            if kept.loading.take().is_some() {
                kept.at = Some(now);
                kept.error = Some(i18n::text("common-server-connection-lost").into());
            }
        }
    }

    /// The lists of `machines` as one ([`merge`]).
    pub fn repos(&self, machines: &[&str]) -> CloneableRepos {
        let none = CloneableList::default();
        merge(
            &machines
                .iter()
                .map(|m| self.kept.get(*m).unwrap_or(&none))
                .collect::<Vec<_>>(),
        )
    }
}

/// The lists of several working servers as one: in the order of the working servers, a repository that two of them
/// list (the same GitHub account, or two that can read it) once, where it is first (`mergeCloneable`).
pub fn merge(lists: &[&CloneableList]) -> CloneableRepos {
    let mut seen = std::collections::HashSet::new();
    let repos = lists
        .iter()
        .flat_map(|l| l.list.iter().flatten())
        .filter(|r| seen.insert(format!("{}/{}", r.owner, r.name).to_lowercase()))
        .cloned()
        .collect();
    let listed = lists.iter().any(|l| l.list.is_some());
    let loading = lists.iter().any(|l| l.loading.is_some());
    CloneableRepos {
        repos,
        loading: !listed && loading,
        error: if listed || loading {
            None
        } else {
            lists.iter().find_map(|l| l.error.clone())
        },
    }
}

/// The repositories whose owner/name has what is typed (a GitHub URL's, too): the palette offers a listed repository in
/// place of the one typed, so a URL of one must find it (`matchingRepos`). Full-width letters and digits match their
/// ASCII ones.
pub fn matching_repos<'a>(repos: &'a [CloneableRepo], typed: &str) -> Vec<&'a CloneableRepo> {
    let folded = fold(typed.trim());
    let mut q = folded.as_str();
    for prefix in [
        "https://github.com/",
        "github.com/",
        "ssh://git@github.com:",
        "ssh://git@github.com/",
        "git@github.com:",
        "git@github.com/",
    ] {
        if let Some(rest) = q.strip_prefix(prefix) {
            q = rest;
            break;
        }
    }
    let q = q.strip_suffix('/').unwrap_or(q);
    let q = q.strip_suffix(".git").unwrap_or(q);
    repos
        .iter()
        .filter(|r| q.is_empty() || fold(&format!("{}/{}", r.owner, r.name)).contains(q))
        .collect()
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The folders of the launcher and the clone dialog, as gasho-web's `lib/folders.ts` decides them: the names a new
//! folder or a clone may have, where a clone goes, and the folders offered to start a session in.

use std::borrow::Cow;

use crate::i18n;

/// Why `name` cannot be the name of a new folder, or `None`. A name, not a path: one folder at a time.
pub fn folder_name_problem(name: &str) -> Option<Cow<'static, str>> {
    let problem = if name.is_empty() {
        "clone-folder-name-empty"
    } else if name != name.trim() {
        "clone-folder-name-spaces"
    } else if name == "." || name == ".." {
        "clone-folder-name-reserved"
    } else if name.contains('/') {
        "clone-folder-name-slash"
    } else if name.chars().any(char::is_control) {
        "clone-folder-name-control"
    } else if name.starts_with('-') {
        "clone-folder-name-dash"
    } else if name.len() > 255 {
        "clone-folder-name-long"
    } else {
        return None;
    };
    Some(i18n::text(problem))
}

fn segment(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

fn host(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
}

/// "name", "owner/name", "host/owner/name", an https URL, or an SSH address: what `gh repo clone` is given.
fn repo_form(repo: &str) -> bool {
    let parts: Vec<&str> = repo.split('/').collect();
    if (1..=3).contains(&parts.len()) && parts.iter().all(|p| segment(p)) {
        return true;
    }
    if let Some(rest) = repo.strip_prefix("https://") {
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        let parts: Vec<&str> = rest.split('/').collect();
        let (server, port) = parts[0].split_once(':').unwrap_or((parts[0], "0"));
        return parts.len() == 3
            && host(server)
            && !port.is_empty()
            && port.bytes().all(|b| b.is_ascii_digit())
            && segment(parts[1])
            && segment(parts[2]);
    }
    let ssh = repo.strip_prefix("ssh://").unwrap_or(repo);
    let Some(rest) = ssh.strip_prefix("git@") else {
        return false;
    };
    let Some(at) = rest.find([':', '/']) else {
        return false;
    };
    let parts: Vec<&str> = rest[at + 1..].split('/').collect();
    host(&rest[..at]) && parts.len() == 2 && segment(parts[0]) && segment(parts[1])
}

/// Why `repo` cannot be cloned with `gh repo clone`, or `None`.
pub fn repo_problem(repo: &str) -> Option<Cow<'static, str>> {
    if repo.trim().is_empty() {
        return Some(i18n::text("clone-repo-empty"));
    }
    if repo.len() > 300 {
        return Some(i18n::text("clone-repo-long"));
    }
    if repo.starts_with('-') || !repo_form(repo) || repo.split(['/', ':']).any(|p| p == "." || p == "..") {
        return Some(i18n::text("clone-repo-form"));
    }
    None
}

/// The folder a clone of `repo` goes into unless another name is given: the repository's name, without ".git".
pub fn repo_folder_name(repo: &str) -> Option<String> {
    let last = repo.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or("");
    let name = match last.len().checked_sub(4) {
        Some(at) if last.is_char_boundary(at) && last[at..].eq_ignore_ascii_case(".git") => &last[..at],
        _ => last,
    };
    (folder_name_problem(name).is_none()).then(|| name.to_owned())
}

/// The folder `name` inside the folder `parent`.
pub fn child_path(parent: &str, name: &str) -> String {
    format!("{}/{name}", parent.trim_end_matches('/'))
}

/// Why `repo` cannot be cloned into the folder `name` (empty: the repository's name) inside `parent`, or `None`.
pub fn clone_problem(parent: &str, repo: &str, name: &str) -> Option<Cow<'static, str>> {
    if let Some(problem) = repo_problem(repo) {
        return Some(problem);
    }
    if parent.is_empty() {
        return Some(i18n::text("clone-parent-empty"));
    }
    if !parent.starts_with('/') {
        return Some(i18n::text("clone-parent-not-absolute"));
    }
    if !name.is_empty() {
        return folder_name_problem(name);
    }
    match repo_folder_name(repo) {
        Some(_) => None,
        None => Some(i18n::text("clone-folder-name-empty")),
    }
}

/// Where a clone of `repo` goes, as far as it is known yet; `None` until `parent` is an absolute path.
pub fn clone_path(parent: &str, repo: &str, name: &str) -> Option<String> {
    let name = match name {
        "" => repo_folder_name(repo).unwrap_or_else(|| "…".into()),
        name => name.to_owned(),
    };
    parent.starts_with('/').then(|| child_path(parent, &name))
}

/// The folder that holds `dir`, or `None` for "/" and the folders right under it.
fn parent_of(dir: &str) -> Option<String> {
    let parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    (parts.len() >= 2).then(|| format!("/{}", parts[..parts.len() - 1].join("/")))
}

/// The folders offered to start a session in: those Claude Code trusts, the folders that hold them (where a new folder
/// or a clone can go), unless that is only two levels down (a home folder), and those `made` here; sorted.
pub fn folder_choices(trusted: &[String], made: &[String], with_holders: bool) -> Vec<String> {
    let holders = trusted
        .iter()
        .filter(|_| with_holders)
        .filter_map(|dir| parent_of(dir))
        .filter(|p| p.split('/').filter(|s| !s.is_empty()).count() >= 3);
    let mut all: Vec<String> = trusted
        .iter()
        .cloned()
        .chain(holders)
        .chain(made.iter().cloned())
        .collect();
    all.sort();
    all.dedup();
    all
}

/// Whether gasho-daemon's version is at least `major.minor` (it makes folders and clones from 0.10.0 on).
pub fn daemon_at_least(version: Option<&str>, major: u64, minor: u64) -> bool {
    let Some(version) = version else {
        return false;
    };
    let mut parts = version.split(['.', '-', '+']).map(|p| p.parse::<u64>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(a), Some(b)) => (a, b) >= (major, minor),
        _ => false,
    }
}

/// A repository to clone: what `gh repo clone` is given, how the clone palette names it, and the folder it goes into by
/// default (gasho-web's `PickedRepo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedRepo {
    pub spec: String,
    pub label: String,
    pub folder: Option<String>,
}

/// The repository typed into the clone palette, as it is cloned: "owner/name" or a URL (not a bare name, which is typed
/// while the list is narrowed), named "owner/name" when it is a GitHub one; `None` when gh would not take it
/// (gasho-web's `typedRepo`).
pub fn typed_repo(text: &str) -> Option<PickedRepo> {
    let spec = text.trim();
    if !spec.contains(['/', ':']) || repo_problem(spec).is_some() {
        return None;
    }
    let label = github_owner_name(spec).unwrap_or_else(|| spec.to_owned());
    Some(PickedRepo {
        spec: spec.to_owned(),
        label,
        folder: repo_folder_name(spec),
    })
}

/// "owner/name" of a GitHub repository given as "owner/name", its https URL (with or without "https://") or its SSH
/// address, without a ".git" or a "/" at its end.
fn github_owner_name(spec: &str) -> Option<String> {
    let rest = [
        "https://github.com/",
        "github.com/",
        "ssh://git@github.com:",
        "ssh://git@github.com/",
    ]
    .iter()
    .chain(&["git@github.com:", "git@github.com/"])
    .find_map(|prefix| spec.strip_prefix(prefix))
    .unwrap_or(spec);
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let (owner, name) = rest.split_once('/')?;
    let name = name.strip_suffix(".git").filter(|n| !n.is_empty()).unwrap_or(name);
    (segment(owner) && segment(name)).then(|| format!("{owner}/{name}"))
}

/// Why a folder is offered to clone into ([`place_choices`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceWhy {
    /// It holds `count` registered repositories.
    Repos,
    /// It holds `count` folders Claude Code trusts.
    Holder,
    /// Claude Code trusts it.
    Trusted,
}

/// A folder offered to clone into, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceChoice {
    pub path: String,
    pub why: PlaceWhy,
    pub count: usize,
}

/// A folder with a hidden one on its path (a cache, a tool's own folder): offered after the others.
fn hidden(path: &str) -> bool {
    path.split('/').any(|p| p.starts_with('.'))
}

/// The folders of a working server offered to clone into: first those that hold its registered repositories (the most
/// first), then the folders Claude Code trusts and those that hold them (as [`folder_choices`]), each once; a folder
/// inside a hidden one comes last, so that a temporary folder is not the first offered (gasho-web's `placeChoices`).
pub fn place_choices(trusted: &[String], repos: &[&str]) -> Vec<PlaceChoice> {
    let by_name = |a: &PlaceChoice, b: &PlaceChoice| hidden(&a.path).cmp(&hidden(&b.path)).then(a.path.cmp(&b.path));
    let tally = |paths: Vec<String>| {
        let mut counted: Vec<(String, usize)> = Vec::new();
        for path in paths {
            match counted.iter_mut().find(|(p, _)| *p == path) {
                Some((_, n)) => *n += 1,
                None => counted.push((path, 1)),
            }
        }
        counted
    };
    let mut holding: Vec<PlaceChoice> = tally(repos.iter().filter_map(|r| parent_of(r)).collect())
        .into_iter()
        .map(|(path, count)| PlaceChoice {
            path,
            why: PlaceWhy::Repos,
            count,
        })
        .collect();
    holding.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| by_name(a, b)));
    let holders = tally(trusted.iter().filter_map(|dir| parent_of(dir)).collect());
    let mut rest: Vec<PlaceChoice> = folder_choices(trusted, &[], true)
        .into_iter()
        .filter(|path| !holding.iter().any(|c| c.path == *path))
        .map(|path| {
            if trusted.contains(&path) {
                PlaceChoice {
                    path,
                    why: PlaceWhy::Trusted,
                    count: 0,
                }
            } else {
                let count = holders.iter().find(|(p, _)| *p == path).map_or(0, |(_, n)| *n);
                PlaceChoice {
                    path,
                    why: PlaceWhy::Holder,
                    count,
                }
            }
        })
        .collect();
    rest.sort_by(by_name);
    holding.extend(rest);
    holding
}

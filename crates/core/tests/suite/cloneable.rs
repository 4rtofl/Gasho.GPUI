// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::{Duration, Instant};

use gasho_gpui_core::cloneable::{Cloneable, CloneableList, CloneableRepos, FRESH, matching_repos, merge};
use gasho_gpui_core::state::{CloneableRepo, CommandResult, result_lost};

fn repo(owner: &str, name: &str) -> CloneableRepo {
    CloneableRepo {
        owner: owner.into(),
        name: name.into(),
        description: None,
        language: None,
    }
}

// gasho-web's `loadCloneable`: read as the palette opens, not again while it is read nor within the minute.
#[test]
fn the_repositories_are_read_again_only_a_minute_after() {
    assert_eq!(FRESH, Duration::from_secs(60));
    let now = Instant::now();
    let mut kept = Cloneable::default();
    assert!(kept.wants("m1", now));
    kept.sent("m1", "r1".into());
    assert!(!kept.wants("m1", now), "not while it is read");
    assert!(kept.repos(&["m1"]).loading);
    assert!(!kept.answered("other", Ok(vec![]), now));
    assert!(kept.answered("r1", Ok(vec![repo("me", "web")]), now));
    assert!(!kept.wants("m1", now + Duration::from_secs(59)));
    assert!(kept.wants("m1", now + Duration::from_secs(60)));

    // Failed, it is read again the next time; the list read before stays meanwhile.
    kept.sent("m1", "r2".into());
    assert!(kept.answered("r2", Err("gh がありません".into()), now));
    assert!(kept.wants("m1", now));
    assert_eq!(
        kept.repos(&["m1"]),
        CloneableRepos {
            repos: vec![repo("me", "web")],
            loading: false,
            error: None
        }
    );

    // Lost, what was sent fails.
    kept.sent("m2", "r3".into());
    kept.connection_lost(now);
    assert!(kept.wants("m2", now));
    assert_eq!(kept.repos(&["m2"]).error.as_deref(), Some(&*result_lost()));
}

// gasho-web's `mergeCloneable`.
#[test]
fn the_lists_are_one_each_repository_once() {
    let list = |repos: Vec<CloneableRepo>| CloneableList {
        list: Some(repos),
        ..CloneableList::default()
    };
    let a = list(vec![repo("me", "web"), repo("org", "hub")]);
    let b = list(vec![repo("ME", "Web"), repo("me", "daemon")]);
    let merged = merge(&[&a, &b]);
    assert_eq!(
        merged.repos,
        [repo("me", "web"), repo("org", "hub"), repo("me", "daemon")]
    );
    assert!(!merged.loading && merged.error.is_none());

    let loading = CloneableList {
        loading: Some("r".into()),
        ..CloneableList::default()
    };
    let failed = CloneableList {
        error: Some("no gh".into()),
        ..CloneableList::default()
    };
    assert!(merge(&[&loading, &failed]).loading);
    assert_eq!(merge(&[&loading, &failed]).error, None);
    assert_eq!(merge(&[&failed]).error.as_deref(), Some("no gh"));
    // A list read shows, while another is read or failed.
    assert_eq!(merge(&[&loading, &a]).repos.len(), 2);
    assert!(!merge(&[&loading, &a]).loading);
    assert_eq!(merge(&[&failed, &a]).error, None);
}

// gasho-web's `matchingRepos`: owner/name has what is typed, a GitHub URL's too, full-width as ASCII.
#[test]
fn the_list_is_narrowed_to_what_is_typed() {
    let repos = [repo("me", "gasho-web"), repo("org", "Hub"), repo("me", "notes")];
    let found = |typed: &str| {
        matching_repos(&repos, typed)
            .into_iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(found(""), ["gasho-web", "Hub", "notes"]);
    assert_eq!(found("hub"), ["Hub"]);
    assert_eq!(found("ｍｅ/"), ["gasho-web", "notes"]);
    assert_eq!(found("https://github.com/me/notes.git"), ["notes"]);
    assert_eq!(found("git@github.com:org/hub"), ["Hub"]);
    assert!(found("zzz").is_empty());
}

#[test]
fn the_answer_carries_the_repositories() {
    let result: CommandResult = serde_json::from_str(
        r#"{"ok":true,"cloneable":[{"owner":"me","name":"web","description":"","language":"Rust"},{"owner":"o","name":"n"}]}"#,
    )
    .unwrap();
    assert_eq!(
        result.cloneable.unwrap(),
        [
            CloneableRepo {
                language: Some("Rust".into()),
                ..repo("me", "web")
            },
            repo("o", "n")
        ]
    );
}

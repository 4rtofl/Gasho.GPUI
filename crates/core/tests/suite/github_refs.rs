// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers of GitHub's issues and pull requests in a reply, of which repository each is (4rtofl/Gasho.Epic#1775),
//! and what their cards say (4rtofl/Gasho.Epic#1156).

use gasho_gpui_core::github_refs::{
    Block, Card, Home, ItemCard, Kept, Look, MAX_REFS, MAX_RESOLVE_TEXT_CHARS, Overrides, Paragraph, Reading, RefCache,
    ResolveCache, ResolvedState, bare_numbers, blocks, card, cards_for, clip_resolve_text, context_before, day,
    entry_key, find, of_url, resolves_for, url_of,
};
use gasho_gpui_core::markdown::{self, Html};
use gasho_gpui_core::state::{
    ClientToHub, CommandResult, GitHubRefContextRole, GitHubRefContextTurn, GitHubRefItem, GitHubRefKey, GitHubRefRepo,
    GitHubRefsError, Machines, TranscriptBlock, TranscriptEntry, TranscriptRole,
};
use serde_json::{Value, json};

/// Japan's offset from UTC, in which the cards' times are tested.
const JST: i64 = 9 * 3600;

fn key(owner: &str, repo: &str, number: u64) -> GitHubRefKey {
    GitHubRefKey {
        owner: owner.into(),
        repo: repo.into(),
        number,
    }
}

fn home() -> Home {
    Home {
        owner: "4rtofl".into(),
        name: "Gasho.Epic".into(),
    }
}

/// What `text` finds where no repository but the session's is known, each as it is written and what it names.
fn found(text: &str, home: Option<&Home>) -> Vec<(String, String)> {
    let reading = Reading {
        home: home.cloned(),
        repos: vec![],
    };
    found_as(text, &reading)
}

/// What `text` finds as `reading` reads it, each as it is written and what it names.
fn found_as(text: &str, reading: &Reading) -> Vec<(String, String)> {
    find(text, reading)
        .into_iter()
        .map(|f| {
            (
                text[f.range].to_owned(),
                format!("{}/{}#{}", f.key.owner, f.key.repo, f.key.number),
            )
        })
        .collect()
}

/// A session of 4rtofl/Gasho.Epic, on a working server that knows `repos` (`owner/name`) too.
fn knowing(repos: &[&str]) -> Reading {
    Reading {
        home: Some(home()),
        repos: repos
            .iter()
            .map(|repo| {
                let (owner, name) = repo.split_once('/').expect("owner/name");
                Home {
                    owner: owner.into(),
                    name: name.into(),
                }
            })
            .collect(),
    }
}

fn pair(written: &str, named: &str) -> (String, String) {
    (written.to_owned(), named.to_owned())
}

// The five ways of writing a number (4rtofl/Gasho.Epic#1156 の「やりたいこと」の 1): `#123`, `Gasho.Web#123`,
// `owner/repo#123` and GitHub's address of an issue or a pull request in the text; the fifth, a Markdown link to that
// address, is read by its address (`of_url`).
#[test]
fn the_numbers_are_found_in_the_ways_they_are_written() {
    let home = home();
    assert_eq!(
        found(
            "#1122 と Gasho.Web#377 と 4rtofl/Gasho.Epic#1117 と https://github.com/4rtofl/Gasho.GPUI/pull/581 と https://github.com/4rtofl/Gasho.Epic/issues/1143",
            Some(&home)
        ),
        [
            pair("#1122", "4rtofl/Gasho.Epic#1122"),
            pair("Gasho.Web#377", "4rtofl/Gasho.Web#377"),
            pair("4rtofl/Gasho.Epic#1117", "4rtofl/Gasho.Epic#1117"),
            pair("https://github.com/4rtofl/Gasho.GPUI/pull/581", "4rtofl/Gasho.GPUI#581"),
            pair(
                "https://github.com/4rtofl/Gasho.Epic/issues/1143",
                "4rtofl/Gasho.Epic#1143"
            ),
        ]
    );
    // In Japanese and between brackets, as the replies write them.
    assert_eq!(
        found("PR（#1128）は閉じました。Gasho.GPUI#595、#596。", Some(&home)),
        [
            pair("#1128", "4rtofl/Gasho.Epic#1128"),
            pair("Gasho.GPUI#595", "4rtofl/Gasho.GPUI#595"),
            pair("#596", "4rtofl/Gasho.GPUI#596"),
        ]
    );
    assert_eq!(
        of_url("https://github.com/4rtofl/Gasho.GPUI/pull/596"),
        Some(key("4rtofl", "Gasho.GPUI", 596))
    );
    assert_eq!(
        of_url("https://github.com/4rtofl/Gasho.Epic/issues/1117"),
        Some(key("4rtofl", "Gasho.Epic", 1117))
    );
}

// What only looks like a number is not one: a word or a path right before `#`, a heading's anchor, a color, a word right
// after the digits, a repository of others named without its owner, and the other pages of GitHub.
#[test]
fn what_only_looks_like_a_number_is_not_one() {
    let home = home();
    for text in [
        "abc#123",
        "path/to/x#12",
        "a/b/c#1",
        "##12",
        "#12abc",
        "#12_3",
        "file.rs#L10",
        "#0",
        "foo#12",
        "Web#377",
        "Gasho.Web.x#3",
        "https://github.com/4rtofl/Gasho.GPUI/pull/581/files",
        "https://github.com/4rtofl/Gasho.GPUI/commit/60953e9",
        "https://example.com/4rtofl/Gasho.GPUI/pull/581",
        "page#top",
    ] {
        assert!(found(text, Some(&home)).is_empty(), "{text}");
    }
    for url in [
        "https://github.com/4rtofl/Gasho.GPUI/pull/581/files",
        "https://github.com/4rtofl/Gasho.GPUI/pull/581#issuecomment-1",
        "https://github.com/4rtofl/Gasho.GPUI",
        "https://github.com/4rtofl/Gasho.GPUI/pull/0",
        "http://github.com/4rtofl/Gasho.GPUI/pull/581",
        "https://example.com/4rtofl/Gasho.GPUI/pull/581",
        "./notes.md",
    ] {
        assert_eq!(of_url(url), None, "{url}");
    }
}

// `#123` is the session's repository's (`SessionInfo.github`), and `Gasho.X#123` of its owner: without a repository,
// neither is read. `owner/repo#123` and the addresses name their own.
#[test]
fn a_bare_number_is_the_session_s_repository_s_and_none_without_one() {
    let home = home();
    assert_eq!(found("#12", Some(&home)), [pair("#12", "4rtofl/Gasho.Epic#12")]);
    assert_eq!(
        found("Gasho.Hub#325", Some(&home)),
        [pair("Gasho.Hub#325", "4rtofl/Gasho.Hub#325")]
    );
    assert!(found("#12 と Gasho.Hub#325", None).is_empty());
    assert_eq!(
        found("rust-lang/rust#1 と https://github.com/rust-lang/rust/issues/2", None),
        [
            pair("rust-lang/rust#1", "rust-lang/rust#1"),
            pair("https://github.com/rust-lang/rust/issues/2", "rust-lang/rust#2"),
        ]
    );
    // Clicked, a number opens its issue, which GitHub sends on to the pull request of that number.
    assert_eq!(
        url_of(&key("4rtofl", "Gasho.Epic", 12)),
        "https://github.com/4rtofl/Gasho.Epic/issues/12"
    );
}

fn machines(sessions: Value, can_read: bool) -> Machines {
    let mut machines = Machines::default();
    machines.apply(
        serde_json::from_value(json!({
            "type": "snapshot",
            "machines": [{
                "id": "m1", "name": "desk", "connected": true, "lastSeen": 1700000000000.0_f64,
                "canReadGitHubRefs": can_read,
                "sessions": sessions,
            }],
        }))
        .unwrap(),
    );
    machines
}

fn session(github: Value) -> Value {
    json!([{
        "sessionId": "s1", "cwd": "/work/Gasho.Epic", "status": "idle", "lastActivityAt": 1700000000000.0_f64,
        "github": github,
    }])
}

// The trial feature `github-ref-cards`, Gasho Canary's (a gasho-daemon that reads GitHub, `canReadGitHubRefs`): in
// Gasho, or with an older gasho-daemon, the numbers are not read (`#123` stays text, an address the link it was).
#[test]
fn the_numbers_are_read_only_in_gasho_canary_with_a_gasho_daemon_that_reads_github() {
    let repo = json!({"owner": "4rtofl", "name": "Gasho.Epic", "url": "https://github.com/4rtofl/Gasho.Epic"});
    let read = |reading: Reading| cfg!(feature = "canary").then_some(reading);
    assert_eq!(
        cards_for(&machines(session(repo.clone()), true), "m1", "s1"),
        read(Reading {
            home: Some(home()),
            repos: vec![]
        })
    );
    // Without a repository, only those that name theirs.
    assert_eq!(
        cards_for(&machines(session(Value::Null), true), "m1", "s1"),
        read(Reading::default())
    );
    assert_eq!(cards_for(&machines(session(repo.clone()), false), "m1", "s1"), None);
    assert_eq!(cards_for(&machines(session(repo), true), "m1", "s2"), None);
}

// 4rtofl/Gasho.Epic#1775 の「再現の手順」: in a session of 4rtofl/Gasho.Epic, on a working server where 4rtofl/Gasho.Hub
// is registered, a reply says 「Hub の PR #73 を見ました」.
#[test]
fn a_number_after_a_registered_repository_s_name_is_that_repository_s() {
    let github =
        |name: &str| json!({"owner": "4rtofl", "name": name, "url": format!("https://github.com/4rtofl/{name}")});
    let mut machines = Machines::default();
    machines.apply(
        serde_json::from_value(json!({
            "type": "snapshot",
            "machines": [{
                "id": "m1", "name": "desk", "connected": true, "lastSeen": 1700000000000.0_f64,
                "canReadGitHubRefs": true,
                "repos": [
                    {"path": "/work/Gasho.Epic", "github": github("Gasho.Epic")},
                    {"path": "/work/Gasho.Hub", "github": github("Gasho.Hub")},
                    {"path": "/work/notes"},
                ],
                "sessions": [{
                    "sessionId": "s1", "cwd": "/work/Gasho.Epic", "status": "idle",
                    "lastActivityAt": 1700000000000.0_f64,
                    "github": github("Gasho.Epic"),
                    "repos": [
                        {"path": "/work/Gasho.Hub", "branch": "main", "github": github("Gasho.Hub")},
                        {"path": "/work/Gasho.Web", "branch": "main", "github": github("Gasho.Web")},
                    ],
                }],
            }],
        }))
        .unwrap(),
    );
    let (machine, session) = machines.session("m1", "s1").expect("the session is listed");
    let reading = Reading::of(machine, session);
    assert_eq!(
        found_as("Hub の PR #73 を見ました", &reading),
        [pair("#73", "4rtofl/Gasho.Hub#73")]
    );
    // One the session touches, though it is not registered.
    assert_eq!(
        found_as("Web の PR #377", &reading),
        [pair("#377", "4rtofl/Gasho.Web#377")]
    );
    // The same repository, registered and touched, is one.
    assert_eq!(
        reading,
        knowing(&["4rtofl/Gasho.Hub", "4rtofl/Gasho.Web"]),
        "each repository once, without the session's own"
    );
    if cfg!(feature = "canary") {
        assert_eq!(cards_for(&machines, "m1", "s1"), Some(reading));
    }
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 2.
#[test]
fn a_repository_s_name_is_read_in_the_ways_it_is_written_before_a_number() {
    let reading = knowing(&["4rtofl/Gasho.Hub", "4rtofl/Gasho.Web"]);
    for (text, written) in [
        ("Gasho.Hub の #73", "#73"),
        ("Hub #73", "#73"),
        ("Hub#73", "Hub#73"),
        ("Gasho.Hub#73", "Gasho.Hub#73"),
        ("hub の #73", "#73"),
        ("Hub の PR #73", "#73"),
        ("Hub の PR（#73）", "#73"),
        ("Hub（PR #73）", "#73"),
        ("Hub の Pull request #73", "#73"),
        ("Hub の Issue #73", "#73"),
        ("Hub の sub PR #73", "#73"),
        ("Hub の sub-issue #73", "#73"),
        ("Hub の Draft の PR #73", "#73"),
        ("Web ではなく、Hub の #73", "#73"),
        ("4rtofl/Gasho.Hub の PR #73", "#73"),
    ] {
        assert_eq!(
            found_as(text, &reading),
            [pair(written, "4rtofl/Gasho.Hub#73")],
            "{text}"
        );
    }
    // Not over a sentence's end, a line's or another word.
    for text in [
        "Hub。#73",
        "Hub. #73",
        "Hub、#73",
        "Hub\n#73",
        "Hub を見て、#73",
        "GitHub の #73",
        "Hub#1 の #73",
    ] {
        assert_eq!(
            found_as(text, &reading).last(),
            Some(&pair("#73", "4rtofl/Gasho.Epic#73")),
            "{text}"
        );
    }
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 2: `**Hub** の #73`, whose name and number are pieces of their own.
#[test]
fn a_name_in_another_piece_of_the_paragraph_is_read() {
    let reading = knowing(&["4rtofl/Gasho.Hub"]);
    let named = |paragraph: &mut Paragraph, text: &str| -> Vec<(String, String)> {
        (paragraph.text(text).into_iter())
            .map(|f| (text[f.range].to_owned(), format!("{}#{}", f.key.repo, f.key.number)))
            .collect()
    };
    let mut paragraph = Paragraph::new(&reading);
    assert!(named(&mut paragraph, "Hub").is_empty());
    assert_eq!(named(&mut paragraph, " の #73"), [pair("#73", "Gasho.Hub#73")]);
    assert!(named(&mut paragraph, "・").is_empty());
    assert_eq!(named(&mut paragraph, "#74"), [pair("#74", "Gasho.Hub#74")]);
    // The name in inline code, which has no numbers of its own.
    let mut paragraph = Paragraph::new(&reading);
    paragraph.skip("Hub");
    assert_eq!(named(&mut paragraph, " の #73"), [pair("#73", "Gasho.Hub#73")]);
    // After a link to a number, the numbers after it are of its repository too.
    let mut paragraph = Paragraph::new(&reading);
    paragraph.skip("#73");
    paragraph.linked(&key("rust-lang", "rust", 73));
    assert_eq!(named(&mut paragraph, "、#74"), [pair("#74", "rust#74")]);
    // A plain word right before the piece leaves it as it was.
    let mut paragraph = Paragraph::new(&reading);
    paragraph.skip("Bug");
    assert_eq!(named(&mut paragraph, "#73"), [pair("#73", "Gasho.Epic#73")]);
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 3.
#[test]
fn an_owner_and_a_repository_are_read_though_not_known() {
    let reading = knowing(&["4rtofl/Gasho.Hub"]);
    for text in ["rust-lang/rust の #1", "rust-lang/rust の PR #1", "rust-lang/rust #1"] {
        assert_eq!(found_as(text, &reading), [pair("#1", "rust-lang/rust#1")], "{text}");
        assert_eq!(
            found_as(text, &Reading::default()),
            [pair("#1", "rust-lang/rust#1")],
            "{text}, in a session without a repository"
        );
    }
    // A branch's name and a file's path only look like one.
    for text in [
        "feat/integrated-browser（#1）",
        "fix/905-ref-repo-names（PR #1）",
        "origin/main（#1）",
        "docs/screens.md（#1）",
        "scripts/coverage.ts の #1",
        "crates/core（#1）",
        "a/b/c の #1",
        "/work/Gasho.Hub の #1",
        "CI/CD の #1",
        "Issue/PR #1",
    ] {
        assert_eq!(found_as(text, &reading), [pair("#1", "4rtofl/Gasho.Epic#1")], "{text}");
    }
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 4.
#[test]
fn a_number_after_a_name_of_two_repositories_is_no_link() {
    let reading = knowing(&[
        "4rtofl/Gasho.Hub",
        "example/Other.Hub",
        "example/Gasho.Web",
        "4rtofl/Gasho.Web",
    ]);
    for text in [
        "Hub の PR #73",
        "Hub #73",
        "Hub#73",
        "Hub の #73・#74",
        "Hub#73、#74",
        "Gasho.Web の #377",
        // A repository's name by its form, but of none known.
        "Gasho.Mobile の #5",
    ] {
        assert!(found_as(text, &reading).is_empty(), "{text}");
    }
    // Its whole name, or its owner's too, tells which.
    assert_eq!(
        found_as("Gasho.Hub の #73 と example/Gasho.Web の #377", &reading),
        [
            pair("#73", "4rtofl/Gasho.Hub#73"),
            pair("#377", "example/Gasho.Web#377")
        ]
    );
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 5.
#[test]
fn the_numbers_of_a_row_are_of_its_first_one_s_repository() {
    let reading = knowing(&["4rtofl/Gasho.Hub", "4rtofl/Gasho.GPUI"]);
    assert_eq!(
        found_as("Hub の #73・#74", &reading),
        [pair("#73", "4rtofl/Gasho.Hub#73"), pair("#74", "4rtofl/Gasho.Hub#74")]
    );
    assert_eq!(
        found_as("Gasho.GPUI#595、#596", &reading),
        [
            pair("Gasho.GPUI#595", "4rtofl/Gasho.GPUI#595"),
            pair("#596", "4rtofl/Gasho.GPUI#596")
        ]
    );
    assert_eq!(
        found_as("Hub の PR #73, #74、 #75〜#77", &reading),
        [73, 74, 75, 77].map(|n| pair(&format!("#{n}"), &format!("4rtofl/Gasho.Hub#{n}")))
    );
    // Another name starts a row of its own, and a word between two numbers ends the row.
    assert_eq!(
        found_as("Hub の #73、GPUI の #595・#596 と #1122", &reading),
        [
            pair("#73", "4rtofl/Gasho.Hub#73"),
            pair("#595", "4rtofl/Gasho.GPUI#595"),
            pair("#596", "4rtofl/Gasho.GPUI#596"),
            pair("#1122", "4rtofl/Gasho.Epic#1122"),
        ]
    );
}

// 4rtofl/Gasho.GPUI#905 の完了の条件 6.
#[test]
fn a_number_without_a_repository_s_name_stays_the_session_s() {
    let reading = knowing(&["4rtofl/Gasho.Hub", "4rtofl/Gasho.GPUI"]);
    for text in [
        "#1122",
        "PR #1122",
        "Bug #1122",
        "PR（#1122）",
        "Closes #1122",
        "Epic の PR #1122",
        "main の #1122",
        "Node.js の #1122",
        "もの #1122",
        "- #1122",
        "1. #1122",
    ] {
        assert_eq!(
            found_as(text, &reading),
            [pair("#1122", "4rtofl/Gasho.Epic#1122")],
            "{text}"
        );
    }
    assert_eq!(
        found_as("#1122、#1123", &reading),
        [
            pair("#1122", "4rtofl/Gasho.Epic#1122"),
            pair("#1123", "4rtofl/Gasho.Epic#1123")
        ]
    );
}

#[test]
fn the_numbers_are_asked_for_with_github_refs_and_read_from_its_answer() {
    let ask = ClientToHub::GitHubRefs {
        request_id: "r1".into(),
        machine: "m1".into(),
        refs: vec![key("4rtofl", "Gasho.Epic", 1122)],
    };
    assert_eq!(
        serde_json::to_value(&ask).unwrap(),
        json!({"type": "github.refs", "requestId": "r1", "machine": "m1", "refs": [{"owner": "4rtofl", "repo": "Gasho.Epic", "number": 1122}]})
    );
    let result: CommandResult = serde_json::from_value(json!({
        "ok": true,
        "githubRefs": [
            {"owner": "4rtofl", "repo": "Gasho.Epic", "number": 1122, "item": issue()},
            {"owner": "4rtofl", "repo": "Gasho.Epic", "number": 9999, "item": null},
        ],
    }))
    .unwrap();
    let refs = result.github_refs.expect("its numbers");
    assert_eq!(
        refs[0].item.as_ref().map(|i| i.title.as_str()),
        Some("Claude の Ultra のプランのアカウントが、Gasho で「Max」と出る")
    );
    assert_eq!(refs[1].item, None);
    for (said, error) in [
        ("gh-missing", GitHubRefsError::GhMissing),
        ("gh-auth", GitHubRefsError::GhAuth),
        ("rate-limit", GitHubRefsError::RateLimit),
        ("failed", GitHubRefsError::Failed),
        ("something-new", GitHubRefsError::Failed),
    ] {
        let result: CommandResult =
            serde_json::from_value(json!({"ok": false, "error": "…", "githubError": said})).unwrap();
        assert_eq!(result.github_error, Some(error), "{said}");
    }
}

// What a session's screen keeps of the numbers asked for: each asked once, again only once it failed.
#[test]
fn a_number_is_asked_for_once_and_kept_while_the_screen_is_open() {
    let mut cache = RefCache::default();
    let (a, b, c) = (
        key("4rtofl", "Gasho.Epic", 1122),
        key("4rtofl", "Gasho.Epic", 9999),
        key("4rtofl", "Gasho.Web", 377),
    );
    assert_eq!(cache.to_ask(&[a.clone(), b.clone(), a.clone()]), [a.clone(), b.clone()]);
    cache.asked(&[a.clone(), b.clone()], "r1");
    assert_eq!(cache.get(&a), Some(&Kept::Asked("r1".into())));
    assert_eq!(cache.to_ask(&[a.clone(), b.clone(), c.clone()]), vec![c.clone()]);
    let answer: CommandResult = serde_json::from_value(json!({
        "ok": true,
        "githubRefs": [
            {"owner": "4rtofl", "repo": "Gasho.Epic", "number": 1122, "item": issue()},
            {"owner": "4rtofl", "repo": "Gasho.Epic", "number": 9999, "item": null},
        ],
    }))
    .unwrap();
    assert!(!cache.answered("other", &answer));
    assert!(cache.answered("r1", &answer));
    assert!(matches!(cache.get(&a), Some(Kept::Found(_))));
    assert_eq!(cache.get(&b), Some(&Kept::Missing));
    assert_eq!(cache.to_ask(&[a.clone(), b.clone()]), Vec::<GitHubRefKey>::new());

    // Failed, it is asked for again the next time it opens.
    cache.asked(std::slice::from_ref(&c), "r2");
    let failed: CommandResult =
        serde_json::from_value(json!({"ok": false, "error": "not logged in", "githubError": "gh-auth"})).unwrap();
    assert!(cache.answered("r2", &failed));
    assert_eq!(cache.get(&c), Some(&Kept::Failed(GitHubRefsError::GhAuth)));
    assert_eq!(cache.to_ask(std::slice::from_ref(&c)), vec![c.clone()]);

    // Lost, what was asked for fails.
    cache.asked(std::slice::from_ref(&c), "r3");
    cache.connection_lost();
    assert_eq!(cache.get(&c), Some(&Kept::Failed(GitHubRefsError::Failed)));

    // At most as many as one `github.refs` takes.
    let many: Vec<_> = (1..=30).map(|n| key("4rtofl", "Gasho.Epic", 10_000 + n)).collect();
    assert_eq!(cache.to_ask(&many).len(), MAX_REFS);
    assert_eq!(MAX_REFS, 20);
}

fn issue() -> Value {
    json!({
        "kind": "issue", "title": "Claude の Ultra のプランのアカウントが、Gasho で「Max」と出る",
        "url": "https://github.com/4rtofl/Gasho.Epic/issues/1122", "state": "closed", "stateReason": "completed",
        "draft": false, "author": {"login": "totosuki", "avatarUrl": "https://avatars.githubusercontent.com/u/1?v=4", "bot": false},
        "createdAt": "2026-12-20T08:22:25Z", "closedAt": "2026-12-20T09:10:13Z", "labels": ["bump:patch"], "comments": 0,
        "subIssues": {"completed": 3, "total": 3},
    })
}

fn pr() -> Value {
    json!({
        "kind": "pr", "title": "Claude の Ultra のプランのアカウントが、Gasho で「Max」と出る（#1122）",
        "url": "https://github.com/4rtofl/Gasho.Epic/pull/1128", "state": "merged", "draft": false,
        "author": {"login": "gasho-epic", "avatarUrl": "https://avatars.githubusercontent.com/in/2?v=4", "bot": true},
        "createdAt": "2026-12-20T08:31:49Z", "closedAt": "2026-12-20T09:10:12Z", "mergedAt": "2026-12-20T09:10:12Z",
        "labels": [], "comments": 1, "additions": 2625, "deletions": 1, "changedFiles": 12,
        "headRefName": "epic/1122", "baseRefName": "main",
    })
}

fn item(value: Value) -> GitHubRefItem {
    serde_json::from_value(value).unwrap()
}

fn item_card(key: &GitHubRefKey, value: Value) -> ItemCard {
    match card(key, Some(&Kept::Found(Box::new(item(value)))), JST) {
        Card::Item(card) => *card,
        other => panic!("{other:?}"),
    }
}

// 4rtofl/Gasho.Epic#1156 の「やりたいこと」の 4, as the prototype words them.
#[test]
fn an_issue_s_card_says_who_opened_it_when_its_state_labels_sub_issues_and_when_it_closed() {
    let k = key("4rtofl", "Gasho.Epic", 1122);
    let card = item_card(&k, issue());
    assert_eq!(card.look, Look::IssueDone);
    assert_eq!((card.look.word(), card.look.icon()), ("完了".into(), "circle-check"));
    assert_eq!(card.repo, "4rtofl/Gasho.Epic");
    assert_eq!(card.number, "#1122");
    assert_eq!(
        card.title,
        "Claude の Ultra のプランのアカウントが、Gasho で「Max」と出る"
    );
    assert_eq!(card.author.name, "totosuki");
    assert!(!card.author.bot);
    assert_eq!(card.when, "が 12月20日 17:22 に起票しました");
    let facts = card.issue.expect("an issue's");
    assert_eq!(facts.labels, ["bump:patch"]);
    assert_eq!(facts.sub_issues, "sub-issue 3/3");
    assert!(facts.has_sub_issues);
    assert_eq!(facts.comments, None);
    assert_eq!(facts.closed.as_deref(), Some("12月20日 18:10 に閉じた"));
    assert!(card.pr.is_none());

    // Open, with comments and no sub-issues.
    let mut open = issue();
    open["state"] = json!("open");
    open["stateReason"] = Value::Null;
    open["closedAt"] = Value::Null;
    open["comments"] = json!(2);
    open["subIssues"] = json!({"completed": 0, "total": 0});
    let card = item_card(&k, open);
    assert_eq!(
        (card.look, card.look.word(), card.look.icon()),
        (Look::IssueOpen, "Open".into(), "circle-dot")
    );
    let facts = card.issue.unwrap();
    assert_eq!(facts.sub_issues, "sub-issue なし");
    assert!(!facts.has_sub_issues);
    assert_eq!(facts.comments.as_deref(), Some("コメント 2"));
    assert_eq!(facts.closed, None);

    // Closed as not planned, or as a duplicate: 見送り.
    for reason in ["not_planned", "duplicate"] {
        let mut dropped = issue();
        dropped["stateReason"] = json!(reason);
        let card = item_card(&k, dropped);
        assert_eq!(
            (card.look, card.look.word(), card.look.icon()),
            (Look::IssueNotPlanned, "見送り".into(), "circle-slash")
        );
    }
}

#[test]
fn a_pull_request_s_card_says_its_lines_files_and_branches_and_when_a_merged_one_closed() {
    let k = key("4rtofl", "Gasho.Epic", 1128);
    let card = item_card(&k, pr());
    assert_eq!(
        (card.look, card.look.word(), card.look.icon()),
        (Look::PrMerged, "マージ済み".into(), "git-merge")
    );
    // A bot's name is said as GitHub says it, its icon square.
    assert_eq!(card.author.name, "gasho-epic[bot]");
    assert!(card.author.bot);
    assert_eq!(
        card.author.avatar.as_deref(),
        Some("https://avatars.githubusercontent.com/in/2?v=4")
    );
    // Merged by the auto-merge, not by its author: who closed it is not said.
    assert_eq!(card.when, "· 12月20日 18:10 に閉じました");
    let facts = card.pr.expect("a pull request's");
    assert_eq!(facts.added, "+2,625");
    assert_eq!(facts.deleted, "−1");
    assert_eq!(facts.files, "12 ファイル");
    assert!(facts.changed);
    assert_eq!(facts.branches, "epic/1122 → main");
    assert_eq!(facts.blocks, blocks(2625, 1));
    assert!(card.issue.is_none());

    let mut open = pr();
    open["state"] = json!("open");
    open["mergedAt"] = Value::Null;
    open["closedAt"] = Value::Null;
    let card = item_card(&k, open.clone());
    assert_eq!(
        (card.look, card.look.word(), card.look.icon()),
        (Look::PrOpen, "Open".into(), "git-pull-request")
    );
    assert_eq!(card.when, "が 12月20日 17:31 に開きました");

    open["draft"] = json!(true);
    open["additions"] = json!(0);
    open["deletions"] = json!(0);
    open["changedFiles"] = json!(0);
    let card = item_card(&k, open);
    assert_eq!(
        (card.look, card.look.word(), card.look.icon()),
        (Look::PrDraft, "Draft".into(), "git-pull-request-draft")
    );
    let facts = card.pr.unwrap();
    assert_eq!(facts.files, "差分なし");
    assert!(!facts.changed);

    let mut closed = pr();
    closed["state"] = json!("closed");
    closed["mergedAt"] = Value::Null;
    let card = item_card(&k, closed);
    assert_eq!(
        (card.look, card.look.word(), card.look.icon()),
        (Look::PrClosed, "閉じた".into(), "git-pull-request-closed")
    );
    assert_eq!(card.when, "が 12月20日 17:31 に開きました");
}

// The five squares: the added and the removed lines' shares of them, each at least one where there are any.
#[test]
fn the_five_squares_share_the_lines_added_and_removed() {
    use Block::{Added as A, Deleted as D, Empty as E};
    // Half of five rounds up, as the prototype's `Math.round` does.
    assert_eq!(blocks(3, 3), [A, A, A, D, D]);
    assert_eq!(blocks(5, 1), [A, A, A, A, D]);
    assert_eq!(blocks(2625, 1), [A, A, A, A, D]);
    assert_eq!(blocks(1, 2625), [A, D, D, D, D]);
    assert_eq!(blocks(453, 0), [A, A, A, A, A]);
    assert_eq!(blocks(0, 0), [E, E, E, E, E]);
}

#[test]
fn a_card_is_its_skeleton_until_answered_and_says_when_none_is_found_or_github_could_not_be_read() {
    let k = key("4rtofl", "Gasho.Epic", 9999);
    assert_eq!(card(&k, None, JST), Card::Loading);
    assert_eq!(card(&k, Some(&Kept::Asked("r1".into())), JST), Card::Loading);
    assert_eq!(
        card(&k, Some(&Kept::Missing), JST),
        Card::Missing("#9999 は見つかりません".into())
    );
    let failed = |error| card(&k, Some(&Kept::Failed(error)), JST);
    assert_eq!(
        failed(GitHubRefsError::GhAuth),
        Card::Failed {
            title: "GitHub から取れませんでした".into(),
            why: Some("この機械の gh がログインしていません。ターミナルで gh auth login を流すと出ます。".into()),
        }
    );
    assert_eq!(
        failed(GitHubRefsError::RateLimit),
        Card::Failed {
            title: "GitHub から取れませんでした".into(),
            why: Some("API の上限に当たりました。しばらくすると出ます。".into()),
        }
    );
    assert_eq!(
        failed(GitHubRefsError::GhMissing),
        Card::Failed {
            title: "GitHub から取れませんでした".into(),
            why: Some("この機械に gh が入っていません。".into()),
        }
    );
    assert_eq!(
        failed(GitHubRefsError::Failed),
        Card::Failed {
            title: "GitHub から取れませんでした".into(),
            why: None,
        }
    );
}

#[test]
fn a_time_is_said_as_its_month_day_and_time_of_day() {
    assert_eq!(day("2026-12-20T08:22:25Z", JST).as_deref(), Some("12月20日 17:22"));
    assert_eq!(day("2026-12-31T15:05:00Z", JST).as_deref(), Some("1月1日 0:05"));
    assert_eq!(day("2026-12-20T08:22:25Z", 0).as_deref(), Some("12月20日 8:22"));
    assert_eq!(day("not a time", JST), None);
}

// 4rtofl/Gasho.GPUI#1166 condition 1: bare `#123` uses context override when resolved, and context_before extracts
// preceding user/assistant turns in chronological order.
#[test]
fn context_overrides_resolve_bare_numbers_and_context_extracts_preceding_turns() {
    let reading = Reading {
        home: Some(home()),
        repos: vec![Home {
            owner: "4rtofl".into(),
            name: "Gasho.GPUI".into(),
        }],
    };
    let mut overrides = Overrides::new();
    overrides.insert(
        123,
        Some(Home {
            owner: "4rtofl".into(),
            name: "Gasho.GPUI".into(),
        }),
    );
    let mut p = Paragraph::with_overrides(&reading, Some(&overrides));
    let found = p.text("#123 と 4rtofl/Gasho.Hub#456 を確認");
    assert_eq!(
        found
            .iter()
            .map(|f| format!("{}/{}#{}", f.key.owner, f.key.repo, f.key.number))
            .collect::<Vec<_>>(),
        vec!["4rtofl/Gasho.GPUI#123", "4rtofl/Gasho.Hub#456"]
    );

    let entry = |uuid: &str, role: TranscriptRole, text: &str| TranscriptEntry {
        uuid: uuid.into(),
        role,
        blocks: vec![TranscriptBlock::Text {
            text: text.into(),
            cards: Vec::new(),
        }]
        .into(),
        ts: None,
        interrupted: false,
        is_sidechain: false,
        compaction: None,
        queued: false,
        stop_blocked: false,
        unreadable: false,
    };
    let entries = vec![
        entry("e0", TranscriptRole::User, "Gasho.GPUI の画面を直して"),
        entry("e1", TranscriptRole::System, "system note"),
        entry("e2", TranscriptRole::Assistant, "Gasho.GPUI を見ます。"),
        entry("e3", TranscriptRole::User, "#123 を確認して"),
    ];
    let ctx = context_before(&entries, 3);
    assert_eq!(
        ctx,
        vec![
            GitHubRefContextTurn {
                role: GitHubRefContextRole::User,
                text: "Gasho.GPUI の画面を直して".into(),
            },
            GitHubRefContextTurn {
                role: GitHubRefContextRole::Assistant,
                text: "Gasho.GPUI を見ます。".into(),
            },
        ]
    );
    assert_eq!(entry_key(0, 3, &entries[3]), "e3");
    let no_uuid = entry("", TranscriptRole::User, "#123");
    assert_eq!(entry_key(10, 3, &no_uuid), "entry-13");
}

// 4rtofl/Gasho.GPUI#1166 condition 3: explicit `owner/repo#123`, `Gasho.X#123`, GitHub URLs, and code spans do not
// produce bare `#number` candidates for Haiku resolution.
#[test]
fn explicit_refs_and_urls_have_no_bare_numbers() {
    let explicit = markdown::parse(
        "4rtofl/Gasho.GPUI#123 と Gasho.Hub#456 と https://github.com/4rtofl/Gasho.Epic/issues/2117 と `#999`\n\n```\n#888\n```",
        Html::Text,
    );
    assert!(bare_numbers(&explicit).is_empty(), "{explicit:?}");

    let mixed = markdown::parse("4rtofl/Gasho.GPUI#123 のあとに #42 と #1 と #42 が出た", Html::Text);
    assert_eq!(bare_numbers(&mixed), vec![42, 1]);

    // Protocol serialization of github.refs.resolve.
    let ask = ClientToHub::GitHubRefsResolve {
        request_id: "r1".into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        message_key: "e3".into(),
        text: "#42 と #1".into(),
        numbers: vec![42, 1],
        context: vec![GitHubRefContextTurn {
            role: GitHubRefContextRole::User,
            text: "Gasho.GPUI の話".into(),
        }],
        default_repo: Some(GitHubRefRepo {
            owner: "4rtofl".into(),
            repo: "Gasho.Epic".into(),
        }),
        repos: vec![GitHubRefRepo {
            owner: "4rtofl".into(),
            repo: "Gasho.GPUI".into(),
        }],
    };
    let wire = serde_json::to_value(&ask).unwrap();
    assert_eq!(wire["type"], "github.refs.resolve");
    assert_eq!(wire["sessionId"], "s1");
    assert_eq!(wire["messageKey"], "e3");
    assert_eq!(wire["numbers"], json!([42, 1]));
}

// 4rtofl/Gasho.GPUI#1166 condition 4: null override keeps `#1` as plain text (no link).
#[test]
fn null_override_leaves_bare_number_as_plain_text() {
    let reading = Reading {
        home: Some(home()),
        repos: vec![],
    };
    let mut overrides = Overrides::new();
    overrides.insert(1, None);
    overrides.insert(
        123,
        Some(Home {
            owner: "4rtofl".into(),
            name: "Gasho.GPUI".into(),
        }),
    );
    let mut p = Paragraph::with_overrides(&reading, Some(&overrides));
    let found = p.text("手順 #1 で #123 を直す");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].key, key("4rtofl", "Gasho.GPUI", 123));
}

// 4rtofl/Gasho.GPUI#1166 condition 6: pending or failed resolutions fall back to simple rules (overrides = None), and
// disconnecting clears Asked so they can be retried after reconnecting.
#[test]
fn resolve_cache_falls_back_while_pending_or_failed_and_clears_asked_on_disconnect() {
    let mut cache = ResolveCache::default();
    assert!(cache.needs_ask("m1"));
    assert!(cache.overrides("m1").is_none());

    cache.asked("m1".into(), "r1".into());
    assert!(!cache.needs_ask("m1"));
    assert!(cache.overrides("m1").is_none());

    let ok: CommandResult = serde_json::from_value(json!({
        "ok": true,
        "resolvedGitHubRefs": [
            {"number": 123, "repo": {"owner": "4rtofl", "repo": "Gasho.GPUI"}},
            {"number": 1, "repo": null},
        ],
    }))
    .unwrap();
    assert!(!cache.answered("other", &ok));
    assert!(cache.answered("r1", &ok));
    let got = cache.overrides("m1").expect("resolved overrides");
    assert_eq!(
        got.get(&123),
        Some(&Some(Home {
            owner: "4rtofl".into(),
            name: "Gasho.GPUI".into(),
        }))
    );
    assert_eq!(got.get(&1), Some(&None));

    // Failed resolution falls back to None and does not loop.
    cache.asked("m2".into(), "r2".into());
    let err: CommandResult = serde_json::from_value(json!({"ok": false, "error": "no claude"})).unwrap();
    assert!(cache.answered("r2", &err));
    assert!(cache.overrides("m2").is_none());
    assert!(!cache.needs_ask("m2"));
    assert_eq!(cache.state("m2"), Some(&ResolvedState::Failed));

    // Disconnecting drops Asked so reconnect retries, while keeping Resolved.
    cache.asked("m3".into(), "r3".into());
    assert_eq!(cache.in_flight_count(), 1);
    cache.connection_lost();
    assert_eq!(cache.in_flight_count(), 0);
    assert!(cache.needs_ask("m3"));
    assert!(cache.overrides("m1").is_some());

    // Long message text is clipped within MAX_RESOLVE_TEXT_CHARS (plus the separator) so gasho-hub accepts it.
    let long = "a".repeat(20_000);
    let clipped = clip_resolve_text(&long);
    assert!(clipped.encode_utf16().count() <= MAX_RESOLVE_TEXT_CHARS + 3);
    assert!(clipped.contains('…'));
}

// 4rtofl/Gasho.GPUI#1166 conditions 5, 6, 7: resolves_for requires Canary, enabled setting, canReadGitHubRefs, and
// canResolveGitHubRefs.
#[test]
fn resolves_for_is_false_on_stable_and_when_disabled_or_unsupported() {
    let make = |read: bool, resolve: bool| {
        let mut machines = Machines::default();
        machines.apply(
            serde_json::from_value(json!({
                "type": "snapshot",
                "machines": [{
                    "id": "m1", "name": "desk", "connected": true, "lastSeen": 1700000000000.0_f64,
                    "canReadGitHubRefs": read,
                    "canResolveGitHubRefs": resolve,
                    "sessions": session(json!({"owner": "4rtofl", "name": "Gasho.Epic", "url": "https://github.com/4rtofl/Gasho.Epic"})),
                }],
            }))
            .unwrap(),
        );
        machines
    };
    let supported = make(true, true);
    assert_eq!(resolves_for(&supported, "m1", "s1", true), cfg!(feature = "canary"));
    assert!(!resolves_for(&supported, "m1", "s1", false));
    assert!(!resolves_for(&make(true, false), "m1", "s1", true));
    assert!(!resolves_for(&make(false, true), "m1", "s1", true));
}

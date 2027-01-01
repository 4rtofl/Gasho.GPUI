// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::{BTreeMap, HashMap, HashSet};

use gasho_gpui_core::state::{
    BackgroundTask, GitHubRepo, MachineInfo, Machines, PermissionRequestInfo, RegisteredRepo, RepoWorktree,
    SessionInfo, SessionParent, SessionProfile, SessionStatus, SessionWorktree, WorktreeHeading,
};
use gasho_gpui_core::worktree::grouping::{Grouping, Held, OTHER, Order, groups};
use gasho_gpui_core::worktree::{
    self, Kept, Remembered, Row, WorktreeStatus, arrange, arrange_tabs, basename, key, narrow, narrowed, parents,
    remember_order, reorder_shown, repo_choices, rows, to_restore, unregister_plan, unregister_problem, worktrees,
    worktrees_with,
};
use serde_json::{Value, json};

fn machine(id: &str, sessions: Vec<SessionInfo>) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: format!("{id}-name"),
        connected: true,
        sessions,
        ..MachineInfo::default()
    }
}

/// A session Gasho started.
fn session(id: &str, cwd: &str, last: Option<f64>) -> SessionInfo {
    SessionInfo {
        session_id: id.into(),
        cwd: cwd.into(),
        status: SessionStatus::Idle,
        last_activity_at: last,
        managed: true,
        ..SessionInfo::default()
    }
}

fn in_worktree(mut s: SessionInfo, path: &str, repo: &str, branch: Option<&str>) -> SessionInfo {
    s.worktree = Some(SessionWorktree {
        path: path.into(),
        repo: repo.into(),
        branch: branch.map(Into::into),
    });
    s
}

fn launched_from(mut s: SessionInfo, cwd: &str) -> SessionInfo {
    s.launched_by = Some(SessionParent {
        session_id: "parent".into(),
        cwd: cwd.into(),
    });
    s
}

static NO_ORDER: BTreeMap<String, Vec<String>> = BTreeMap::new();

/// No headings made by hand, and no order dragged into or held.
fn no_manual() -> Order<'static> {
    Order {
        headings: &[],
        categories: &[],
        rows: &NO_ORDER,
        held: None,
    }
}

fn titles(entries: &[worktree::WorktreeEntry]) -> Vec<&str> {
    entries.iter().map(|e| e.title()).collect()
}

// gasho-web's `shownSessions` and `lastUsed`: a worktree is listed by the sessions Gasho started, and one never active
// was used last as it started.
#[test]
fn only_the_sessions_gasho_started_list_a_worktree_and_one_never_active_was_used_as_it_started() {
    let outside = |s: SessionInfo| SessionInfo {
        managed: false,
        status: SessionStatus::Waiting,
        ..s
    };
    let started = SessionInfo {
        started_at: Some(300.),
        ..session("s1", "/a", None)
    };
    let entries = worktrees(&[machine(
        "m",
        vec![
            outside(session("o1", "/outside", Some(500.))),
            outside(session("o2", "/b", Some(400.))),
            started,
            session("s2", "/b", Some(200.)),
        ],
    )]);
    let listed: Vec<_> = entries
        .iter()
        .map(|w| (w.path.as_str(), w.last_used(), w.sessions.len(), w.waiting()))
        .collect();
    assert_eq!(listed, [("/a", 300., 1, 0), ("/b", 200., 1, 0)]);
}

#[test]
fn repo_groups_use_the_server_and_repo_folder_and_only_resolve_unambiguous_names() {
    let named = |id, path, last| SessionInfo {
        github: Some(GitHubRepo {
            name: "app".into(),
            ..Default::default()
        }),
        ..session(id, path, Some(last))
    };
    let entries = worktrees(&[
        machine(
            "a",
            vec![
                named("a1", "/name-only", 8.),
                in_worktree(named("a2", "/main", 6.), "/main", "/r/app", None),
                in_worktree(named("a3", "/fork", 5.), "/fork", "/other/app", None),
                in_worktree(named("a4", "/feature", 4.), "/feature", "/r/app", None),
                session("a5", "/outside-a", Some(3.)),
            ],
        ),
        machine(
            "b",
            vec![
                named("b1", "/name-only", 7.),
                in_worktree(named("b2", "/main", 2.), "/main", "/r/app", None),
                session("b3", "/outside-b", Some(1.)),
            ],
        ),
    ]);
    let groups = groups(Grouping::Repo, &entries, true, &[], &HashSet::new(), None, no_manual());
    let actual = groups
        .iter()
        .map(|g| {
            (
                g.id.as_str(),
                g.rows
                    .iter()
                    .map(|r| entries[r.index].path.as_str())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        [
            ("a\u{1f}\u{1f}name\u{1f}app", vec!["/name-only"]),
            ("b\u{1f}/r/app", vec!["/name-only", "/main"]),
            ("a\u{1f}/r/app", vec!["/main", "/feature"]),
            ("a\u{1f}/other/app", vec!["/fork"]),
            ("a\u{1f}\u{1f}outside", vec!["/outside-a"]),
            ("b\u{1f}\u{1f}outside", vec!["/outside-b"]),
        ]
    );
    assert_eq!(groups[0].description, "フォルダー不明 · a-name");
    assert_eq!(groups[2].description, "/r · a-name");
    assert_eq!(groups[3].description, "/other · a-name");
    assert_eq!(groups[4].title, "リポジトリの外");
    // gasho-web's `hint`, `launch` and `repo` of `grouping-repo.ts`.
    let of = |g: &worktree::grouping::Group| (g.hint.clone(), g.launch.clone(), g.repo.clone());
    assert_eq!(
        of(&groups[0]),
        ("a-name · app".into(), Some(key("a", "/name-only")), None)
    );
    assert_eq!(
        of(&groups[2]),
        (
            "a-name · /r/app".into(),
            Some(key("a", "/main")),
            Some(("a".into(), "/r/app".into()))
        ),
        "without its main worktree, the one used last"
    );
    assert_eq!(
        of(&groups[4]),
        ("a-name · リポジトリの外のフォルダー".into(), None, None)
    );
}

#[test]
fn a_repository_s_plus_starts_in_its_main_worktree_though_another_was_used_last() {
    let entries = worktrees(&[machine(
        "a",
        vec![
            in_worktree(session("s1", "/app-wt", Some(2.)), "/app-wt", "/app", None),
            in_worktree(session("s2", "/app", Some(1.)), "/app", "/app", None),
        ],
    )]);
    let by_repo = groups(Grouping::Repo, &entries, false, &[], &HashSet::new(), None, no_manual());
    assert_eq!(by_repo[0].launch, Some(key("a", "/app")));
    assert_eq!(by_repo[0].description, "", "one working server, no name shared");

    let by_status = groups(
        Grouping::Status,
        &entries,
        false,
        &[],
        &HashSet::new(),
        None,
        no_manual(),
    );
    let busy = by_status.iter().find(|g| g.id == "busy").expect("作業中");
    assert_eq!(busy.hint, "Claude が作業しているセッションのある worktree");
}

#[test]
fn status_groups_match_the_web_order_and_session_boundaries() {
    let busy = SessionInfo {
        background: vec![BackgroundTask::default()],
        ..session("background", "/busy", Some(3.))
    };
    let waiting = SessionInfo {
        status: SessionStatus::Waiting,
        ..session("waiting", "/waiting", Some(2.))
    };
    let unknown = SessionInfo {
        status: SessionStatus::Unknown,
        ..session("unknown", "/idle-unknown", Some(4.))
    };
    let mut offline = machine(
        "b",
        vec![SessionInfo {
            cwd: "/offline".into(),
            ..waiting.clone()
        }],
    );
    offline.connected = false;
    let mut entries = worktrees(&[
        machine("a", vec![busy, waiting, unknown, session("idle", "/idle", Some(1.))]),
        offline,
    ]);
    let mut without_session = entries.iter().find(|entry| !entry.connected).unwrap().clone();
    without_session.key = key("b", "/none");
    without_session.path = "/none".into();
    without_session.sessions.clear();
    entries.push(without_session);
    let groups = groups(
        Grouping::Status,
        &entries,
        true,
        &[],
        &HashSet::new(),
        None,
        no_manual(),
    );
    let actual = groups
        .iter()
        .map(|g| {
            (
                g.title.as_str(),
                g.rows
                    .iter()
                    .map(|r| entries[r.index].path.as_str())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        [
            ("確認待ち", vec!["/waiting"]),
            ("作業中", vec!["/busy"]),
            ("待機中", vec!["/idle-unknown", "/idle"]),
            ("オフライン", vec!["/offline"]),
            ("セッションなし", vec!["/none"]),
        ]
    );
}

#[test]
fn the_categories_and_their_rows_show_in_the_order_dragged_into_and_as_held() {
    let repo = |id, path: &str, folder: &str, last| in_worktree(session(id, path, Some(last)), path, folder, None);
    let waiting = |s: SessionInfo| SessionInfo {
        status: SessionStatus::Waiting,
        ..s
    };
    let entries = worktrees(&[machine(
        "a",
        vec![
            repo("s1", "/x1", "/x", 5.),
            repo("s2", "/y1", "/y", 4.),
            waiting(repo("s3", "/x2", "/x", 3.)),
            repo("s4", "/y2", "/y", 2.),
            repo("s5", "/x3", "/x", 1.),
        ],
    )]);
    let (x, y) = (key("a", "/x"), key("a", "/y"));
    let grouped = |mode, order: Order| {
        shown(
            &groups(mode, &entries, false, &[], &HashSet::new(), None, order),
            &entries,
        )
    };
    let paths = |p: &[&str]| p.iter().map(|&p| p.to_owned()).collect::<Vec<_>>();
    // The last used first.
    assert_eq!(
        grouped(Grouping::Repo, no_manual()),
        [
            (x.clone(), paths(&["/x1", "/x2", "/x3"])),
            (y.clone(), paths(&["/y1", "/y2"]))
        ]
    );
    // As dragged into: one not in the order dragged into (it came since) comes first.
    let categories = [y.clone(), x.clone()];
    let rows = BTreeMap::from([(x.clone(), vec![key("a", "/x3"), key("a", "/x1")])]);
    let dragged = Order {
        categories: &categories,
        rows: &rows,
        ..no_manual()
    };
    assert_eq!(
        grouped(Grouping::Repo, dragged),
        [
            (y.clone(), paths(&["/y1", "/y2"])),
            (x.clone(), paths(&["/x2", "/x3", "/x1"]))
        ]
    );

    // Held: the categories in the order they showed.
    let held = [
        Held {
            id: y.clone(),
            keys: vec![key("a", "/y1"), key("a", "/y2")],
        },
        Held {
            id: x.clone(),
            keys: vec![key("a", "/x1"), key("a", "/x2"), key("a", "/x3")],
        },
    ];
    let held_repo = Order {
        held: Some(&held),
        ..no_manual()
    };
    assert_eq!(
        grouped(Grouping::Repo, held_repo),
        [
            (y.clone(), paths(&["/y1", "/y2"])),
            (x.clone(), paths(&["/x1", "/x2", "/x3"]))
        ]
    );

    // Each worktree stays in the category it showed in, in the order it showed, though /x2 no longer waits; one that
    // came since goes first in its own, and the order dragged into still puts them.
    let category = |id: &str, keys: &[&str]| Held {
        id: id.into(),
        keys: keys.iter().map(|p| key("a", p)).collect(),
    };
    let held = [
        category("waiting", &["/x2"]),
        category("busy", &[]),
        category("idle", &["/y1", "/x1"]),
        category("offline", &[]),
        category("none", &[]),
    ];
    let mut now = entries.clone();
    for entry in &mut now {
        for s in &mut entry.sessions {
            s.status = SessionStatus::Idle;
        }
    }
    let held_status = |rows| Order {
        rows,
        held: Some(&held),
        ..no_manual()
    };
    let status = |order| {
        shown(
            &groups(Grouping::Status, &now, false, &[], &HashSet::new(), None, order),
            &now,
        )
    };
    let shown_now = status(held_status(&NO_ORDER));
    assert_eq!(shown_now[0], ("waiting".to_owned(), paths(&["/x2"])));
    assert_eq!(shown_now[2], ("idle".to_owned(), paths(&["/y2", "/x3", "/y1", "/x1"])));
    let rows = BTreeMap::from([("idle".to_owned(), vec![key("a", "/x1"), key("a", "/y1")])]);
    assert_eq!(status(held_status(&rows))[2].1, paths(&["/y2", "/x3", "/x1", "/y1"]));
}

#[test]
fn grouped_rows_keep_parent_folds_and_keep_the_open_row_in_a_folded_heading() {
    let parent = in_worktree(session("parent", "/app", Some(1.)), "/app", "/app", None);
    let child = SessionInfo {
        status: SessionStatus::Busy,
        ..launched_from(
            in_worktree(session("child", "/tool", Some(2.)), "/tool", "/tool", None),
            "/app",
        )
    };
    let entries = worktrees(&[machine("a", vec![parent, child])]);
    let groups_for = |mode, folded: &[String], parents: &HashSet<String>, open| {
        groups(mode, &entries, false, folded, parents, open, no_manual())
    };
    let status = groups_for(Grouping::Status, &[], &HashSet::new(), None);
    assert!(status[1].rows.is_empty());
    assert_eq!(status[2].rows.iter().map(|r| r.index).collect::<Vec<_>>(), [1, 0]);
    assert_eq!(status[2].rows[1].under, Some(1));

    let folded_parents = HashSet::from([key("a", "/app")]);
    let status = groups_for(Grouping::Status, &[], &folded_parents, None);
    assert_eq!(status[2].rows.len(), 1);
    assert!(status[2].rows[0].folded);

    let folded = ["idle".to_owned()];
    let status = groups_for(Grouping::Status, &folded, &folded_parents, Some(&entries[0].key));
    assert!(status[2].folded);
    assert_eq!(status[2].rows.len(), 1);
    assert_eq!((status[2].rows[0].index, status[2].rows[0].under), (0, None));

    let narrowed = narrow(entries.clone(), &HashSet::from([key("a", "/tool")]));
    let repo = groups(
        Grouping::Repo,
        &narrowed,
        false,
        &[],
        &folded_parents,
        None,
        no_manual(),
    );
    assert_eq!(repo.len(), 1);
    assert_eq!(repo[0].title, "tool");
    assert_eq!(repo[0].rows[0].under, None);
}

fn heading(id: &str, title: &str) -> WorktreeHeading {
    WorktreeHeading {
        id: id.into(),
        title: title.into(),
    }
}

/// The paths of each category's rows, by its id.
fn shown(
    groups: &[gasho_gpui_core::worktree::grouping::Group],
    entries: &[worktree::WorktreeEntry],
) -> Vec<(String, Vec<String>)> {
    groups
        .iter()
        .map(|g| {
            (
                g.id.clone(),
                g.rows.iter().map(|r| entries[r.index].path.clone()).collect(),
            )
        })
        .collect()
}

#[test]
fn manual_groups_follow_the_headings_and_put_the_rest_under_other() {
    let mut m = machine(
        "a",
        vec![
            session("s1", "/one", Some(4.)),
            session("s2", "/two", Some(3.)),
            session("s3", "/three", Some(2.)),
            session("s4", "/gone", Some(1.)),
        ],
    );
    m.worktree_headings = HashMap::from([
        ("/two".into(), "review".into()),
        ("/three".into(), "review".into()),
        // Under a heading removed since: it shows under 「その他」.
        ("/gone".into(), "removed".into()),
    ]);
    let entries = worktrees(&[m]);
    assert_eq!(entries[1].heading.as_deref(), Some("review"));
    let headings = [heading("doing", "進行中"), heading("review", "レビュー待ち")];
    let manual = |rows| Order {
        headings: &headings,
        categories: &[],
        rows,
        held: None,
    };
    let none = BTreeMap::new();
    let groups = groups(
        Grouping::Manual,
        &entries,
        false,
        &[],
        &HashSet::new(),
        None,
        manual(&none),
    );
    // Every heading shows in its order, an empty one too, so that a row can be dropped there.
    assert_eq!(
        shown(&groups, &entries),
        [
            ("doing".to_owned(), vec![]),
            ("review".to_owned(), vec!["/two".to_owned(), "/three".to_owned()]),
            (OTHER.to_owned(), vec!["/one".to_owned(), "/gone".to_owned()]),
        ]
    );
    assert_eq!(
        groups.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(),
        ["進行中", "レビュー待ち", "その他"]
    );

    // The order dragged into, kept on this device; a worktree it does not have comes first.
    let order = BTreeMap::from([("review".to_owned(), vec![key("a", "/three")])]);
    let groups = groups_of(&entries, manual(&order));
    assert_eq!(shown(&groups, &entries)[1].1, ["/two", "/three"]);
    let order = BTreeMap::from([("review".to_owned(), vec![key("a", "/three"), key("a", "/two")])]);
    let groups = groups_of(&entries, manual(&order));
    assert_eq!(shown(&groups, &entries)[1].1, ["/three", "/two"]);

    // 「その他」 shows only while a worktree is in it.
    let all = [
        heading("review", "レビュー待ち"),
        heading("doing", "進行中"),
        heading("removed", "消える"),
    ];
    let placed: Vec<_> = entries.iter().filter(|e| e.heading.is_some()).cloned().collect();
    let groups = groups_of(
        &placed,
        Order {
            headings: &all,
            categories: &[],
            rows: &none,
            held: None,
        },
    );
    assert_eq!(
        groups.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(),
        ["review", "doing", "removed"]
    );
}

fn groups_of(entries: &[worktree::WorktreeEntry], manual: Order) -> Vec<gasho_gpui_core::worktree::grouping::Group> {
    groups(Grouping::Manual, entries, false, &[], &HashSet::new(), None, manual)
}

#[test]
fn manual_headings_are_shown_when_there_are_no_worktrees() {
    let headings = [heading("doing", "進行中"), heading("review", "レビュー待ち")];
    let groups = groups_of(
        &[],
        Order {
            headings: &headings,
            categories: &[],
            rows: &NO_ORDER,
            held: None,
        },
    );
    assert_eq!(
        groups
            .iter()
            .map(|group| (group.title.as_str(), group.rows.is_empty()))
            .collect::<Vec<_>>(),
        [("進行中", true), ("レビュー待ち", true)]
    );
}

#[test]
fn a_nested_worktree_follows_its_parent_under_the_headings() {
    let parent = in_worktree(session("parent", "/app", Some(2.)), "/app", "/app", None);
    let child = launched_from(
        in_worktree(session("child", "/tool", Some(1.)), "/tool", "/tool", None),
        "/app",
    );
    let mut m = machine("a", vec![parent, child]);
    m.worktree_headings = HashMap::from([("/app".into(), "doing".into())]);
    let entries = worktrees(&[m]);
    let headings = [heading("doing", "進行中")];
    let groups = groups_of(
        &entries,
        Order {
            headings: &headings,
            categories: &[],
            rows: &NO_ORDER,
            held: None,
        },
    );
    assert_eq!(
        shown(&groups, &entries),
        [("doing".to_owned(), vec!["/app".to_owned(), "/tool".to_owned()])]
    );
    assert_eq!(groups[0].rows[1].under, Some(0));
}

#[test]
fn sessions_are_gathered_by_worktree_on_each_machine_and_the_same_path_elsewhere_is_its_own() {
    let a = machine(
        "a",
        vec![
            in_worktree(session("s1", "/r/app/src", Some(1.)), "/r/app", "/r/app", Some("main")),
            in_worktree(session("s2", "/r/app", Some(2.)), "/r/app", "/r/app", Some("main")),
            session("s3", "/tmp/loose", Some(3.)),
        ],
    );
    let b = machine(
        "b",
        vec![in_worktree(
            session("s4", "/r/app", Some(0.5)),
            "/r/app",
            "/r/app",
            Some("main"),
        )],
    );
    let list = worktrees(&[a, b]);
    assert_eq!(list.len(), 3);
    let loose = &list[0];
    assert_eq!(
        (loose.path.as_str(), loose.label.as_str(), loose.git),
        ("/tmp/loose", "loose", false)
    );
    assert_eq!(loose.repo, None);
    let app = &list[1];
    assert_eq!(app.key, key("a", "/r/app"));
    assert_eq!(
        app.sessions.iter().map(|s| s.session_id.as_str()).collect::<Vec<_>>(),
        ["s1", "s2"]
    );
    assert_eq!(
        (app.label.as_str(), app.repo.as_deref(), app.git),
        ("main", Some("app"), true)
    );
    assert_eq!(list[2].key, key("b", "/r/app"));
    assert_eq!(list[2].machine_name, "b-name");
}

#[test]
fn registered_repositories_add_their_other_worktrees_after_those_with_sessions() {
    let mut m = machine(
        "a",
        vec![in_worktree(
            session("s1", "/r/app", Some(5.)),
            "/r/app",
            "/r/app",
            Some("old"),
        )],
    );
    m.repos = Some(vec![RegisteredRepo {
        path: "/r/app".into(),
        github: Some(GitHubRepo {
            owner: "4rtofl".into(),
            name: "Gasho.GPUI".into(),
            url: String::new(),
        }),
        worktrees: vec![
            RepoWorktree {
                path: "/r/app".into(),
                branch: Some("main".into()),
            },
            RepoWorktree {
                path: "/r/app-wt/feat".into(),
                branch: None,
            },
        ],
        error: None,
    }]);
    let list = worktrees(&[m]);
    assert_eq!(titles(&list), ["main", "feat"]);
    assert_eq!(list[1].repo.as_deref(), Some("Gasho.GPUI"));
    assert!(list[1].sessions.is_empty());
    assert_eq!(list[1].status(), WorktreeStatus::None);
}

#[test]
fn the_worktree_used_last_comes_first_absent_activity_is_zero_and_ties_keep_their_order() {
    let m = machine(
        "a",
        vec![
            session("s1", "/w/none", None),
            session("s2", "/w/first-tie", Some(10.)),
            session("s3", "/w/newest", Some(30.)),
            session("s4", "/w/second-tie", Some(10.)),
            session("s5", "/w/zero", Some(0.)),
        ],
    );
    assert_eq!(
        titles(&worktrees(&[m])),
        ["newest", "first-tie", "second-tie", "none", "zero"]
    );
}

#[test]
fn a_worktree_shows_its_given_name_then_its_branch_then_its_folder() {
    let mut m = machine(
        "a",
        vec![
            in_worktree(session("s1", "/r/named", Some(4.)), "/r/named", "/r/x", Some("feat/a")),
            in_worktree(session("s2", "/r/blank", Some(3.)), "/r/blank", "/r/x", Some("feat/b")),
            in_worktree(
                session("s3", "C:\\work\\detached\\", Some(2.)),
                "C:\\work\\detached\\",
                "C:\\work\\x.git",
                None,
            ),
            session("s4", "/home/me/mixed\\dir/", Some(1.)),
        ],
    );
    m.worktree_names = HashMap::from([
        ("/r/named".to_owned(), "  レビュー用  ".to_owned()),
        ("/r/blank".to_owned(), "   ".to_owned()),
    ]);
    let list = worktrees(&[m]);
    assert_eq!(titles(&list), ["レビュー用", "feat/b", "detached", "dir"]);
    // A bare repository's folder, without ".git".
    assert_eq!(list[2].repo.as_deref(), Some("x"));
    assert_eq!(basename("/a/b/"), "b");
    assert_eq!(basename("C:\\a\\b"), "b");
}

// gasho-web's `repoChoices`, `narrowed` and `narrowWorktrees`.
#[test]
fn the_repositories_are_told_apart_by_their_working_server_and_folder_and_one_gone_narrows_nothing() {
    let github = |name: &str| GitHubRepo {
        owner: "o".into(),
        name: name.into(),
        url: String::new(),
    };
    let mut s1 = in_worktree(session("s1", "/r/a", Some(4.)), "/r/a", "/r/a", Some("main"));
    s1.github = Some(github("gasho"));
    let mut s2 = in_worktree(session("s2", "/r/b", Some(3.)), "/r/b", "/r/b", Some("main"));
    s2.github = Some(github("Gasho.GPUI"));
    let s3 = in_worktree(session("s3", "/r/b-wt", Some(2.)), "/r/b-wt", "/r/b", Some("dev"));
    let s4 = session("s4", "/loose", Some(1.));
    // The same repository's folder on another working server is another repository.
    let mut other = in_worktree(session("o1", "/r/a", Some(0.)), "/r/a", "/r/a", Some("main"));
    other.github = Some(github("gasho"));
    let mut z = machine("z", vec![other]);
    z.name = "alpha".into();
    let list = worktrees(&[machine("a", vec![s1, s2, s3, s4]), z]);
    let choices = repo_choices(&list);
    assert_eq!(
        choices
            .iter()
            .map(|c| (c.name.as_str(), c.machine_name.as_str()))
            .collect::<Vec<_>>(),
        [("gasho", "a-name"), ("gasho", "alpha"), ("Gasho.GPUI", "a-name")],
        "by name whatever the case, then by the working server's name"
    );
    assert_eq!(choices[0].key, key("a", "/r/a"));

    assert_eq!(narrow(list.clone(), &HashSet::new()).len(), 5);
    let picked = |keys: &[String]| narrowed(&choices, &keys.iter().cloned().collect());
    let one = narrow(list.clone(), &picked(&[key("a", "/r/b")]));
    assert_eq!(
        one.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
        ["/r/b", "/r/b-wt"],
        "its worktrees on that working server"
    );
    let gone = picked(&[key("a", "/r/gone")]);
    assert!(gone.is_empty());
    assert_eq!(
        narrow(list.clone(), &gone).len(),
        5,
        "a repository no worktree is in narrows nothing"
    );
    let some_gone = picked(&[key("z", "/r/a"), key("a", "/r/gone")]);
    assert_eq!(
        narrow(list, &some_gone)
            .iter()
            .map(|e| (e.machine_id.as_str(), e.path.as_str()))
            .collect::<Vec<_>>(),
        [("z", "/r/a")]
    );
}

#[test]
fn the_status_is_that_of_the_most_pressing_session_and_waits_are_counted() {
    let mut waiting = session("s1", "/w", Some(1.));
    waiting.permission_requests = vec![PermissionRequestInfo {
        id: "p".into(),
        tool_name: "Bash".into(),
        input: String::new(),
        summary: None,
        at: None,
        always: None,
        questions: None,
        plan: None,
        answer_as_message: false,
        unanswerable: None,
        screen: None,
        browser: None,
    }];
    let mut busy = session("s2", "/w", Some(2.));
    busy.status = SessionStatus::Busy;
    let mut asked = session("s3", "/w", Some(3.));
    asked.status = SessionStatus::Waiting;
    let list = worktrees(&[machine("a", vec![waiting.clone(), busy.clone(), asked])]);
    assert_eq!(list[0].status(), WorktreeStatus::Waiting);
    assert_eq!(list[0].waiting(), 2);

    let list = worktrees(&[machine("a", vec![session("s4", "/w", None), busy])]);
    assert_eq!(list[0].status(), WorktreeStatus::Busy);
    assert_eq!(list[0].waiting(), 0);

    // Work running in the background after the turn ended shows as working.
    let mut background = session("s5", "/w", None);
    background.background = vec![Default::default()];
    assert_eq!(
        worktrees(&[machine("a", vec![background])])[0].status(),
        WorktreeStatus::Busy
    );

    let idle = worktrees(&[machine("a", vec![session("s6", "/w", None)])]);
    assert_eq!(idle[0].status(), WorktreeStatus::Idle);

    let mut offline = machine("a", vec![waiting]);
    offline.connected = false;
    let list = worktrees(&[offline]);
    assert_eq!(list[0].status(), WorktreeStatus::Unknown);
    assert!(!list[0].waits());
}

#[test]
fn the_session_to_open_is_the_one_open_last_while_it_is_there_else_the_one_used_last() {
    let list = worktrees(&[machine(
        "a",
        vec![
            session("old", "/w", Some(1.)),
            session("new", "/w", Some(9.)),
            session("none", "/w", None),
        ],
    )]);
    assert_eq!(list[0].session_to_open(None), Some("new"));
    assert_eq!(list[0].session_to_open(Some("old")), Some("old"));
    assert_eq!(list[0].session_to_open(Some("gone")), Some("new"));
}

#[test]
fn the_worktree_to_restore_is_the_selected_one_while_it_is_listed_and_connected() {
    let mut offline = machine("b", vec![session("s2", "/off", Some(1.))]);
    offline.connected = false;
    let list = worktrees(&[machine("a", vec![session("s1", "/w", Some(1.))]), offline]);
    let found = to_restore(&list, Some(&key("a", "/w"))).map(|e| e.key.as_str());
    assert_eq!(found, Some(key("a", "/w").as_str()));
    // Nothing selected (a gpui.json from before), a worktree gone, one on a working server gone, one offline.
    assert_eq!(to_restore(&list, None), None);
    assert_eq!(to_restore(&list, Some(&key("a", "/gone"))), None);
    assert_eq!(to_restore(&list, Some(&key("gone", "/w"))), None);
    assert_eq!(to_restore(&list, Some(&key("b", "/off"))), None);
    assert_eq!(to_restore(&[], Some(&key("a", "/w"))), None);
}

/// The worktrees `/p` (parent), `/c` (started from `/p`) and `/g` (started from inside `/c`, a git worktree).
fn family() -> Vec<worktree::WorktreeEntry> {
    worktrees(&[machine(
        "a",
        vec![
            in_worktree(session("p", "/p", Some(3.)), "/p", "/repo", Some("main")),
            launched_from(
                in_worktree(session("c", "/c", Some(2.)), "/c", "/repo", Some("child")),
                "/p",
            ),
            launched_from(
                in_worktree(session("g", "/g", Some(1.)), "/g", "/repo", Some("grand")),
                "/c/src",
            ),
        ],
    )])
}

fn shape(entries: &[worktree::WorktreeEntry], rows: &[Row]) -> Vec<(String, usize)> {
    rows.iter()
        .map(|r| (entries[r.index].title().to_owned(), r.depth))
        .collect()
}

#[test]
fn worktrees_nest_under_the_one_they_were_started_from() {
    let list = family();
    let shown = rows(&list, &HashSet::new(), None);
    assert_eq!(
        shape(&list, &shown),
        [("main".into(), 0), ("child".into(), 1), ("grand".into(), 2)]
    );
    assert!(shown[0].parent && shown[1].parent && !shown[2].parent);
}

// orchestration (4rtofl/Gasho.Epic#1735): the sessions an orchestrator starts to write are each in a worktree of its own,
// under the orchestrator's, side by side; those it starts to read are in its folder, among its tabs.
#[test]
fn an_orchestrator_s_sessions_are_under_its_worktree_and_in_it() {
    let started = |id: &str, path: &str, at: f64| {
        launched_from(
            in_worktree(session(id, path, Some(at)), path, "/repo", Some(id)),
            "/repo",
        )
    };
    let mut writes = started("ui", "/wt/ui", 3.);
    writes.status = SessionStatus::Waiting;
    let list = worktrees(&[machine(
        "a",
        vec![
            in_worktree(session("lead", "/repo", Some(5.)), "/repo", "/repo", Some("main")),
            launched_from(
                in_worktree(session("read-1", "/repo", Some(4.)), "/repo", "/repo", Some("main")),
                "/repo",
            ),
            writes,
            started("api", "/wt/api", 2.),
        ],
    )]);
    let shown = rows(&list, &HashSet::new(), None);
    assert_eq!(
        shape(&list, &shown),
        [("main".into(), 0), ("ui".into(), 1), ("api".into(), 1)]
    );
    let ids = |entry: &worktree::WorktreeEntry| entry.sessions.iter().map(|s| s.session_id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&list[0]), ["lead", "read-1"]);
    assert!(list[1].waits() && !list[2].waits(), "the one that asks is told of");
}

// A session started in the folder of the one that started it tells nothing of where the worktree is from: an orchestrator
// itself started from another worktree stays under that one, whichever of its sessions comes first.
#[test]
fn a_session_started_in_its_parent_s_folder_leaves_the_worktree_where_it_was() {
    let main = in_worktree(session("p", "/repo", Some(9.)), "/repo", "/repo", Some("main"));
    let wt = |id: &str, from: &str| {
        launched_from(
            in_worktree(session(id, "/wt/lead", Some(1.)), "/wt/lead", "/repo", Some("lead")),
            from,
        )
    };
    let (lead, read) = (wt("lead", "/repo"), wt("read", "/wt/lead"));
    for sessions in [[lead.clone(), read.clone()], [read, lead]] {
        let list = worktrees(&[machine("a", [vec![main.clone()], sessions.to_vec()].concat())]);
        assert_eq!(
            parents(&list),
            HashMap::from([(key("a", "/wt/lead"), key("a", "/repo"))])
        );
    }
}

#[test]
fn a_worktree_whose_parent_is_not_listed_or_on_another_machine_stays_at_the_top() {
    let other = machine("b", vec![launched_from(session("x", "/x", Some(5.)), "/p")]);
    let mut machines = vec![other];
    machines.push(machine(
        "a",
        vec![
            in_worktree(session("p", "/p", Some(3.)), "/p", "/repo", Some("main")),
            launched_from(session("o", "/o", Some(2.)), "/gone"),
        ],
    ));
    let list = worktrees(&machines);
    let shown = rows(&list, &HashSet::new(), None);
    assert!(shown.iter().all(|r| r.depth == 0));
    assert!(parents(&list).is_empty());

    // Narrowed out, the parent leaves its child at the top.
    let list = family();
    let without_parent: Vec<_> = list.into_iter().skip(1).collect();
    let shown = rows(&without_parent, &HashSet::new(), None);
    assert_eq!(
        shape(&without_parent, &shown),
        [("child".into(), 0), ("grand".into(), 1)]
    );
}

#[test]
fn a_loop_of_worktrees_is_cut_at_one_link_and_none_is_lost() {
    let list = worktrees(&[machine(
        "a",
        vec![
            launched_from(session("1", "/one", Some(3.)), "/two"),
            launched_from(session("2", "/two", Some(2.)), "/one"),
            launched_from(session("3", "/self", Some(1.)), "/self"),
        ],
    )]);
    // The first of the loop in the list loses its parent; the other keeps it.
    let found = parents(&list);
    assert_eq!(found, HashMap::from([(key("a", "/two"), key("a", "/one"))]));
    let shown = rows(&list, &HashSet::new(), None);
    assert_eq!(
        shape(&list, &shown),
        [("one".into(), 0), ("two".into(), 1), ("self".into(), 0)]
    );
}

#[test]
fn a_folded_parent_hides_its_children_and_tells_that_one_of_them_waits() {
    let mut machines = vec![machine(
        "a",
        vec![
            in_worktree(session("p", "/p", Some(3.)), "/p", "/repo", Some("main")),
            launched_from(
                in_worktree(session("c", "/c", Some(2.)), "/c", "/repo", Some("child")),
                "/p",
            ),
            launched_from(
                in_worktree(session("g", "/g", Some(1.)), "/g", "/repo", Some("grand")),
                "/c",
            ),
        ],
    )];
    machines[0].sessions[2].status = SessionStatus::Waiting;
    let list = worktrees(&machines);
    let folded = HashSet::from([key("a", "/p")]);
    let shown = rows(&list, &folded, None);
    assert_eq!(shape(&list, &shown), [("main".into(), 0)]);
    assert!(shown[0].folded && shown[0].hidden_waiting);

    // Unfolded, the parent tells nothing: the child shows it.
    let shown = rows(&list, &HashSet::new(), None);
    assert!(!shown[0].hidden_waiting);
}

#[test]
fn a_folded_parent_still_shows_the_way_to_the_open_worktree() {
    let list = family();
    let folded = HashSet::from([key("a", "/p")]);
    let open = key("a", "/g");
    let shown = rows(&list, &folded, Some(&open));
    assert_eq!(
        shape(&list, &shown),
        [("main".into(), 0), ("child".into(), 1), ("grand".into(), 2)]
    );
    assert!(shown[0].folded);
    // Nothing else is hidden under it.
    assert!(!shown[0].hidden_waiting);
}

#[test]
fn a_registered_worktree_lends_its_branch_to_its_own_entry_after_the_sort_reorders_them() {
    // Listed older first: the sort puts "/r/new" before "/r/old".
    let mut m = machine(
        "a",
        vec![
            in_worktree(session("s1", "/r/old", Some(1.)), "/r/old", "/r", Some("old-session")),
            in_worktree(session("s2", "/r/new", Some(2.)), "/r/new", "/r", Some("new-session")),
        ],
    );
    m.repos = Some(vec![RegisteredRepo {
        path: "/r".into(),
        worktrees: vec![
            RepoWorktree {
                path: "/r/old".into(),
                branch: Some("old".into()),
            },
            RepoWorktree {
                path: "/r/new".into(),
                branch: Some("new".into()),
            },
        ],
        ..RegisteredRepo::default()
    }]);
    let list = worktrees(&[m]);
    let shown: Vec<(&str, Option<&str>)> = list.iter().map(|e| (e.path.as_str(), e.branch.as_deref())).collect();
    assert_eq!(shown, [("/r/new", Some("new")), ("/r/old", Some("old"))]);
    assert_eq!(titles(&list), ["new", "old"]);
}

#[test]
fn a_session_working_in_the_background_shows_as_working_unless_hibernated() {
    let mut s = session("s", "/w", None);
    assert_eq!(worktree::shown_status(&s), SessionStatus::Idle);
    s.background = vec![Default::default()];
    assert_eq!(worktree::shown_status(&s), SessionStatus::Busy);
    s.hibernation = Some("hibernated".into());
    assert_eq!(worktree::shown_status(&s), SessionStatus::Idle);
    s.hibernation = None;
    s.status = SessionStatus::Waiting;
    assert_eq!(worktree::shown_status(&s), SessionStatus::Waiting);
}

#[test]
fn removing_asks_first_when_it_stops_work_in_the_background_or_drops_inputs() {
    let mut s = session("s", "/w", None);
    assert!(!worktree::removal_asks(&s));
    s.background = vec![Default::default()];
    assert!(worktree::removal_asks(&s));
    s.background.clear();
    s.pending_inputs = 1;
    assert!(worktree::removal_asks(&s));
    s.pending_inputs = 0;
    s.status = SessionStatus::Waiting;
    assert!(worktree::removal_asks(&s));
    s.status = SessionStatus::Busy;
    assert!(worktree::removal_asks(&s));
}

/// The worktrees `/x`, `/y` and `/z`, the one used last first.
fn flat() -> Vec<worktree::WorktreeEntry> {
    worktrees(&[machine(
        "a",
        vec![
            session("x", "/x", Some(3.)),
            session("y", "/y", Some(2.)),
            session("z", "/z", Some(1.)),
        ],
    )])
}

fn keys(entries: &[worktree::WorktreeEntry]) -> Vec<String> {
    entries.iter().map(|e| e.key.clone()).collect()
}

fn ks(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| key("a", p)).collect()
}

#[test]
fn without_a_saved_order_the_list_keeps_its_own() {
    assert_eq!(keys(&arrange(flat(), &[])), ks(&["/x", "/y", "/z"]));
}

#[test]
fn the_saved_order_wins_and_a_worktree_it_lacks_comes_first_while_one_it_names_in_vain_is_left_out() {
    let saved = [ks(&["/z", "/gone", "/x"]), vec![]].concat();
    assert_eq!(keys(&arrange(flat(), &saved)), ks(&["/y", "/z", "/x"]));
}

#[test]
fn a_key_saved_twice_is_placed_at_its_first() {
    let saved = ks(&["/y", "/x", "/y"]);
    assert_eq!(keys(&arrange(flat(), &saved)), ks(&["/z", "/y", "/x"]));
}

#[test]
fn tabs_take_the_saved_order_and_those_it_lacks_come_last_in_the_order_they_started() {
    let ids = |ids: &[&str]| ids.iter().map(|&id| id.to_owned()).collect::<Vec<String>>();
    let arranged = |started: &[&str], saved: &[&str]| arrange_tabs(ids(started), &ids(saved), |id| id);
    assert_eq!(arranged(&["a", "b", "c"], &[]), ids(&["a", "b", "c"]));
    assert_eq!(arranged(&["a", "b", "c"], &["c", "a", "b"]), ids(&["c", "a", "b"]));
    // Started or forked since: last. Gone: left out. Saved twice: at its first.
    assert_eq!(
        arranged(&["a", "b", "n", "c", "m"], &["c", "gone", "a", "c", "b"]),
        ids(&["c", "a", "b", "n", "m"])
    );
}

#[test]
fn rows_not_shown_stay_where_they_were_when_the_shown_ones_are_put_in_another_order() {
    let all = ks(&["/a", "/b", "/c", "/d", "/e"]);
    assert_eq!(
        reorder_shown(&all, &ks(&["/e", "/a", "/c"])),
        ks(&["/e", "/b", "/a", "/d", "/c"])
    );
    assert_eq!(reorder_shown(&all, &all), all);
}

#[test]
fn a_row_nested_under_another_tells_which() {
    let list = family();
    let shown = rows(&list, &HashSet::new(), None);
    let under: Vec<_> = shown.iter().map(|r| r.under.map(|i| list[i].title())).collect();
    assert_eq!(under, [None, Some("main"), Some("child")]);
}

#[test]
fn what_is_saved_is_the_new_order_then_the_saved_keys_not_in_it_up_to_the_limit() {
    assert_eq!(
        remember_order(ks(&["/y", "/x"]), &ks(&["/x", "/gone", "/z"])),
        ks(&["/y", "/x", "/gone", "/z"])
    );
    let old: Vec<String> = (0..worktree::MAX_SAVED_ORDER).map(|i| format!("old{i}")).collect();
    let saved = remember_order(ks(&["/y", "/x"]), &old);
    assert_eq!(saved.len(), worktree::MAX_SAVED_ORDER);
    assert_eq!(saved[..3], [ks(&["/y", "/x"]), vec!["old0".to_owned()]].concat());
    // The ones shown are all kept, past the limit.
    let many: Vec<String> = (0..worktree::MAX_SAVED_ORDER + 5).map(|i| format!("w{i}")).collect();
    assert_eq!(remember_order(many.clone(), &old), many);
}

#[test]
fn a_session_with_a_profile_gets_no_worktree_row_and_leaves_the_others_as_they_are() {
    let chat = SessionInfo {
        profile: Some(SessionProfile::Chat),
        ..session("chat", "/data/chats/a", Some(9.))
    };
    let unknown = SessionInfo {
        profile: Some(SessionProfile::Unknown),
        ..session("other", "/data/chats/b", Some(9.))
    };
    let plain = session("plain", "/work", Some(1.));
    let with = worktrees(&[machine("m1", vec![chat, unknown, plain.clone()])]);
    let without = worktrees(&[machine("m1", vec![plain])]);
    assert_eq!(with, without);
    assert_eq!(with.len(), 1);
    assert_eq!(with[0].path, "/work");
}

#[test]
fn shift_selects_the_rows_between_the_two_pressed_either_way() {
    let shown = ks(&["/a", "/b", "/c", "/d"]);
    assert_eq!(
        worktree::range(&shown, &key("a", "/b"), &key("a", "/d")),
        ks(&["/b", "/c", "/d"])
    );
    assert_eq!(
        worktree::range(&shown, &key("a", "/c"), &key("a", "/a")),
        ks(&["/a", "/b", "/c"])
    );
    assert_eq!(worktree::range(&shown, &key("a", "/b"), &key("a", "/b")), ks(&["/b"]));
    // One that does not show selects nothing.
    assert!(worktree::range(&shown, &key("a", "/gone"), &key("a", "/b")).is_empty());
}

#[test]
fn replacing_in_the_names_shows_what_each_becomes() {
    use worktree::Renamed;
    let replace = |name: Option<&str>, label: &str, search: &str, replacement: &str| {
        worktree::rename_by_replacing(name, label, search, replacement)
    };
    // In the name given, or the branch without one; every place it is in.
    assert_eq!(
        replace(Some("fix-a-a"), "feat/x", "a", "b"),
        Renamed::Named("fix-b-b".into())
    );
    assert_eq!(
        replace(None, "feat/96-multi", "feat/", ""),
        Renamed::Named("96-multi".into())
    );
    // Not in it, or nothing to search: it stays.
    assert_eq!(replace(Some("main"), "x", "feat/", ""), Renamed::Unchanged);
    assert_eq!(replace(Some("main"), "x", "", "y"), Renamed::Unchanged);
    // What is left is trimmed; only spaces left take the name away, or leave the branch as it is.
    assert_eq!(replace(Some("wip foo"), "x", "foo", ""), Renamed::Named("wip".into()));
    assert_eq!(replace(Some("old"), "x", "old", " "), Renamed::Cleared);
    assert_eq!(replace(None, "feat/", "feat/", ""), Renamed::Unchanged);
    // Too long or with a control character: not sent, with why.
    let long = "あ".repeat(worktree::MAX_NAME);
    assert_eq!(replace(Some("a"), "x", "a", &long), Renamed::Named(long.clone()));
    assert_eq!(
        replace(Some("ab"), "x", "a", &long),
        Renamed::Refused {
            after: format!("{long}b"),
            error: "名前は60文字までです。".into()
        }
    );
    assert_eq!(
        replace(Some("a b"), "x", " ", "\n"),
        Renamed::Refused {
            after: "a\nb".into(),
            error: "名前に改行や制御文字は使えません。".into()
        }
    );
}

#[test]
fn a_worktree_with_sessions_is_kept_and_stays_listed_nested_as_it_was_once_they_are_gone() {
    let with_sessions = vec![machine(
        "m1",
        vec![
            session("p", "/proj", Some(2.)),
            launched_from(
                in_worktree(session("c", "/proj-wt", Some(3.)), "/proj-wt", "/proj", Some("feat")),
                "/proj",
            ),
        ],
    )];
    let kept = Kept::default().with(&worktrees(&with_sessions)).unwrap();
    assert_eq!(
        kept.worktrees.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        ["/proj-wt", "/proj"]
    );
    assert_eq!(kept.parents, [(key("m1", "/proj-wt"), "/proj".to_owned())]);
    assert_eq!(kept.with(&worktrees(&with_sessions)), None, "nothing new is kept again");

    // The sessions are gone; the working server is still listed.
    let without = vec![machine("m1", vec![])];
    assert!(worktrees(&without).is_empty());
    let listed = worktrees_with(&without, &kept);
    assert_eq!(
        listed
            .iter()
            .map(|e| (e.path.as_str(), e.label.as_str(), e.git))
            .collect::<Vec<_>>(),
        [("/proj-wt", "feat", true), ("/proj", "proj", false)]
    );
    assert!(listed.iter().all(|e| e.sessions.is_empty()));
    assert_eq!(
        parents(&listed),
        HashMap::from([(key("m1", "/proj-wt"), key("m1", "/proj"))]),
        "the child stays under its parent"
    );
}

#[test]
fn a_kept_worktree_is_left_out_off_its_working_server_under_a_registered_repository_and_once_forgotten() {
    let kept = Kept {
        worktrees: vec![
            Remembered {
                machine: "m1".into(),
                path: "/repo-wt".into(),
                label: "wt".into(),
                repo: Some("repo".into()),
                git: true,
                branch: Some("wt".into()),
                repo_folder: Some("/repo".into()),
            },
            Remembered {
                machine: "m1".into(),
                path: "/loose".into(),
                label: "loose".into(),
                repo: None,
                git: false,
                branch: None,
                repo_folder: None,
            },
            Remembered {
                machine: "gone".into(),
                path: "/elsewhere".into(),
                label: "elsewhere".into(),
                repo: None,
                git: false,
                branch: None,
                repo_folder: None,
            },
        ],
        parents: vec![],
    };
    let paths = |machines: &[MachineInfo], kept: &Kept| -> Vec<String> {
        worktrees_with(machines, kept).into_iter().map(|e| e.path).collect()
    };
    assert_eq!(paths(&[machine("m1", vec![])], &kept), ["/repo-wt", "/loose"]);

    // Its repository registered, git's list tells whether it is still there.
    let mut registered = machine("m1", vec![]);
    registered.repos = Some(vec![RegisteredRepo {
        path: "/repo".into(),
        worktrees: vec![],
        ..RegisteredRepo::default()
    }]);
    assert_eq!(paths(&[registered], &kept), ["/loose"]);

    // With a session again, it is listed once, as the session tells.
    let again = machine("m1", vec![session("s", "/loose", Some(1.))]);
    let listed = worktrees_with(&[again], &kept);
    assert_eq!(listed.iter().filter(|e| e.path == "/loose").count(), 1);
    assert_eq!(listed[0].sessions.len(), 1);

    let forgotten = kept.without(&[key("m1", "/loose")]).unwrap();
    assert_eq!(paths(&[machine("m1", vec![])], &forgotten), ["/repo-wt"]);
    assert_eq!(forgotten.without(&[key("m1", "/loose")]), None);
}

#[test]
fn the_newest_worktrees_are_kept_first_one_kept_is_updated_where_it_is_and_the_oldest_go_past_the_limit() {
    let at = |path: &str, branch: &str| in_worktree(session(path, path, Some(1.)), path, "/repo", Some(branch));
    let kept = Kept::default()
        .with(&worktrees(&[machine("m1", vec![at("/a", "a"), at("/b", "b")])]))
        .unwrap();
    let kept = kept
        .with(&worktrees(&[machine("m1", vec![at("/c", "c"), at("/b", "switched")])]))
        .unwrap();
    assert_eq!(
        kept.worktrees
            .iter()
            .map(|r| (r.path.as_str(), r.label.as_str()))
            .collect::<Vec<_>>(),
        [("/c", "c"), ("/a", "a"), ("/b", "switched")]
    );

    // gasho-web's `MAX` and `MAX_PARENTS` of `lib/remembered-worktrees.ts`.
    let many: Vec<SessionInfo> = (0..105)
        .map(|i| session(&format!("{i}"), &format!("/{i}"), Some(1.)))
        .collect();
    let kept = Kept::default().with(&worktrees(&[machine("m1", many)])).unwrap();
    assert_eq!(kept.worktrees.len(), 100);
    assert_eq!(kept.worktrees[0].path, "/0");

    let launched: Vec<SessionInfo> = (0..302)
        .map(|i| launched_from(session(&format!("{i}"), &format!("/{i}"), Some(1.)), "/root"))
        .collect();
    let kept = Kept::default().with(&worktrees(&[machine("m1", launched)])).unwrap();
    assert_eq!(kept.parents.len(), 300);
    assert_eq!(kept.parents[0].0, key("m1", "/2"), "the oldest go first");
}

/// gasho-web's `test/repo-menu.test.tsx`: the repository registered on mac, with two sessions in its worktree issue-1
/// and none in the others.
fn mac_with_gasho() -> MachineInfo {
    let in_repo = |id, path| in_worktree(session(id, path, Some(1.)), path, "/w/gasho", None);
    let mut m = machine(
        "mac",
        vec![
            in_repo("s1", "/w/issue-1"),
            in_repo("s2", "/w/issue-1"),
            in_worktree(session("s3", "/w/lib", Some(1.)), "/w/lib", "/w/lib", None),
        ],
    );
    m.name = "Mac".into();
    m.repos = Some(vec![gasho_repo()]);
    m
}

fn gasho_repo() -> RegisteredRepo {
    let worktree = |path: &str, branch: &str| RepoWorktree {
        path: path.into(),
        branch: Some(branch.into()),
    };
    RegisteredRepo {
        path: "/w/gasho".into(),
        worktrees: vec![
            worktree("/w/gasho", "main"),
            worktree("/w/issue-1", "feat/1"),
            worktree("/w/issue-2", "feat/2"),
        ],
        ..RegisteredRepo::default()
    }
}

#[test]
fn a_repository_can_be_taken_off_a_working_server_that_is_connected_and_has_it_registered() {
    assert_eq!(unregister_problem(&mac_with_gasho(), "/w/gasho"), None);
    let offline = MachineInfo {
        connected: false,
        ..mac_with_gasho()
    };
    assert_eq!(
        unregister_problem(&offline, "/w/gasho").as_deref(),
        Some("Mac はオフラインです。")
    );
    assert_eq!(
        unregister_problem(&mac_with_gasho(), "/w/lib").as_deref(),
        Some("Mac に登録していないリポジトリです。")
    );
    // gasho-web's `unregisterRepoProblem`: an older gasho-daemon, which tells no repositories, cannot take any off.
    let old = MachineInfo {
        repos: None,
        ..mac_with_gasho()
    };
    assert_eq!(
        unregister_problem(&old, "/w/gasho").as_deref(),
        Some("Mac の gasho-daemon は古いため、リポジトリの登録を外せません。gasho-daemon を更新してください。")
    );
}

#[test]
fn once_taken_off_its_worktrees_with_sessions_stay_and_those_without_leave_but_those_kept() {
    let plan = |machines: &[MachineInfo], kept: &Kept, machine: &str| {
        let p = unregister_plan(machines, kept, machine, "/w/gasho");
        (p.staying, p.sessions, p.leaving)
    };
    assert_eq!(plan(&[mac_with_gasho()], &Kept::default(), "mac"), (1, 2, 2));
    // A worktree kept since its sessions went comes back to the list.
    let kept_at = |path: &str, branch: &str| Kept {
        worktrees: vec![Remembered {
            machine: "mac".into(),
            path: path.into(),
            label: branch.into(),
            repo: None,
            git: true,
            branch: Some(branch.into()),
            repo_folder: Some("/w/gasho".into()),
        }],
        parents: vec![],
    };
    assert_eq!(
        plan(&[mac_with_gasho()], &kept_at("/w/issue-2", "feat/2"), "mac"),
        (1, 2, 1)
    );
    // One kept that git no longer lists shows again once taken off: the two without sessions still leave.
    assert_eq!(
        plan(&[mac_with_gasho()], &kept_at("/w/issue-9", "feat/9"), "mac"),
        (1, 2, 2)
    );
    // Another working server's repository of the same folder is not this one.
    let mut pc = machine("pc", vec![]);
    pc.repos = Some(vec![gasho_repo()]);
    assert_eq!(plan(&[mac_with_gasho(), pc], &Kept::default(), "pc"), (0, 0, 3));
}

#[test]
fn a_folded_category_counts_its_worktrees_that_wait_nested_ones_too() {
    let waiting = |s: SessionInfo| SessionInfo {
        status: SessionStatus::Waiting,
        ..s
    };
    let entries = worktrees(&[machine(
        "a",
        vec![
            in_worktree(waiting(session("s1", "/app", Some(3.))), "/app", "/app", None),
            in_worktree(
                waiting(launched_from(session("s2", "/app-wt", Some(2.)), "/app")),
                "/app-wt",
                "/app",
                None,
            ),
            in_worktree(session("s3", "/app-idle", Some(1.)), "/app-idle", "/app", None),
        ],
    )]);
    let parent_folded = HashSet::from([key("a", "/app")]);
    let groups = groups(
        Grouping::Repo,
        &entries,
        false,
        &["a\u{1f}/app".to_owned()],
        &parent_folded,
        None,
        no_manual(),
    );
    assert_eq!(groups[0].waiting, 2);
    assert!(groups[0].rows.is_empty());
}

#[test]
fn a_child_before_a_cycle_keeps_its_parent_and_only_the_first_member_is_cut() {
    let list = worktrees(&[machine(
        "m",
        vec![
            launched_from(session("child", "/child", None), "/b"),
            launched_from(session("a", "/a", None), "/b"),
            launched_from(session("b", "/b", None), "/a"),
        ],
    )]);
    assert_eq!(
        shape(&list, &rows(&list, &HashSet::new(), None)),
        [("a".into(), 0), ("b".into(), 1), ("child".into(), 2),]
    );
}

#[test]
fn the_deepest_git_folder_wins_at_component_boundaries_on_either_platform() {
    let list = worktrees(&[machine(
        "m",
        vec![
            in_worktree(session("repo", "/repo", None), "/repo/", "/repo", None),
            in_worktree(session("git", "/repo/a", None), "/repo/a", "/repo", None),
            session("plain", "/repo/a/b", None),
            launched_from(session("child", "/c", None), "/repo/a/b/src"),
            launched_from(session("other", "/d", None), "/repo/ab"),
            in_worktree(session("win", "C:\\repo", None), "C:\\repo\\", "C:\\repo", None),
            launched_from(session("w", "/w", None), "C:\\repo\\src"),
        ],
    )]);
    let found = parents(&list);
    for (child, parent) in [("/c", "/repo/a"), ("/d", "/repo/"), ("/w", "C:\\repo\\")] {
        assert_eq!(found[&key("m", child)], key("m", parent));
    }
}

// gasho-web's `isReactionFolder`: a folder kept while its session was not yet known as a Reaction's conversation.
#[test]
fn a_kept_folder_of_a_reaction_s_conversation_is_not_listed() {
    let machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1", "name": "box", "connected": true,
        "sessions": [
            {"sessionId": "c1", "cwd": "/state/reactions/a1", "managed": true, "status": "idle", "automationId": "a1"},
            {"sessionId": "c2", "cwd": "/chats/two", "managed": true, "status": "idle"}
        ],
        "automations": [
            {"id": "a1", "name": "ci-fix", "enabled": true, "chatSessionId": "c1"},
            {"id": "a2", "name": "review", "enabled": true, "chatSessionId": "c2"},
            {"id": "a3", "name": "tidy", "enabled": true}
        ]
    }))
    .unwrap();
    let kept = Kept {
        worktrees: [
            "/state/reactions/a1",
            // The conversation of a2, which only a2 tells yet.
            "/chats/two",
            // Beside another's conversation: a Reaction's removed since.
            "/state/reactions/gone",
            // Named for a Reaction.
            "/old/reactions/a3",
            "/old/reactions/notes",
            "/repo/a3",
            "/loose",
        ]
        .map(|path| Remembered {
            machine: "m1".into(),
            path: path.into(),
            label: basename(path).into(),
            repo: None,
            git: false,
            branch: None,
            repo_folder: None,
        })
        .into(),
        parents: vec![],
    };
    let listed: Vec<String> = worktrees_with(&[machine], &kept).into_iter().map(|e| e.path).collect();
    assert_eq!(listed, ["/old/reactions/notes", "/repo/a3", "/loose"]);
}

/// A `worktree.check` the window sent.
#[derive(Debug, Clone, PartialEq)]
struct Question {
    request_id: String,
    machine: String,
    paths: Vec<String>,
}

fn question(request_id: &str, machine: &str, paths: &[&str]) -> Question {
    Question {
        request_id: request_id.into(),
        machine: machine.into(),
        paths: paths.iter().map(|&path| path.into()).collect(),
    }
}

/// The window's part in forgetting the worktrees that are gone (4rtofl/Gasho.Epic#1082): what it keeps, and the
/// questions it sends as gasho-hub's messages come.
struct Window {
    machines: Machines,
    kept: Kept,
    questions: usize,
}

impl Window {
    /// Opened with the worktrees `rows`, each a working server and a folder in the repository /repo, kept in the
    /// settings.
    fn keeping(rows: &[(&str, &str)]) -> Self {
        let worktrees = rows.iter().map(|&(machine, path)| Remembered {
            machine: machine.into(),
            path: path.into(),
            label: basename(path).into(),
            repo: Some("repo".into()),
            git: true,
            branch: None,
            repo_folder: Some("/repo".into()),
        });
        Self {
            machines: Machines::default(),
            kept: Kept {
                worktrees: worktrees.collect(),
                parents: vec![],
            },
            questions: 0,
        }
    }

    /// Takes messages that came together, then does what `Root::ws_events` does after them. Returns what it asks.
    fn takes(&mut self, messages: &[Value]) -> Vec<Question> {
        for message in messages {
            self.machines.apply(serde_json::from_value(message.clone()).unwrap());
        }
        let Machines { list, checks, .. } = &mut self.machines;
        list.keep(self.kept.clone());
        if let Some(kept) = self.kept.with(list.worktrees()) {
            self.kept = kept;
        }
        list.keep(self.kept.clone());
        if let Some(kept) = self.kept.without(&checks.take_gone(list, list.kept())) {
            self.kept = kept;
        }
        list.keep(self.kept.clone());
        let mut asked = Vec::new();
        for (machine, paths) in checks.questions(list, list.kept()) {
            self.questions += 1;
            let request_id = format!("r{}", self.questions);
            checks.asked(&machine, request_id.clone(), paths.clone());
            asked.push(Question {
                request_id,
                machine,
                paths,
            });
        }
        asked
    }

    /// The worktrees kept, each after its working server.
    fn rows(&self) -> Vec<String> {
        let rows = self.kept.worktrees.iter();
        rows.map(|r| format!("{} {}", r.machine, r.path)).collect()
    }
}

/// A working server that answers `worktree.check`, with a session in each of `folders`.
fn server(id: &str, folders: &[&str]) -> Value {
    let sessions = folders
        .iter()
        .map(|folder| json!({"sessionId": folder, "cwd": folder, "managed": true, "status": "idle"}));
    json!({
        "id": id, "name": id, "connected": true, "canCheckWorktrees": true, "sessionsSeq": 1,
        "sessions": sessions.collect::<Vec<_>>(),
    })
}

/// `server` with `field` as `value`.
fn but(mut server: Value, field: &str, value: Value) -> Value {
    server[field] = value;
    server
}

fn offline(id: &str) -> Value {
    but(server(id, &[]), "connected", json!(false))
}

fn snapshot(servers: &[Value]) -> Value {
    json!({"type": "snapshot", "machines": servers})
}

fn told(server: Value) -> Value {
    json!({"type": "machine", "machine": server})
}

fn removed(machine: &str) -> Value {
    json!({"type": "worktree.removed", "machine": machine})
}

fn answered(question: &Question, result: Value) -> Value {
    json!({
        "type": "command.result", "requestId": question.request_id, "machine": question.machine, "result": result,
    })
}

fn gone(question: &Question, paths: &[&str]) -> Value {
    answered(question, json!({"ok": true, "gone": paths}))
}

#[test]
fn of_the_worktrees_asked_about_those_said_to_be_gone_are_forgotten_and_the_others_stay() {
    let mut window = Window::keeping(&[("m1", "/there"), ("m1", "/gone"), ("m1", "/busy")]);
    let first = window.takes(&[snapshot(&[server("m1", &["/busy"])])]);
    assert_eq!(first, [question("r1", "m1", &["/there", "/gone"])]);

    // /busy was not asked about, though it has no session by the time of the answer.
    let answer = gone(&first[0], &["/gone", "/busy", "/elsewhere"]);
    let next = window.takes(&[told(server("m1", &[])), answer]);
    assert_eq!(window.rows(), ["m1 /there", "m1 /busy"]);
    assert_eq!(next, [question("r2", "m1", &["/there", "/busy"])]);
    // Their folders are there: they stay without a session, and nothing more is asked.
    assert_eq!(window.takes(&[gone(&next[0], &[])]), []);
    assert_eq!(window.rows(), ["m1 /there", "m1 /busy"]);
}

#[test]
fn a_check_refused_failed_or_not_answered_in_time_forgets_nothing_and_is_not_repeated() {
    for result in [
        json!({"ok": false, "error": "no answer in time"}),
        json!({"ok": false, "gone": ["/a"]}),
        // Of a gasho-daemon that says nothing of them.
        json!({"ok": true}),
        json!({"ok": true, "gone": null}),
    ] {
        let mut window = Window::keeping(&[("m1", "/a")]);
        let asked = window.takes(&[snapshot(&[server("m1", &[])])]);
        assert_eq!(window.takes(&[answered(&asked[0], result.clone())]), [], "{result}");
        assert_eq!(window.rows(), ["m1 /a"], "{result}");
        // Its answer is over: it is not taken again.
        assert_eq!(window.takes(&[gone(&asked[0], &["/a"])]), []);
        assert_eq!(window.rows(), ["m1 /a"]);
        assert_eq!(window.takes(&[removed("m1")]), [question("r2", "m1", &["/a"])]);
    }
}

#[test]
fn a_worktree_a_session_came_to_since_it_was_asked_about_stays() {
    let mut window = Window::keeping(&[("m1", "/a")]);
    let first = window.takes(&[snapshot(&[server("m1", &[])])]);
    assert_eq!(window.takes(&[told(server("m1", &["/a"]))]), []);
    assert_eq!(window.takes(&[gone(&first[0], &["/a"])]), []);
    assert_eq!(window.rows(), ["m1 /a"]);

    // Come and gone again before the answer, in messages that came together: the answer may be of before it.
    let second = window.takes(&[told(server("m1", &[]))]);
    assert_eq!(second, [question("r2", "m1", &["/a"])]);
    let third = window.takes(&[
        told(server("m1", &["/a"])),
        told(server("m1", &[])),
        gone(&second[0], &["/a"]),
    ]);
    assert_eq!(window.rows(), ["m1 /a"]);
    assert_eq!(third, [question("r3", "m1", &["/a"])]);

    // Come right after the answer.
    assert_eq!(
        window.takes(&[gone(&third[0], &["/a"]), told(server("m1", &["/a"]))]),
        []
    );
    assert_eq!(window.rows(), ["m1 /a"]);
}

#[test]
fn a_worktree_with_a_session_started_outside_gasho_is_not_asked_about_until_it_ends() {
    let mut window = Window::keeping(&[("m1", "/a")]);
    let outside = json!([{"sessionId": "s", "cwd": "/a/sub", "managed": false,
        "worktree": {"path": "/a", "repo": "/repo"}}]);
    let busy = but(server("m1", &[]), "sessions", outside);
    assert_eq!(window.takes(&[snapshot(&[busy])]), []);
    assert_eq!(
        window.takes(&[told(server("m1", &[]))]),
        [question("r1", "m1", &["/a"])]
    );
}

#[test]
fn nothing_is_asked_of_a_working_server_offline_and_an_answer_from_before_it_was_is_not_used() {
    let mut window = Window::keeping(&[("m1", "/a")]);
    assert_eq!(window.takes(&[snapshot(&[offline("m1")])]), []);
    assert_eq!(window.takes(&[removed("m1")]), []);
    let first = window.takes(&[told(server("m1", &[]))]);
    assert_eq!(first, [question("r1", "m1", &["/a"])]);

    let answer = |question: &Question| gone(question, &["/a"]);
    assert_eq!(window.takes(&[told(offline("m1")), answer(&first[0])]), []);
    assert_eq!(window.rows(), ["m1 /a"]);
    let second = window.takes(&[told(server("m1", &[]))]);
    assert_eq!(second, [question("r2", "m1", &["/a"])]);
    assert_eq!(window.takes(&[answer(&first[0])]), []);
    assert_eq!(window.rows(), ["m1 /a"]);

    // Offline and back in messages that came together with the answer of before.
    let third = window.takes(&[told(offline("m1")), told(server("m1", &[])), answer(&second[0])]);
    assert_eq!(window.rows(), ["m1 /a"]);
    assert_eq!(third, [question("r3", "m1", &["/a"])]);
    // Offline right after the answer.
    assert_eq!(window.takes(&[answer(&third[0]), told(offline("m1"))]), []);
    assert_eq!(window.rows(), ["m1 /a"]);

    // Taken off gasho-hub, it is not asked either.
    assert_eq!(
        window.takes(&[told(server("m1", &[])), json!({"type": "machine.removed", "id": "m1"})]),
        []
    );
    assert_eq!(window.rows(), ["m1 /a"]);
}

#[test]
fn once_the_connection_to_gasho_hub_is_lost_nothing_is_asked_or_forgotten_until_the_next_snapshot() {
    let mut window = Window::keeping(&[("m1", "/a")]);
    let first = window.takes(&[snapshot(&[server("m1", &[])])]);
    window.machines.connection_lost();
    // The list is still that of the connection before.
    assert_eq!(window.takes(&[removed("m1"), gone(&first[0], &["/a"])]), []);
    assert_eq!(window.takes(&[told(server("m2", &[]))]), []);
    assert_eq!(window.rows(), ["m1 /a"]);

    let second = window.takes(&[snapshot(&[server("m1", &[])]), gone(&first[0], &["/a"])]);
    assert_eq!(window.rows(), ["m1 /a"]);
    assert_eq!(second, [question("r2", "m1", &["/a"])]);
    assert_eq!(window.takes(&[gone(&second[0], &["/a"])]), []);
    assert!(window.rows().is_empty());
}

#[test]
fn once_changes_of_the_sessions_were_missed_nothing_is_asked_or_forgotten_until_they_are_all_told_again() {
    let mut window = Window::keeping(&[("m1", "/a"), ("m2", "/a")]);
    let first = window.takes(&[snapshot(&[server("m1", &[]), server("m2", &[])])]);
    assert_eq!(first, [question("r1", "m1", &["/a"]), question("r2", "m2", &["/a"])]);
    let after_a_gap = |seq: u64| json!({"type": "machine.sessions", "machine": "m1", "seq": seq, "ids": ["/a", "/b"], "sessions": []});
    let answer = |question: &Question| gone(question, &["/a"]);

    // The one missed brought a session to /a: that is not known here yet, nor to the answer.
    assert_eq!(window.takes(&[after_a_gap(3), answer(&first[0])]), []);
    assert_eq!(window.rows(), ["m1 /a", "m2 /a"]);
    // Whatever else comes, it is asked nothing. The other working server goes on.
    let meanwhile = [
        removed("m1"),
        after_a_gap(4),
        told(server("m3", &[])),
        answer(&first[1]),
    ];
    assert_eq!(window.takes(&meanwhile), []);
    assert_eq!(window.rows(), ["m1 /a"]);
    assert_eq!(window.takes(&[told(server("m1", &["/a", "/b"]))]), []);
    let second = window.takes(&[told(server("m1", &["/b"]))]);
    assert_eq!(second, [question("r3", "m1", &["/a"])]);

    // Missed right after the answer.
    assert_eq!(window.takes(&[answer(&second[0]), after_a_gap(9)]), []);
    assert!(window.rows().contains(&"m1 /a".to_owned()));
    // Told again without a session there: that answer is still not used, and it is asked anew.
    let third = window.takes(&[told(server("m1", &["/b"])), answer(&second[0])]);
    assert_eq!(third, [question("r4", "m1", &["/a"])]);
    assert_eq!(window.takes(&[answer(&third[0])]), []);
    assert_eq!(window.rows(), ["m1 /b"]);
}

#[test]
fn an_answer_is_of_its_own_working_server_and_question_and_the_same_folder_elsewhere_stays() {
    let mut window = Window::keeping(&[("m1", "/a"), ("m2", "/a"), ("m3", "/a")]);
    let asked = window.takes(&[snapshot(&[server("m1", &[]), server("m2", &[]), offline("m3")])]);
    assert_eq!(asked, [question("r1", "m1", &["/a"]), question("r2", "m2", &["/a"])]);
    let mixed = question("r2", "m1", &[]);
    let unknown = question("r9", "m1", &[]);
    assert_eq!(window.takes(&[gone(&mixed, &["/a"]), gone(&unknown, &["/a"])]), []);
    assert_eq!(window.rows(), ["m1 /a", "m2 /a", "m3 /a"]);
    assert_eq!(window.takes(&[gone(&asked[0], &["/a"])]), []);
    assert_eq!(window.rows(), ["m2 /a", "m3 /a"]);
}

#[test]
fn the_worktrees_kept_in_the_settings_alone_are_asked_about_once_the_working_server_says_it_answers() {
    let mut window = Window::keeping(&[("m1", "/a"), ("m1", "/b")]);
    let hello = but(server("m1", &[]), "canCheckWorktrees", Value::Null);
    assert_eq!(window.takes(&[snapshot(std::slice::from_ref(&hello))]), []);
    let first = window.takes(&[told(server("m1", &[]))]);
    assert_eq!(first, [question("r1", "m1", &["/a", "/b"])]);
    // It connected anew, which gasho-hub tells by its capabilities alone.
    let second = window.takes(&[told(hello), told(server("m1", &[])), gone(&first[0], &["/a", "/b"])]);
    assert_eq!(second, [question("r2", "m1", &["/a", "/b"])]);
    assert_eq!(window.takes(&[gone(&second[0], &["/a", "/b"])]), []);
    assert!(window.rows().is_empty());
}

#[test]
fn a_working_server_that_does_not_say_it_answers_is_never_asked() {
    for can in [Value::Null, json!(false)] {
        let mut window = Window::keeping(&[("m1", "/a")]);
        let older = |folders: &[&str]| but(server("m1", folders), "canCheckWorktrees", can.clone());
        assert_eq!(window.takes(&[snapshot(&[older(&["/b"])])]), []);
        assert_eq!(window.takes(&[told(older(&[])), removed("m1")]), []);
        assert_eq!(window.rows(), ["m1 /b", "m1 /a"]);
    }
}

#[test]
fn the_sessions_and_the_word_of_a_removal_lead_to_the_same_whichever_comes_first() {
    let ended = json!({"type": "machine.sessions", "machine": "m1", "seq": 2, "ids": [], "sessions": []});
    for order in [[ended.clone(), removed("m1")], [removed("m1"), ended]] {
        for together in [true, false] {
            let mut window = Window::keeping(&[("m1", "/there")]);
            let opened = window.takes(&[snapshot(&[server("m1", &["/removed"])])]);
            assert_eq!(opened, [question("r1", "m1", &["/there"])]);
            assert_eq!(window.takes(&[gone(&opened[0], &[])]), []);

            let last = if together {
                window.takes(&order)
            } else {
                let early = window.takes(&order[..1]);
                assert_eq!(window.takes(&order[1..]), [], "one question at a time");
                // Answered before the folder went.
                window.takes(&[gone(&early[0], &[])])
            };
            assert_eq!(last.len(), 1);
            assert_eq!(last[0].paths, ["/removed", "/there"]);
            assert_eq!(window.takes(&[gone(&last[0], &["/removed"])]), []);
            assert_eq!(window.rows(), ["m1 /there"]);
        }
    }
}

#[test]
fn whatever_comes_while_a_question_waits_leads_to_one_more_once_it_is_answered() {
    let mut window = Window::keeping(&[("m1", "/a"), ("m2", "/a")]);
    let asked = window.takes(&[snapshot(&[server("m1", &["/b"]), server("m2", &[])])]);
    assert_eq!(asked.len(), 2);
    assert_eq!(window.takes(&[removed("m1"), removed("m1")]), []);
    assert_eq!(window.takes(&[told(server("m1", &[]))]), []);
    let again = window.takes(&[answered(&asked[0], json!({"ok": false}))]);
    assert_eq!(again, [question("r3", "m1", &["/b", "/a"])]);
    assert_eq!(window.takes(&[gone(&again[0], &[])]), []);
    assert_eq!(window.takes(&[gone(&asked[1], &[])]), []);
}

#[test]
fn a_worktree_of_a_registered_repository_is_left_to_git_s_list() {
    // The second row's repository is not known, and git lists its folder.
    let mut window = Window::keeping(&[("m1", "/a"), ("m1", "/b")]);
    window.kept.worktrees[1].repo_folder = None;
    let registered = but(
        server("m1", &[]),
        "repos",
        json!([{"path": "/repo", "worktrees": [{"path": "/repo"}, {"path": "/b"}]}]),
    );
    assert_eq!(window.takes(&[snapshot(std::slice::from_ref(&registered))]), []);
    // Registered since they were asked about.
    window.machines.connection_lost();
    let asked = window.takes(&[snapshot(&[server("m1", &[])])]);
    assert_eq!(asked, [question("r1", "m1", &["/a", "/b"])]);
    assert_eq!(window.takes(&[told(registered), gone(&asked[0], &["/a", "/b"])]), []);
    assert_eq!(window.rows(), ["m1 /a", "m1 /b"]);
}

#[test]
fn a_worktree_whose_repository_is_no_longer_registered_is_asked_about_once() {
    let with_repos = |repos: Value| but(server("m1", &[]), "repos", repos);
    let registered = with_repos(json!([{"path": "/repo", "worktrees": [{"path": "/repo"}]}]));
    let unregistered = with_repos(json!([]));
    let mut window = Window::keeping(&[("m1", "/a")]);
    // As it connects, gasho-daemon says that it answers before it tells its repositories: they are those of before.
    assert_eq!(window.takes(&[snapshot(std::slice::from_ref(&registered))]), []);
    let first = window.takes(&[told(unregistered.clone())]);
    assert_eq!(first, [question("r1", "m1", &["/a"])]);
    // Told the same again, before the answer and after it.
    assert_eq!(window.takes(&[told(unregistered.clone())]), []);
    assert_eq!(window.takes(&[gone(&first[0], &[])]), []);
    assert_eq!(window.takes(&[told(unregistered.clone())]), []);
    assert_eq!(window.rows(), ["m1 /a"]);

    // Registered for a while, in messages that came together, and once more before the answer.
    let while_registered = [told(registered), told(unregistered)];
    let second = window.takes(&while_registered);
    assert_eq!(second, [question("r2", "m1", &["/a"])]);
    assert_eq!(window.takes(&while_registered), []);
    let third = window.takes(&[gone(&second[0], &["/a"])]);
    assert_eq!(window.rows(), ["m1 /a"], "git may have made it again meanwhile");
    assert_eq!(third, [question("r3", "m1", &["/a"])]);
    assert_eq!(window.takes(&[gone(&third[0], &["/a"])]), []);
    assert!(window.rows().is_empty());
}

// gasho-hub refuses the whole question for one path that is not absolute or is over 1024 UTF-16 units, and for more than
// 100 paths (`validateCommand`).
#[test]
fn a_path_gasho_hub_does_not_take_is_left_out_of_the_question_and_stays_while_the_others_are_checked() {
    let longest = format!("/{}", "あ".repeat(1023));
    let too_long = format!("/{}😀", "a".repeat(1022));
    let refused = ["", "loose", "~/w", too_long.as_str()];
    let mut rows: Vec<(&str, &str)> = refused.iter().map(|&path| ("m1", path)).collect();
    rows.extend([("m1", "/a"), ("m1", longest.as_str())]);
    let mut window = Window::keeping(&rows);
    let asked = window.takes(&[snapshot(&[server("m1", &[])])]);
    assert_eq!(asked, [question("r1", "m1", &["/a", &longest])]);
    assert_eq!(window.takes(&[gone(&asked[0], &["/a", &longest])]), []);
    assert_eq!(window.rows(), refused.map(|path| format!("m1 {path}")));
    // None is left to ask about.
    assert_eq!(window.takes(&[removed("m1")]), []);

    let folders: Vec<String> = (0..=100).map(|i| format!("/{i}")).collect();
    let rows: Vec<(&str, &str)> = folders.iter().map(|folder| ("m1", folder.as_str())).collect();
    let mut window = Window::keeping(&rows);
    let asked = window.takes(&[snapshot(&[server("m1", &[])])]);
    assert_eq!(asked[0].paths, folders[..100]);
    // The one left out does not have them asked about over and over.
    assert_eq!(window.takes(&[gone(&asked[0], &[]), told(server("m1", &["/0"]))]), []);
}

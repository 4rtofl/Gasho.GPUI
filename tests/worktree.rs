use std::collections::{BTreeMap, HashMap, HashSet};

use gasho_gpui::state::{
    BackgroundTask, GitHubRepo, MachineInfo, PermissionRequestInfo, RegisteredRepo, RepoWorktree, SessionInfo,
    SessionParent, SessionProfile, SessionStatus, SessionWorktree, WorktreeHeading,
};
use gasho_gpui::worktree::grouping::{Grouping, Manual, OTHER, drop_order, groups};
use gasho_gpui::worktree::{
    self, Row, WorktreeStatus, arrange, basename, key, move_among, narrow, parents, remember_order, repo_choices, rows,
    siblings, to_restore, worktrees,
};

fn machine(id: &str, sessions: Vec<SessionInfo>) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: format!("{id}-name"),
        connected: true,
        sessions,
        ..MachineInfo::default()
    }
}

fn session(id: &str, cwd: &str, last: Option<f64>) -> SessionInfo {
    SessionInfo {
        session_id: id.into(),
        cwd: cwd.into(),
        status: SessionStatus::Idle,
        last_activity_at: last,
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

/// No headings made by hand: for the other groupings.
fn no_manual() -> Manual<'static> {
    Manual {
        headings: &[],
        order: &NO_ORDER,
    }
}

fn titles(entries: &[worktree::WorktreeEntry]) -> Vec<&str> {
    entries.iter().map(|e| e.title()).collect()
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
    assert_eq!(groups[2].description, "/r/app · a-name");
    assert_eq!(groups[4].title, "リポジトリの外");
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

    let narrowed = narrow(entries.clone(), &HashSet::from(["tool".to_owned()]));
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
    groups: &[gasho_gpui::worktree::grouping::Group],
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
    let manual = |order| Manual {
        headings: &headings,
        order,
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
        Manual {
            headings: &all,
            order: &none,
        },
    );
    assert_eq!(
        groups.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(),
        ["review", "doing", "removed"]
    );
}

fn groups_of(entries: &[worktree::WorktreeEntry], manual: Manual) -> Vec<gasho_gpui::worktree::grouping::Group> {
    groups(Grouping::Manual, entries, false, &[], &HashSet::new(), None, manual)
}

#[test]
fn manual_headings_are_shown_when_there_are_no_worktrees() {
    let headings = [heading("doing", "進行中"), heading("review", "レビュー待ち")];
    let groups = groups_of(
        &[],
        Manual {
            headings: &headings,
            order: &NO_ORDER,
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
        Manual {
            headings: &headings,
            order: &NO_ORDER,
        },
    );
    assert_eq!(
        shown(&groups, &entries),
        [("doing".to_owned(), vec!["/app".to_owned(), "/tool".to_owned()])]
    );
    assert_eq!(groups[0].rows[1].under, Some(0));
}

#[test]
fn a_dropped_row_takes_the_place_of_the_row_it_is_dropped_on() {
    let keys = |k: &[&str]| k.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>();
    let shown = keys(&["a", "b", "c"]);
    // Within its category, down and up.
    assert_eq!(drop_order(&shown, "a", Some("c")), Some(keys(&["b", "c", "a"])));
    assert_eq!(drop_order(&shown, "c", Some("a")), Some(keys(&["c", "a", "b"])));
    assert_eq!(drop_order(&shown, "b", Some("b")), None);
    // On its own heading: first.
    assert_eq!(drop_order(&shown, "c", None), Some(keys(&["c", "a", "b"])));
    assert_eq!(drop_order(&shown, "a", None), None);
    // From another category: before the row, or first on the heading, also an empty one.
    assert_eq!(drop_order(&shown, "x", Some("b")), Some(keys(&["a", "x", "b", "c"])));
    assert_eq!(drop_order(&shown, "x", None), Some(keys(&["x", "a", "b", "c"])));
    assert_eq!(drop_order(&[], "x", None), Some(keys(&["x"])));
    assert_eq!(drop_order(&shown, "x", Some("gone")), None);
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
    m.repos = vec![RegisteredRepo {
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
    }];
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

#[test]
fn narrowing_keeps_the_worktrees_of_the_repositories_picked_by_their_exact_name() {
    let github = |name: &str| GitHubRepo {
        owner: "o".into(),
        name: name.into(),
        url: String::new(),
    };
    let mut s1 = in_worktree(session("s1", "/r/a", Some(3.)), "/r/a", "/r/a", Some("main"));
    s1.github = Some(github("Gasho"));
    let mut s2 = in_worktree(session("s2", "/r/b", Some(2.)), "/r/b", "/r/b", Some("main"));
    s2.github = Some(github("Gasho.GPUI"));
    let mut s3 = in_worktree(session("s3", "/r/c", Some(1.)), "/r/c", "/r/c", Some("dev"));
    s3.github = Some(github("Other"));
    let s4 = session("s4", "/loose", Some(0.));
    let list = worktrees(&[machine("a", vec![s1, s2, s3, s4])]);
    assert_eq!(repo_choices(&list), ["Gasho", "Gasho.GPUI", "Other"]);

    assert_eq!(narrow(list.clone(), &HashSet::new()).len(), 4);
    let picked = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<HashSet<_>>();
    let one = narrow(list.clone(), &picked(&["Gasho"]));
    assert_eq!(one.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["/r/a"]);
    let two = narrow(list.clone(), &picked(&["Gasho.GPUI", "Other"]));
    assert_eq!(
        two.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(),
        ["/r/b", "/r/c"]
    );
    assert!(narrow(list, &picked(&["gasho"])).is_empty());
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
    m.repos = vec![RegisteredRepo {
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
    }];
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
fn dragging_a_row_onto_another_takes_its_place_and_the_others_make_room() {
    let all = ks(&["/x", "/y", "/z"]);
    let moved = |from: &str, to: &str| move_among(&all, &all, &key("a", from), &key("a", to));
    assert_eq!(moved("/z", "/x"), Some(ks(&["/z", "/x", "/y"])));
    assert_eq!(moved("/x", "/z"), Some(ks(&["/y", "/z", "/x"])));
    assert_eq!(moved("/x", "/y"), Some(ks(&["/y", "/x", "/z"])));
    assert_eq!(moved("/x", "/x"), None);
    assert_eq!(moved("/x", "/nowhere"), None);
}

#[test]
fn rows_not_shown_stay_where_they_were_when_the_shown_ones_are_moved() {
    let all = ks(&["/a", "/b", "/c", "/d", "/e"]);
    let shown = ks(&["/a", "/c", "/e"]);
    assert_eq!(
        move_among(&all, &shown, &key("a", "/e"), &key("a", "/a")),
        Some(ks(&["/e", "/b", "/a", "/d", "/c"]))
    );
}

#[test]
fn only_worktrees_under_the_same_parent_are_siblings() {
    let mut list = family();
    list.extend(worktrees(&[machine("a", vec![session("t", "/t", Some(0.))])]));
    let (p, c, g, t) = (key("a", "/p"), key("a", "/c"), key("a", "/g"), key("a", "/t"));
    assert_eq!(siblings(&list, &p), [p.clone(), t.clone()]);
    assert_eq!(siblings(&list, &t), [p, t]);
    assert_eq!(siblings(&list, &c), [c]);
    assert_eq!(siblings(&list, &g), [g]);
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

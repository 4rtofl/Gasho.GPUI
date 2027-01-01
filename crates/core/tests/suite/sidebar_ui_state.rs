// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the sidebar's list shows (4rtofl/Gasho.Epic#1883), without a window.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use gasho_gpui_core::i18n;
use gasho_gpui_core::sidebar_ui_state::{
    Dragged, HeldList, Placed, RowMark, SidebarInput, SidebarUiState, filter_label, grouping_name, groupings,
    heading_badge, heading_tip, list_title, row_badge, row_description, row_mark, row_tip,
};
use gasho_gpui_core::state::{
    GitHubRepo, MachineInfo, SessionInfo, SessionParent, SessionStatus, SessionWorktree, WorktreeHeading,
};
use gasho_gpui_core::worktree::grouping::{Grouping, Held, OTHER};
use gasho_gpui_core::worktree::{RepoChoice, WorktreeEntry, WorktreeStatus, key, worktrees};

/// What the sidebar keeps, which [`SidebarInput`] borrows.
struct Kept {
    worktrees: Arc<Vec<WorktreeEntry>>,
    headings: Option<Vec<WorktreeHeading>>,
    several: bool,
    grouping: Grouping,
    picked_repos: HashSet<String>,
    unnested: bool,
    folded: HashSet<String>,
    folded_groups: BTreeMap<Grouping, Vec<String>>,
    order: Vec<String>,
    group_order: BTreeMap<Grouping, Vec<String>>,
    row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    held: Option<HeldList>,
    placed: Vec<(String, Option<String>)>,
}

impl Kept {
    fn new(machines: &[MachineInfo], grouping: Grouping) -> Self {
        Self {
            worktrees: Arc::new(worktrees(machines)),
            headings: None,
            several: machines.len() > 1,
            grouping,
            picked_repos: HashSet::new(),
            unnested: false,
            folded: HashSet::new(),
            folded_groups: BTreeMap::new(),
            order: Vec::new(),
            group_order: BTreeMap::new(),
            row_order: BTreeMap::new(),
            held: None,
            placed: Vec::new(),
        }
    }

    fn input(&self) -> SidebarInput<'_> {
        SidebarInput {
            worktrees: &self.worktrees,
            headings: self.headings.as_deref(),
            several: self.several,
            grouping: self.grouping,
            picked_repos: &self.picked_repos,
            unnested: self.unnested,
            folded: &self.folded,
            folded_groups: &self.folded_groups,
            dragged: self.dragged(),
            held: self.held.as_ref(),
            placed: self
                .placed
                .iter()
                .map(|(key, heading)| Placed {
                    key,
                    heading: heading.as_deref(),
                })
                .collect(),
        }
    }

    fn dragged(&self) -> Dragged<'_> {
        Dragged {
            worktrees: &self.order,
            categories: &self.group_order,
            rows: &self.row_order,
        }
    }

    fn state(&self) -> SidebarUiState {
        self.state_with(None)
    }

    fn state_with(&self, open: Option<&str>) -> SidebarUiState {
        SidebarUiState::new(&self.input(), open.map(str::to_owned))
    }
}

/// A session in the worktree `path` of the repository in `/<repo>`, used last at `last`.
fn session(path: &str, repo: &str, last: f64) -> SessionInfo {
    SessionInfo {
        session_id: format!("s{path}"),
        cwd: path.into(),
        status: SessionStatus::Idle,
        last_activity_at: Some(last),
        managed: true,
        worktree: Some(SessionWorktree {
            path: path.into(),
            repo: format!("/{repo}"),
            branch: Some(format!("b{path}")),
        }),
        github: Some(GitHubRepo {
            owner: "o".into(),
            name: repo.into(),
            ..GitHubRepo::default()
        }),
        ..SessionInfo::default()
    }
}

fn started_from(s: SessionInfo, cwd: &str) -> SessionInfo {
    SessionInfo {
        launched_by: Some(SessionParent {
            session_id: "parent".into(),
            cwd: cwd.into(),
        }),
        ..s
    }
}

fn status(s: SessionInfo, status: SessionStatus) -> SessionInfo {
    SessionInfo { status, ..s }
}

fn machine(id: &str, sessions: Vec<SessionInfo>) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: format!("{id}-name"),
        connected: true,
        sessions,
        ..MachineInfo::default()
    }
}

/// /x1 and /x2 of the repository x, /y1 and /y2 of y; the one used last first: /x1, /y1, /x2, /y2.
fn four() -> Vec<MachineInfo> {
    vec![machine(
        "m",
        vec![
            session("/x1", "x", 4.),
            session("/y1", "y", 3.),
            session("/x2", "x", 2.),
            session("/y2", "y", 1.),
        ],
    )]
}

/// /child was started from /parent, and /other from neither.
fn family() -> Vec<MachineInfo> {
    vec![machine(
        "m",
        vec![
            session("/parent", "x", 3.),
            session("/other", "x", 2.),
            started_from(session("/child", "x", 1.), "/parent"),
        ],
    )]
}

fn k(path: &str) -> String {
    key("m", path)
}

fn ks(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| k(path)).collect()
}

/// The paths of the rows ungrouped.
fn paths(state: &SidebarUiState) -> Vec<&str> {
    assert!(state.groups.is_empty());
    (state.rows.iter())
        .map(|r| state.entries[r.index].path.as_str())
        .collect()
}

/// The categories, each with the paths of its rows.
fn grouped(state: &SidebarUiState) -> Vec<(&str, Vec<&str>)> {
    assert!(state.rows.is_empty());
    (state.groups.iter())
        .map(|g| {
            let rows = g.rows.iter().map(|r| state.entries[r.index].path.as_str());
            (g.id.as_str(), rows.collect())
        })
        .collect()
}

fn with_headings(mut kept: Kept) -> Kept {
    let heading = |id: &str, title: &str| WorktreeHeading {
        id: id.into(),
        title: title.into(),
    };
    kept.headings = Some(vec![heading("h1", "進行中"), heading("h2", "レビュー待ち")]);
    kept
}

// Grouping.

#[test]
fn ungrouped_the_worktrees_are_rows_the_one_used_last_first_and_not_copied() {
    let kept = Kept::new(&four(), Grouping::Flat);
    let state = kept.state();
    assert_eq!(paths(&state), ["/x1", "/y1", "/x2", "/y2"]);
    assert!(Arc::ptr_eq(&state.entries, &kept.worktrees));
    assert_eq!(
        (state.grouping, state.ordered, state.open),
        (Grouping::Flat, false, None)
    );
}

#[test]
fn grouped_the_worktrees_are_under_their_repository_or_state_and_not_copied() {
    let mut kept = Kept::new(&four(), Grouping::Repo);
    let (x, y) = (k("/x"), k("/y"));
    let state = kept.state();
    assert_eq!(
        grouped(&state),
        [(x.as_str(), vec!["/x1", "/x2"]), (y.as_str(), vec!["/y1", "/y2"])]
    );
    assert!(Arc::ptr_eq(&state.entries, &kept.worktrees));

    kept.grouping = Grouping::Status;
    assert_eq!(
        grouped(&kept.state())
            .into_iter()
            .filter(|(_, rows)| !rows.is_empty())
            .collect::<Vec<_>>(),
        [("idle", vec!["/x1", "/y1", "/x2", "/y2"])]
    );
}

#[test]
fn the_grouping_made_by_hand_falls_back_to_none_while_gasho_hub_keeps_no_headings() {
    let kept = Kept::new(&four(), Grouping::Manual);
    let state = kept.state();
    assert_eq!((state.grouping, state.manual_offered), (Grouping::Flat, false));
    assert_eq!(paths(&state), ["/x1", "/y1", "/x2", "/y2"]);

    let state = with_headings(kept).state();
    assert_eq!((state.grouping, state.manual_offered), (Grouping::Manual, true));
    assert_eq!(
        grouped(&state),
        [
            ("h1", vec![]),
            ("h2", vec![]),
            (OTHER, vec!["/x1", "/y1", "/x2", "/y2"])
        ]
    );
    // gasho-hub keeps headings, but there are none: 「その他」 alone.
    let mut kept = Kept::new(&four(), Grouping::Manual);
    kept.headings = Some(Vec::new());
    let state = kept.state();
    assert_eq!((state.grouping, state.groups.len()), (Grouping::Manual, 1));
}

#[test]
fn another_grouping_than_the_one_by_hand_is_shown_whether_or_not_there_are_headings() {
    for grouping in [Grouping::Flat, Grouping::Repo, Grouping::Status] {
        let kept = Kept::new(&four(), grouping);
        assert_eq!(kept.state().grouping, grouping);
        let state = with_headings(kept).state();
        assert_eq!((state.grouping, state.manual_offered), (grouping, true));
    }
}

#[test]
fn a_worktree_dropped_under_another_heading_shows_there_before_gasho_hub_answers() {
    let mut kept = with_headings(Kept::new(&four(), Grouping::Manual));
    kept.placed = vec![
        (k("/y1"), Some("h2".into())),
        (k("/x2"), Some("h1".into())),
        // One gone from the list since changes nothing.
        (k("/gone"), Some("h1".into())),
    ];
    assert_eq!(
        grouped(&kept.state()),
        [("h1", vec!["/x2"]), ("h2", vec!["/y1"]), (OTHER, vec!["/x1", "/y2"])]
    );
    // Dropped again, it is where it was dropped last: under 「その他」.
    kept.placed.push((k("/y1"), None));
    assert_eq!(
        grouped(&kept.state()),
        [("h1", vec!["/x2"]), ("h2", vec![]), (OTHER, vec!["/x1", "/y1", "/y2"])]
    );
    // The headings are of no other grouping.
    kept.grouping = Grouping::Flat;
    assert!(Arc::ptr_eq(&kept.state().entries, &kept.worktrees));
}

// Narrowing.

/// The repositories x of m1 and of m2, in the same folder, and y of m1.
fn two_servers() -> Vec<MachineInfo> {
    vec![
        machine("m1", vec![session("/x1", "x", 3.), session("/y1", "y", 2.)]),
        machine("m2", vec![session("/x1", "x", 1.)]),
    ]
}

#[test]
fn the_list_is_narrowed_to_the_repositories_picked_of_one_working_server_in_every_grouping() {
    let mut kept = Kept::new(&two_servers(), Grouping::Flat);
    let (x1, y1) = (key("m1", "/x"), key("m1", "/y"));
    let on = |state: &SidebarUiState| -> Vec<(String, String)> {
        (state.entries.iter())
            .map(|e| (e.machine_id.clone(), e.path.clone()))
            .collect()
    };
    let at = |machine: &str, path: &str| (machine.to_owned(), path.to_owned());

    kept.picked_repos = [x1.clone()].into();
    let state = kept.state();
    assert_eq!(on(&state), [at("m1", "/x1")]);
    assert_eq!(state.narrowed, HashSet::from([x1.clone()]));
    // All of them can still be picked, by name, then by their working server.
    let names: Vec<(&str, &str)> = (state.repos.iter())
        .map(|r| (r.name.as_str(), r.machine_name.as_str()))
        .collect();
    assert_eq!(names, [("x", "m1-name"), ("x", "m2-name"), ("y", "m1-name")]);

    kept.picked_repos.insert(y1.clone());
    assert_eq!(on(&kept.state()), [at("m1", "/x1"), at("m1", "/y1")]);

    let mut kept = with_headings(kept);
    for grouping in [Grouping::Repo, Grouping::Status, Grouping::Manual] {
        kept.grouping = grouping;
        let state = kept.state();
        assert_eq!(on(&state), [at("m1", "/x1"), at("m1", "/y1")], "{grouping:?}");
        assert_eq!(state.groups.iter().map(|g| g.rows.len()).sum::<usize>(), 2);
    }
}

#[test]
fn a_repository_picked_that_no_worktree_is_in_narrows_nothing() {
    let mut kept = Kept::new(&four(), Grouping::Flat);
    kept.picked_repos = ["gone".to_owned()].into();
    let state = kept.state();
    assert!(state.narrowed.is_empty());
    assert_eq!(paths(&state).len(), 4);

    kept.picked_repos.insert(k("/y"));
    let state = kept.state();
    assert_eq!(state.narrowed, HashSet::from([k("/y")]));
    assert_eq!(state.narrowed, kept.input().narrowed());
    assert_eq!(paths(&state), ["/y1", "/y2"]);
}

// Order.

#[test]
fn ungrouped_the_order_dragged_into_is_put_over_the_last_use_and_one_come_since_is_first() {
    let mut kept = Kept::new(&four(), Grouping::Flat);
    kept.order = ks(&["/y2", "/gone", "/x1", "/y1"]);
    let state = kept.state();
    assert_eq!(paths(&state), ["/x2", "/y2", "/x1", "/y1"]);
    assert!(state.ordered);
    // Narrowed, the rest keep that order.
    kept.picked_repos = [k("/y")].into();
    assert_eq!(paths(&kept.state()), ["/y2", "/y1"]);
    // Grouped, it is not the order of the categories' rows.
    kept.picked_repos.clear();
    kept.grouping = Grouping::Repo;
    let state = kept.state();
    assert!(!state.ordered);
    assert!(Arc::ptr_eq(&state.entries, &kept.worktrees));
    // All the worktrees are in it, whatever the grouping shown.
    let all: Vec<String> = kept.input().arranged().into_iter().map(|e| e.path).collect();
    assert_eq!(all, ["/x2", "/y2", "/x1", "/y1"]);
}

#[test]
fn each_grouping_has_its_own_order_of_categories_and_rows() {
    let mut kept = Kept::new(&four(), Grouping::Repo);
    let (x, y) = (k("/x"), k("/y"));
    kept.group_order = [(Grouping::Repo, vec![y.clone(), x.clone()])].into();
    kept.row_order = [(Grouping::Repo, [(x.clone(), ks(&["/x2", "/x1"]))].into())].into();
    let state = kept.state();
    assert_eq!(
        grouped(&state),
        [(y.as_str(), vec!["/y1", "/y2"]), (x.as_str(), vec!["/x2", "/x1"])]
    );
    assert!(state.ordered);
    kept.grouping = Grouping::Status;
    assert!(!kept.state().ordered);
}

#[test]
fn an_order_is_told_only_of_the_grouping_dragged_and_not_of_one_put_back() {
    let mut kept = Kept::new(&[], Grouping::Flat);
    let of = |kept: &Kept| {
        [Grouping::Flat, Grouping::Repo, Grouping::Status, Grouping::Manual].map(|g| kept.dragged().has_order(g))
    };
    assert_eq!(of(&kept), [false; 4]);
    kept.order = ks(&["/x1"]);
    kept.group_order = [(Grouping::Repo, vec!["r".into()]), (Grouping::Manual, vec![])].into();
    kept.row_order = [
        (Grouping::Status, [("idle".to_owned(), ks(&["/x1"]))].into()),
        (Grouping::Manual, BTreeMap::new()),
    ]
    .into();
    assert_eq!(of(&kept), [true, true, true, false]);
}

// Held.

/// [`four`] with /y2 used last, and /new come since.
fn four_later() -> Arc<Vec<WorktreeEntry>> {
    Arc::new(worktrees(&[machine(
        "m",
        vec![
            session("/x1", "x", 4.),
            session("/y1", "y", 3.),
            session("/x2", "x", 2.),
            status(session("/y2", "y", 9.), SessionStatus::Busy),
            session("/new", "x", 1.),
        ],
    )]))
}

#[test]
fn held_ungrouped_the_list_keeps_its_order_as_the_last_use_changes_until_it_is_let_go() {
    let mut kept = Kept::new(&four(), Grouping::Flat);
    let held = kept.input().hold();
    assert_eq!(
        held,
        HeldList {
            order: ks(&["/x1", "/y1", "/x2", "/y2"]),
            categories: None,
        }
    );
    kept.held = Some(held);
    kept.worktrees = four_later();
    assert_eq!(paths(&kept.state()), ["/new", "/x1", "/y1", "/x2", "/y2"]);
    kept.held = None;
    assert_eq!(paths(&kept.state()), ["/y2", "/x1", "/y1", "/x2", "/new"]);
}

#[test]
fn held_grouped_a_worktree_stays_in_its_category_as_its_state_changes_until_it_is_let_go() {
    let rows = |kept: &Kept| -> Vec<(String, Vec<String>)> {
        (grouped(&kept.state()).into_iter())
            .filter(|(_, rows)| !rows.is_empty())
            .map(|(id, rows)| (id.to_owned(), rows.into_iter().map(str::to_owned).collect()))
            .collect()
    };
    let is = |id: &str, paths: &[&str]| (id.to_owned(), paths.iter().map(|&p| p.to_owned()).collect::<Vec<_>>());
    let mut kept = Kept::new(&four(), Grouping::Status);
    kept.held = Some(kept.input().hold());
    kept.worktrees = four_later();
    assert_eq!(rows(&kept), [is("idle", &["/new", "/x1", "/y1", "/x2", "/y2"])]);
    kept.held = None;
    assert_eq!(
        rows(&kept),
        [is("busy", &["/y2"]), is("idle", &["/x1", "/y1", "/x2", "/new"])]
    );
}

#[test]
fn what_is_held_of_one_grouping_does_not_hold_another() {
    let mut kept = Kept::new(&four(), Grouping::Status);
    kept.held = Some(kept.input().hold());
    kept.worktrees = four_later();
    kept.grouping = Grouping::Repo;
    let (x, y) = (k("/x"), k("/y"));
    assert_eq!(
        grouped(&kept.state()),
        [
            (y.as_str(), vec!["/y2", "/y1"]),
            (x.as_str(), vec!["/x1", "/x2", "/new"])
        ]
    );
}

#[test]
fn the_list_is_held_with_the_rows_of_what_is_folded_and_as_narrowed_and_dragged() {
    let mut kept = Kept::new(&family(), Grouping::Repo);
    let x = k("/x");
    kept.folded_groups = [(Grouping::Repo, vec![x.clone()])].into();
    kept.folded = [k("/parent")].into();
    assert_eq!(grouped(&kept.state()), [(x.as_str(), vec![])]);
    let categories = |kept: &Kept| kept.input().hold().categories;
    let held = |id: &str, paths: &[&str]| Held {
        id: id.to_owned(),
        keys: ks(paths),
    };
    assert_eq!(
        categories(&kept),
        Some((Grouping::Repo, vec![held(&x, &["/parent", "/child", "/other"])]))
    );

    let mut kept = Kept::new(&four(), Grouping::Repo);
    let y = k("/y");
    kept.picked_repos = [y.clone()].into();
    kept.row_order = [(Grouping::Repo, [(y.clone(), ks(&["/y2", "/y1"]))].into())].into();
    assert_eq!(
        categories(&kept),
        Some((Grouping::Repo, vec![held(&y, &["/y2", "/y1"])]))
    );
    // The order ungrouped is that of all of them.
    assert_eq!(kept.input().hold().order, ks(&["/x1", "/y1", "/x2", "/y2"]));
}

#[test]
fn an_order_dragged_into_goes_over_the_one_held() {
    let mut kept = Kept::new(&four(), Grouping::Flat);
    kept.held = Some(kept.input().hold());
    kept.order = ks(&["/y2", "/y1", "/x2", "/x1"]);
    assert_eq!(paths(&kept.state()), ["/y2", "/y1", "/x2", "/x1"]);
}

// Nesting, folding and the worktree open.

#[test]
fn a_worktree_is_nested_under_the_one_it_was_started_from_unless_that_is_turned_off() {
    let shape = |state: &SidebarUiState| -> Vec<(String, usize)> {
        (state.rows.iter())
            .chain(state.groups.iter().flat_map(|g| &g.rows))
            .map(|r| (state.entries[r.index].path.clone(), r.depth))
            .collect()
    };
    let at = |path: &str, depth: usize| (path.to_owned(), depth);
    for grouping in [Grouping::Flat, Grouping::Repo] {
        let mut kept = Kept::new(&family(), grouping);
        assert_eq!(
            shape(&kept.state()),
            [at("/parent", 0), at("/child", 1), at("/other", 0)]
        );
        kept.unnested = true;
        assert_eq!(
            shape(&kept.state()),
            [at("/parent", 0), at("/other", 0), at("/child", 0)]
        );
        // What the working servers list stays as it is.
        assert!(kept.worktrees.iter().any(|e| e.launched_from.is_some()));
    }
}

#[test]
fn a_folded_worktree_hides_those_under_it_but_the_one_open() {
    let mut kept = Kept::new(&family(), Grouping::Flat);
    kept.folded = [k("/parent")].into();
    let state = kept.state();
    assert_eq!(paths(&state), ["/parent", "/other"]);
    assert!(state.rows[0].parent && state.rows[0].folded);
    assert_eq!(
        paths(&kept.state_with(Some(&k("/child")))),
        ["/parent", "/child", "/other"]
    );
}

#[test]
fn a_folded_category_shows_the_worktree_open_alone_and_each_grouping_folds_its_own() {
    let mut kept = Kept::new(&four(), Grouping::Repo);
    let (x, y) = (k("/x"), k("/y"));
    kept.folded_groups = [(Grouping::Repo, vec![x.clone()])].into();
    let state = kept.state();
    assert_eq!(
        grouped(&state),
        [(x.as_str(), vec![]), (y.as_str(), vec!["/y1", "/y2"])]
    );
    assert_eq!(state.groups.iter().map(|g| g.folded).collect::<Vec<_>>(), [true, false]);
    assert_eq!(grouped(&kept.state_with(Some(&k("/x2"))))[0], (x.as_str(), vec!["/x2"]));
    kept.grouping = Grouping::Status;
    assert!(kept.state().groups.iter().all(|g| !g.folded));
}

#[test]
fn a_worktree_open_that_the_list_does_not_show_is_none_of_its() {
    let mut kept = Kept::new(&four(), Grouping::Flat);
    assert_eq!(kept.state_with(Some(&k("/x1"))).open, Some(k("/x1")));
    assert_eq!(kept.state_with(Some(&k("/gone"))).open, None);
    kept.picked_repos = [k("/y")].into();
    assert_eq!(kept.state_with(Some(&k("/x1"))).open, None, "narrowed away");
}

#[test]
fn the_worktree_under_or_over_the_open_one_goes_through_the_categories_and_ends_at_their_ends() {
    let mut kept = Kept::new(&four(), Grouping::Repo);
    let from = |kept: &Kept, open: Option<&str>, step| {
        let open = open.map(k);
        kept.state_with(open.as_deref()).worktree_from(step).map(str::to_owned)
    };
    // As they show: /x1, /x2, /y1, /y2.
    assert_eq!(from(&kept, Some("/x2"), 1), Some(k("/y1")));
    assert_eq!(from(&kept, Some("/y1"), -1), Some(k("/x2")));
    assert_eq!(from(&kept, Some("/x1"), -1), None);
    assert_eq!(from(&kept, Some("/y2"), 1), None);
    assert_eq!(from(&kept, None, 1), Some(k("/x1")));
    assert_eq!(from(&kept, None, -1), Some(k("/y2")));
    // The rows of a folded category are passed over.
    kept.folded_groups = [(Grouping::Repo, vec![k("/x")])].into();
    assert_eq!(from(&kept, None, 1), Some(k("/y1")));
    kept.grouping = Grouping::Flat;
    assert_eq!(from(&kept, Some("/x1"), 1), Some(k("/y1")));
}

#[test]
fn with_no_worktree_there_is_no_row_but_the_headings_made_by_hand_stay() {
    for grouping in [Grouping::Flat, Grouping::Repo, Grouping::Status] {
        let state = Kept::new(&[], grouping).state();
        assert!(state.rows.is_empty() && state.groups.is_empty(), "{grouping:?}");
        assert_eq!((state.worktree_from(1), state.worktree_from(-1)), (None, None));
        assert!(state.repos.is_empty());
    }
    let state = with_headings(Kept::new(&[], Grouping::Manual)).state();
    assert_eq!(grouped(&state), [("h1", vec![]), ("h2", vec![])]);
}

#[test]
fn only_with_several_working_servers_does_a_heading_tell_its_own() {
    let descriptions = |machines: &[MachineInfo]| -> Vec<String> {
        let state = Kept::new(machines, Grouping::Repo).state();
        state.groups.into_iter().map(|g| g.description).collect()
    };
    assert_eq!(descriptions(&four()), ["", ""]);
    assert_eq!(descriptions(&two_servers()), ["m1-name", "m1-name", "m2-name"]);
}

// The words.

fn repo(name: &str) -> RepoChoice {
    RepoChoice {
        key: format!("key-{name}"),
        name: name.into(),
        machine_name: "box".into(),
    }
}

#[test]
fn the_title_and_the_menu_s_button_tell_what_the_list_is_narrowed_to_and_how_it_is_grouped() {
    let repos = [repo("a"), repo("b"), repo("c")];
    let none = HashSet::new();
    let picked = HashSet::from(["key-c".to_owned(), "key-a".to_owned()]);
    assert_eq!(list_title(&repos, &none), "worktree");
    assert_eq!(list_title(&repos, &picked), "worktree · a、c");
    let label = |narrowed, grouping| filter_label(&repos, narrowed, grouping);
    assert_eq!(label(&none, Grouping::Flat), "絞り込みと分け方");
    assert_eq!(label(&picked, Grouping::Flat), "絞り込みと分け方（絞り込み：a、c）");
    assert_eq!(
        label(&none, Grouping::Repo),
        "絞り込みと分け方（分け方：リポジトリごと）"
    );
    assert_eq!(
        label(&picked, Grouping::Manual),
        "絞り込みと分け方（絞り込み：a、c、分け方：手で決めた状態）"
    );
}

#[test]
fn the_words_are_in_the_language_of_the_screens() {
    let repos = [repo("a"), repo("b"), repo("c")];
    let picked = HashSet::from(["key-c".to_owned(), "key-a".to_owned()]);
    let mut kept = Kept::new(
        &[machine(
            "m",
            vec![status(session("/x1", "x", 1.), SessionStatus::Waiting)],
        )],
        Grouping::Repo,
    );
    kept.folded_groups = [(Grouping::Repo, vec![k("/x")])].into();
    i18n::use_language_on_this_thread(&i18n::ENGLISH);
    assert_eq!(list_title(&repos, &HashSet::new()), "Worktrees");
    assert_eq!(list_title(&repos, &picked), "Worktrees · a, c");
    assert_eq!(
        filter_label(&repos, &picked, Grouping::Repo),
        "Filter and group (filter: a, c, group by: Repository)"
    );
    let offline = entry(&[SessionStatus::Idle], false);
    assert_eq!(row_badge(&offline, false, false, false).as_deref(), Some("Offline"));
    assert_eq!(heading_tip(&kept.state().groups[0]), "x · 1 waiting");
}

#[test]
fn the_grouping_made_by_hand_is_offered_last_and_only_while_gasho_hub_keeps_headings() {
    let names = |manual| groupings(manual).map(grouping_name).collect::<Vec<_>>();
    assert_eq!(names(false), ["分けない", "リポジトリごと", "作業中・待機中"]);
    assert_eq!(
        names(true),
        ["分けない", "リポジトリごと", "作業中・待機中", "手で決めた状態"]
    );
}

/// The worktree of `sessions`, all in /x1.
fn entry(sessions: &[SessionStatus], connected: bool) -> WorktreeEntry {
    let machine = MachineInfo {
        connected,
        ..machine(
            "m",
            (sessions.iter().enumerate())
                .map(|(i, &of)| SessionInfo {
                    session_id: format!("s{i}"),
                    ..status(session("/x1", "x", 1.), of)
                })
                .collect(),
        )
    };
    worktrees(&[machine]).remove(0)
}

#[test]
fn a_row_is_marked_by_a_bell_then_by_its_most_pressing_session_and_by_an_error_only_at_rest() {
    use SessionStatus::{Busy, Idle, Waiting};
    let idle = entry(&[Idle], true);
    assert_eq!(row_mark(&idle, false, false), RowMark::Status(WorktreeStatus::Idle));
    assert_eq!(row_mark(&idle, false, true), RowMark::Failed);
    assert_eq!(row_mark(&idle, true, true), RowMark::Bell);
    for (other, shown) in [(Busy, WorktreeStatus::Busy), (Waiting, WorktreeStatus::Waiting)] {
        let entry = entry(&[Idle, other], true);
        assert_eq!(row_mark(&entry, false, true), RowMark::Status(shown));
        assert_eq!(row_mark(&entry, true, false), RowMark::Bell);
    }
    let offline = entry(&[Idle], false);
    assert_eq!(
        row_mark(&offline, false, false),
        RowMark::Status(WorktreeStatus::Unknown)
    );
    assert_eq!(row_mark(&offline, true, false), RowMark::Bell, "not read stays so");
    let empty = WorktreeEntry {
        sessions: Vec::new(),
        ..idle
    };
    assert_eq!(row_mark(&empty, false, false), RowMark::Status(WorktreeStatus::None));
}

#[test]
fn a_row_tells_its_removal_then_offline_then_that_it_waits_then_an_error() {
    let waiting = entry(&[SessionStatus::Waiting], true);
    let offline = entry(&[SessionStatus::Waiting], false);
    let idle = entry(&[SessionStatus::Idle], true);
    // (the worktree, one folded under it waits, an error stopped one, it is being removed)
    for (entry, hidden_waiting, failed, removing, badge) in [
        (&waiting, true, true, true, Some("削除中")),
        (&offline, true, true, true, Some("削除中")),
        (&offline, true, true, false, Some("オフライン")),
        (&waiting, false, true, false, Some("確認")),
        (&idle, true, true, false, Some("確認")),
        (&idle, false, true, false, Some("エラー")),
        (&idle, false, false, false, None),
    ] {
        assert_eq!(row_badge(entry, hidden_waiting, failed, removing).as_deref(), badge);
    }
}

#[test]
fn a_row_tells_its_repository_and_among_several_its_working_server_but_not_under_its_repository() {
    let entry = entry(&[SessionStatus::Idle], true);
    let tells = |entry: &WorktreeEntry, grouping, several| row_description(entry, grouping, several);
    for grouping in [Grouping::Flat, Grouping::Status, Grouping::Manual] {
        assert_eq!(tells(&entry, grouping, false).as_deref(), Some("x"));
        assert_eq!(tells(&entry, grouping, true).as_deref(), Some("x · m-name"));
    }
    assert_eq!(tells(&entry, Grouping::Repo, true), None);
    let outside = WorktreeEntry { repo: None, ..entry };
    assert_eq!(tells(&outside, Grouping::Flat, false), None);
    assert_eq!(tells(&outside, Grouping::Flat, true).as_deref(), Some("m-name"));
}

#[test]
fn under_the_pointer_a_row_tells_its_name_folded_to_icons_and_else_what_its_name_stands_in_for() {
    let plain = entry(&[SessionStatus::Idle], true);
    let named = WorktreeEntry {
        name: Some("検索の改善".into()),
        ..plain.clone()
    };
    assert_eq!(row_tip(&plain, Some("x"), false), None, "its branch shows already");
    assert_eq!(row_tip(&named, Some("x"), false).as_deref(), Some("ブランチ b/x1"));
    assert_eq!(row_tip(&plain, None, true).as_deref(), Some("b/x1"));
    assert_eq!(row_tip(&named, Some("x"), true).as_deref(), Some("検索の改善 · x"));
}

#[test]
fn a_folded_heading_counts_its_worktrees_that_wait_and_its_icon_tells_it_with_its_title() {
    let mut kept = Kept::new(
        &[
            machine(
                "m",
                vec![
                    status(session("/x1", "x", 3.), SessionStatus::Waiting),
                    status(session("/x2", "x", 2.), SessionStatus::Waiting),
                    session("/y1", "y", 1.),
                ],
            ),
            machine("n", vec![]),
        ],
        Grouping::Repo,
    );
    let open = kept.state();
    assert_eq!(open.groups[0].waiting, 2);
    assert_eq!(heading_badge(&open.groups[0]), None, "its rows tell it");

    kept.folded_groups = [(Grouping::Repo, vec![k("/x"), k("/y")])].into();
    let folded = kept.state();
    let told: Vec<_> = (folded.groups.iter())
        .map(|g| (heading_badge(g), heading_tip(g)))
        .collect();
    assert_eq!(
        told,
        [
            (Some("確認 2".to_owned()), "x · m-name · 確認 2".to_owned()),
            (None, "y · m-name".to_owned())
        ]
    );
}

#[test]
fn the_failure_tip_has_three_single_line_names_and_short_reasons() {
    use gasho_gpui_core::sidebar_ui_state::failed_badge_tip;
    use gasho_gpui_core::state::SidebarFailure;
    let item = |name: &str, reason: Option<String>| SidebarFailure {
        machine_id: "m".into(),
        session_id: name.into(),
        name: name.into(),
        reason,
        at: 0.,
    };
    let failures = [
        item("  first\n one ", Some(" disk\n  full ".into())),
        item("second", None),
        item("third", Some("長".repeat(121))),
        item("fourth", None),
    ];
    assert_eq!(failed_badge_tip(&[]), None);
    assert_eq!(failed_badge_tip(&failures[1..2]).as_deref(), Some("second"));
    assert_eq!(
        failed_badge_tip(&failures[..2]).as_deref(),
        Some("first one：disk full\nsecond")
    );
    let three = format!("first one：disk full\nsecond\nthird：{}…", "長".repeat(120));
    assert_eq!(failed_badge_tip(&failures[..3]).unwrap(), three);
    assert_eq!(failed_badge_tip(&failures).unwrap(), format!("{three}\nほか 1 件"));
}

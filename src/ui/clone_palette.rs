//! The clone dialog of the Beta feature clone-palette, as gasho-web's `components/clone-palette.tsx`: one box where the
//! repository, the folder it goes into and its name are picked in turn, each kept as a chip at the box's left (its ×
//! goes back to it, as Backspace in the empty box does); then the clone and the registration as they go, with the time
//! they have taken, and what can be done next. On Stable, the clone dialog's form ([`super::dialogs`]).
//!
//! Built as gasho-web builds it on EasyUI's Spotlight Search: a box over a list whose one highlight glides to the row
//! picked with ↑↓ or the mouse by framer-motion's spring 520/40/0.6 ([`Spring::GLIDE`]), Enter running it; EasyUI's
//! Skeleton while the repositories are read. The repositories are those each working server's `gh` can clone
//! (`repo.cloneable`), kept a minute ([`gasho_gpui::cloneable`]).

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::cloneable::{CloneableRepos, matching_repos};
use gasho_gpui::folders::{
    PickedRepo, PlaceWhy, child_path, daemon_at_least, folder_name_problem, place_choices, typed_repo,
};
use gasho_gpui::motion::{Spring, Tween, ease};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, Element, ElementId, Entity, FocusHandle, GlobalElementId,
    InspectorElementId, KeyDownEvent, LayoutId, MouseButton, Pixels, ScrollHandle, SharedString, Size, Task, Window,
    canvas, deferred, div, fill, point, prelude::*, px, rgb, rgba, size,
};

use super::anim::{
    self, Course, GroupHoverExt, HoverColors, HoverColorsExt, Slots, Timing, TransitionExt, motion_reduced,
};
use super::dialogs::{BACKDROP, Dialog, MODAL_PRIORITY};
use super::enter;
use super::icons::icon;
use super::input::TextInput;
use super::skeleton::{Round, skeleton};
use super::theme::{
    AMBER, AMBER_300, AMBER_400, EMERALD_400, FOREGROUND, MONO, MUTED_FG, RADIUS_2XL, RADIUS_LG, RED_300, RED_400,
    SURFACE, SURFACE_HOVER, SURFACE_RAISED, TwShadow, TwText, alpha, border,
};
use super::{CLONE_QUERY, LaunchPlacement, Live, Root, Screen};

/// The one colour besides black and greys: the mark of the row picked, what goes on, and the steps done (`ACCENT`).
pub(super) const ACCENT: u32 = EMERALD_400;
/// Tailwind's `neutral-600` and `neutral-700`.
pub(super) const NEUTRAL_600: u32 = 0x525252;
pub(super) const NEUTRAL_700: u32 = 0x404040;
/// The steps under the list.
pub(super) const STEPS: [&str; 4] = ["リポジトリ", "置き場所", "名前", "clone"];
const TYPE_TO_CLONE: &str = "owner/name か URL を入れると、そのまま clone できます。";
/// While the repositories are read: the widths of the two lines of each of the four rows of the skeleton.
pub(super) const SKELETON_WIDTHS: [[f32; 2]; 4] = [[0.46, 0.72], [0.38, 0.60], [0.52, 0.66], [0.34, 0.54]];

/// `w-[min(37.5rem,calc(100vw-1rem))]`.
pub(super) const WIDTH: f32 = 600.;
/// `sm:top-16`.
pub(super) const TOP: f32 = 64.;
/// The box's `min-h-[3.625rem]`.
pub(super) const BOX_HEIGHT: f32 = 58.;
/// The list's `sm:h-[23.75rem]`.
pub(super) const LIST_HEIGHT: f32 = 380.;
/// The steps' `h-10`.
pub(super) const STEPS_HEIGHT: f32 = 40.;
/// The list's `p-1.5` around its rows, which the highlight keeps from its sides too (`inset-x-1.5`).
pub(super) const PADDING: f32 = 6.;
/// How far from the list's edge ↑↓ leave the row they scroll to (`offsetTop - 4`).
const KEPT_IN: f32 = 4.;
/// The rows' and the highlight's `rounded-[10px]`.
pub(super) const ROW_RADIUS: f32 = 10.;
/// `text-[13px]`, on lines of `text-sm`'s ratio (`calc(1.25 / 0.875)`), which it takes from the dialog.
const TEXT_13: f32 = 13.;
const LINE_13: f32 = 13. * 1.25 / 0.875;
/// A chip coming in: `opacity: 0 → 1` in 0.18s by `"easeOut"`.
pub(super) const CHIP_IN: Tween = Tween::new(180, ease::FRAMER_EASE_OUT);

/// Where the clone goes: the working server and its folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Place {
    pub machine: String,
    pub machine_name: String,
    pub path: String,
}

/// Cloned or perhaps cloned, but not known to be registered: nothing is left to do but close (`Unfinished`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unfinished {
    pub title: String,
    pub path: String,
    pub reason: String,
    pub hint: String,
}

const REGISTER_HINT: &str = "絞り込みのメニューの「リポジトリを登録・解除…」から、このフォルダーを登録できます。";

/// Where the dialog is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Step {
    Repo,
    Place {
        repo: PickedRepo,
    },
    Name {
        repo: PickedRepo,
        place: Place,
    },
    /// Cloning (or with `registering`, registering) into `path`, since `since`; `request` is the answer waited for.
    Running {
        repo: PickedRepo,
        place: Place,
        path: String,
        since: Instant,
        registering: bool,
        request: String,
    },
    Done {
        repo: PickedRepo,
        place: Place,
        path: String,
    },
    Failed {
        repo: PickedRepo,
        place: Place,
        error: String,
    },
    Unregistered {
        repo: PickedRepo,
        place: Place,
        path: String,
        error: String,
    },
    /// The connection was lost while cloning (or with `registering`, registering).
    Lost {
        repo: PickedRepo,
        place: Place,
        unfinished: Unfinished,
        registering: bool,
    },
}

impl Step {
    /// The steps where the box is there to type in.
    pub(super) fn in_input(&self) -> bool {
        matches!(self, Self::Repo | Self::Place { .. } | Self::Name { .. })
    }

    fn repo(&self) -> Option<&PickedRepo> {
        match self {
            Self::Repo => None,
            Self::Place { repo }
            | Self::Name { repo, .. }
            | Self::Running { repo, .. }
            | Self::Done { repo, .. }
            | Self::Failed { repo, .. }
            | Self::Unregistered { repo, .. }
            | Self::Lost { repo, .. } => Some(repo),
        }
    }

    fn place(&self) -> Option<&Place> {
        match self {
            Self::Repo | Self::Place { .. } => None,
            Self::Name { place, .. }
            | Self::Running { place, .. }
            | Self::Done { place, .. }
            | Self::Failed { place, .. }
            | Self::Unregistered { place, .. }
            | Self::Lost { place, .. } => Some(place),
        }
    }

    /// Which of [`STEPS`] it is at.
    pub(super) fn current(&self) -> usize {
        match self {
            Self::Repo => 0,
            Self::Place { .. } => 1,
            Self::Name { .. } => 2,
            _ => 3,
        }
    }

    /// What the box says while it is empty.
    pub(super) fn placeholder(&self) -> &'static str {
        match self {
            Self::Repo => "clone するリポジトリ（owner/name か URL）",
            Self::Place { .. } => "置くフォルダーを探すか、/ から始まるパスを入れる",
            _ => "フォルダーの名前",
        }
    }

    /// What the box says once the clone has started.
    pub(super) fn status(&self) -> &str {
        match self {
            Self::Running { registering: false, .. } => "clone しています",
            Self::Running { registering: true, .. } => "登録しています",
            Self::Done { .. } => "終わりました",
            Self::Failed { .. } => "clone できませんでした",
            Self::Unregistered { .. } => "登録できませんでした",
            Self::Lost { unfinished, .. } => &unfinished.title,
            _ => "",
        }
    }
}

/// The dialog open.
pub struct ClonePalette {
    pub(super) step: Step,
    /// The row of those that do something that Enter runs.
    pub(super) active: usize,
    /// What the box held as the rows were last made: another text goes back to the first row.
    pub(super) seen: String,
    /// The working servers that could clone when their repositories were last asked for.
    pub(super) asked: Vec<String>,
    /// ↑↓ moved the row: the list scrolls it into view.
    pub(super) follow: Cell<bool>,
    pub(super) scroll: ScrollHandle,
    /// Where the keys go once the box has gone (the clone started).
    pub(super) list_focus: FocusHandle,
    /// Draws the time the clone has taken again each second.
    tick: Option<Task<()>>,
}

impl ClonePalette {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            step: Step::Repo,
            active: 0,
            seen: String::new(),
            asked: Vec::new(),
            follow: Cell::new(false),
            scroll: ScrollHandle::new(),
            list_focus: cx.focus_handle(),
            tick: None,
        }
    }

    /// While the clone or the registration goes on, it stays open, whatever is pressed.
    pub(super) fn busy(&self) -> bool {
        matches!(self.step, Step::Running { .. })
    }

    /// The connection to gasho-hub was lost: no answer comes to what was sent (`answerUnlessLost`).
    pub(super) fn connection_lost(&mut self) {
        if let Step::Running {
            repo,
            place,
            path,
            registering,
            ..
        } = &self.step
        {
            let unfinished = unfinished(path, *registering, false);
            self.step = Step::Lost {
                repo: repo.clone(),
                place: place.clone(),
                unfinished,
                registering: *registering,
            };
        }
    }
}

/// What is said when the answer of the clone (or with `registering`, the registration) of `path` cannot come: the
/// connection to gasho-hub was lost, or with `daemon_gone`, the working server's.
fn unfinished(path: &str, registering: bool, daemon_gone: bool) -> Unfinished {
    let between = if daemon_gone {
        " working server と Gasho サーバーの"
    } else {
        " Gasho サーバーとの"
    };
    if registering {
        Unfinished {
            title: "clone できましたが、登録できたか分かりません".into(),
            path: path.into(),
            reason: format!("登録の途中で{between}接続が切れました。"),
            hint: format!(
                "サイドバーの一覧に出ないときは、{}{REGISTER_HINT}",
                if daemon_gone {
                    "working server がつながってから、"
                } else {
                    ""
                }
            ),
        }
    } else {
        Unfinished {
            title: "clone できたか分かりません".into(),
            path: path.into(),
            reason: format!(
                "clone の途中で{between}接続が切れました。working server では clone が続いていることがあります。"
            ),
            hint: format!(
                "clone が終わると、このフォルダーができます。{}{REGISTER_HINT}",
                if daemon_gone {
                    "working server がつながったら、"
                } else {
                    ""
                }
            ),
        }
    }
}

/// gasho-daemon 0.10.0 clones (`canClone`).
pub(super) fn can_clone(m: &MachineInfo) -> bool {
    m.connected && daemon_at_least(m.daemon_version.as_deref(), 0, 10)
}

/// Why a working server cannot clone now (`cannotCloneWhy`).
fn cannot_clone_why(m: &MachineInfo) -> &'static str {
    if m.connected {
        "gasho-daemon が 0.10.0 より古い"
    } else {
        "オフライン"
    }
}

/// The folders Gasho knows on a working server: those Claude Code trusts, and its registered repositories and their
/// worktrees (`knownFolders`).
fn known(m: &MachineInfo, path: &str) -> bool {
    m.folders.iter().any(|f| f == path)
        || m.repos
            .iter()
            .any(|r| r.path == path || r.worktrees.iter().any(|w| w.path == path))
        || m.folder_repos.iter().flatten().any(|r| r.path == path)
}

fn place_why(why: PlaceWhy, count: usize) -> String {
    match why {
        PlaceWhy::Repos => format!("登録したリポジトリが {count} つあるフォルダー"),
        PlaceWhy::Holder => format!("信頼しているフォルダーが {count} つあるフォルダー"),
        PlaceWhy::Trusted => "Claude Code が信頼しているフォルダー".into(),
    }
}

/// A folder's path as two parts: the folders it is in, and its own name.
fn split(path: &str) -> (Option<String>, String) {
    match path.rfind('/') {
        Some(at) if at > 0 || path.len() > 1 => (Some(path[..=at].to_owned()), path[at + 1..].to_owned()),
        _ => (None, path.to_owned()),
    }
}

/// What a row that does something does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Action {
    PickRepo(PickedRepo),
    PickPlace(PickedRepo, Place),
    Start(PickedRepo, Place, String),
    StartSession(String, String),
    Again(PickedRepo),
    Register(PickedRepo, Place, String),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Icon {
    Repo,
    Folder,
    Server,
    Go,
    X,
}

impl Icon {
    fn name(self) -> &'static str {
        match self {
            Self::Repo => "book",
            Self::Folder => "folder",
            Self::Server => "server",
            Self::Go => "arrow-right",
            Self::X => "x",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StageState {
    Run,
    Ok,
    Fail,
    Warn,
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    Red,
    Amber,
    Plain,
}

/// A row of the list.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Row {
    Head {
        key: String,
        label: String,
        server: bool,
        right: Option<String>,
        dim: bool,
    },
    Item(Box<Item>),
    Skeleton {
        key: String,
        widths: [f32; 2],
    },
    Stage {
        key: String,
        state: StageState,
        label: String,
        mono: bool,
        since: Option<Instant>,
    },
    Note {
        key: String,
        text: String,
        mono: bool,
    },
    Box {
        key: String,
        tone: Tone,
        title: String,
        lines: Vec<(String, bool)>,
    },
}

impl Row {
    fn action(&self) -> Option<&Action> {
        match self {
            Self::Item(item) => item.action.as_ref(),
            _ => None,
        }
    }
}

/// A row that does something, or would (dimmed) if it could.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Item {
    pub key: String,
    pub icon: Icon,
    pub accent: bool,
    pub mono: bool,
    /// Quiet before `main`: the folders a folder is in, or a repository's owner.
    pub pre: Option<String>,
    pub main: String,
    pub sub: Option<String>,
    pub right: Option<String>,
    pub action: Option<Action>,
}

impl Item {
    fn new(key: impl Into<String>, icon: Icon, main: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            icon,
            accent: false,
            mono: false,
            pre: None,
            main: main.into(),
            sub: None,
            right: None,
            action: None,
        }
    }
}

fn head(key: impl Into<String>, label: impl Into<String>) -> Row {
    Row::Head {
        key: key.into(),
        label: label.into(),
        server: false,
        right: None,
        dim: false,
    }
}

fn note(key: &str, text: impl Into<String>, mono: bool) -> Row {
    Row::Note {
        key: key.into(),
        text: text.into(),
        mono,
    }
}

fn boxed(key: &str, tone: Tone, title: impl Into<String>, lines: Vec<(String, bool)>) -> Row {
    Row::Box {
        key: key.into(),
        tone,
        title: title.into(),
        lines,
    }
}

/// A repository's row: "owner/" quiet before its name.
fn repo_item(key: String, repo: PickedRepo, sub: Option<String>, right: Option<String>) -> Row {
    let (pre, main) = match repo.label.split_once('/') {
        Some((owner, rest)) => (Some(format!("{owner}/")), rest.to_owned()),
        None => (None, repo.label.clone()),
    };
    Row::Item(Box::new(Item {
        mono: true,
        pre,
        sub,
        right,
        action: Some(Action::PickRepo(repo)),
        ..Item::new(key, Icon::Repo, main)
    }))
}

/// The rows the dialog shows at `step`, the box holding `query`, with the working servers `machines` and the
/// repositories read of them, as gasho-web's makes them.
pub(super) fn rows(machines: &[MachineInfo], cloneable: &CloneableRepos, step: &Step, query: &str) -> Vec<Row> {
    let usable: Vec<&MachineInfo> = machines.iter().filter(|m| can_clone(m)).collect();
    let mut rows = Vec::new();
    if step.in_input() && usable.is_empty() {
        rows.push(boxed(
            "none",
            Tone::Plain,
            "clone できる working server がありません",
            vec![(
                "接続していて、gasho-daemon が 0.10.0 以上の working server が必要です。".into(),
                false,
            )],
        ));
        if !machines.is_empty() {
            rows.push(head("servers", "working server"));
        }
        for m in machines {
            rows.push(Row::Item(Box::new(Item {
                right: Some(cannot_clone_why(m).into()),
                ..Item::new(format!("server:{}", m.id), Icon::Server, m.name.clone())
            })));
        }
        return rows;
    }
    match step {
        Step::Repo => {
            let typed = typed_repo(query);
            let typed = typed.filter(|t| {
                !cloneable
                    .repos
                    .iter()
                    .any(|r| format!("{}/{}", r.owner, r.name).to_lowercase() == t.label.to_lowercase())
            });
            let typed_row = |typed: &PickedRepo| {
                repo_item(
                    "typed".into(),
                    typed.clone(),
                    Some("入れたとおりに clone します".into()),
                    None,
                )
            };
            if cloneable.loading {
                rows.extend(typed.as_ref().map(typed_row));
                rows.push(Row::Head {
                    key: "mine".into(),
                    label: "GitHub のあなたのリポジトリ".into(),
                    server: false,
                    right: Some("読み込んでいます".into()),
                    dim: false,
                });
                for (i, widths) in SKELETON_WIDTHS.iter().enumerate() {
                    rows.push(Row::Skeleton {
                        key: format!("skeleton:{i}"),
                        widths: *widths,
                    });
                }
            } else if let Some(error) = &cloneable.error {
                rows.extend(typed.as_ref().map(typed_row));
                rows.push(boxed(
                    "listfail",
                    Tone::Plain,
                    "候補を取れませんでした",
                    vec![(TYPE_TO_CLONE.into(), false), (error.clone(), true)],
                ));
            } else {
                let shown = matching_repos(&cloneable.repos, query);
                rows.push(head(
                    "mine",
                    if query.trim().is_empty() {
                        "GitHub のあなたのリポジトリ"
                    } else {
                        "一致するリポジトリ"
                    },
                ));
                rows.extend(typed.as_ref().map(typed_row));
                for r in &shown {
                    let full = format!("{}/{}", r.owner, r.name);
                    let picked = PickedRepo {
                        spec: full.clone(),
                        label: full.clone(),
                        folder: Some(r.name.clone()),
                    };
                    rows.push(repo_item(
                        format!("repo:{full}"),
                        picked,
                        r.description.clone(),
                        r.language.clone(),
                    ));
                }
                if typed.is_none() && shown.is_empty() {
                    rows.push(note(
                        "nomatch",
                        format!("一致するリポジトリがありません。{TYPE_TO_CLONE}"),
                        false,
                    ));
                }
            }
        }
        Step::Place { repo } => {
            let typed = query.trim();
            let place = |m: &MachineInfo, path: String| Place {
                machine: m.id.clone(),
                machine_name: m.name.clone(),
                path,
            };
            if typed.starts_with('/') {
                let trimmed = typed.trim_end_matches('/');
                let path = if trimmed.is_empty() { "/" } else { trimmed };
                rows.push(head("typed", "入れたフォルダー"));
                for m in &usable {
                    let picked = place(m, path.to_owned());
                    rows.push(Row::Item(Box::new(Item {
                        mono: true,
                        sub: Some(m.name.clone()),
                        action: Some(Action::PickPlace(repo.clone(), picked)),
                        ..Item::new(format!("typed:{}", m.id), Icon::Folder, path)
                    })));
                }
            }
            let q = gasho_gpui::palette::fold(typed);
            let mut offered = 0;
            for m in &usable {
                let repos: Vec<&str> = m.repos.iter().map(|r| r.path.as_str()).collect();
                let choices: Vec<_> = place_choices(&m.folders, &repos)
                    .into_iter()
                    .filter(|c| gasho_gpui::palette::fold(&c.path).contains(&q))
                    .collect();
                if choices.is_empty() {
                    continue;
                }
                offered += choices.len();
                rows.push(Row::Head {
                    key: format!("server:{}", m.id),
                    label: m.name.clone(),
                    server: true,
                    right: None,
                    dim: false,
                });
                for c in choices {
                    let (pre, main) = split(&c.path);
                    let picked = place(m, c.path.clone());
                    let why = place_why(c.why, c.count);
                    rows.push(Row::Item(Box::new(Item {
                        mono: true,
                        pre,
                        sub: Some(why),
                        action: Some(Action::PickPlace(repo.clone(), picked)),
                        ..Item::new(format!("place:{}:{}", m.id, c.path), Icon::Folder, main)
                    })));
                }
            }
            if offered == 0 && !typed.starts_with('/') {
                rows.push(note(
                    "noplace",
                    "一致するフォルダーがありません。/ から始まるパスを入れると、そのフォルダーに clone できます。",
                    false,
                ));
            }
            for m in machines.iter().filter(|m| !can_clone(m)) {
                rows.push(Row::Head {
                    key: format!("off:{}", m.id),
                    label: m.name.clone(),
                    server: true,
                    right: Some(format!("{}のため、いまは clone できません", cannot_clone_why(m))),
                    dim: true,
                });
            }
        }
        Step::Name { repo, place } => {
            let name = query;
            let target = child_path(&place.path, name);
            let m = machines.iter().find(|m| m.id == place.machine);
            let problem = match m {
                Some(m) if can_clone(m) => folder_name_problem(name).map(str::to_owned).or_else(|| {
                    known(m, &target).then(|| "このフォルダーはもうあります。別の名前にしてください。".to_owned())
                }),
                _ => Some(format!(
                    "{} では、いま clone できません（{}）。置き場所を選び直してください。",
                    place.machine_name,
                    m.map_or("オフライン", cannot_clone_why)
                )),
            };
            rows.push(head("at", "clone する場所"));
            let pre = if place.path == "/" {
                "/".to_owned()
            } else {
                format!("{}/", place.path.trim_end_matches('/'))
            };
            let start = problem
                .is_none()
                .then(|| Action::Start(repo.clone(), place.clone(), name.to_owned()));
            let icon = if problem.is_some() { Icon::Folder } else { Icon::Go };
            rows.push(Row::Item(Box::new(Item {
                accent: problem.is_none(),
                mono: true,
                pre: Some(pre),
                sub: Some(format!("{} を {} に clone します", repo.label, place.machine_name)),
                action: start,
                ..Item::new("target", icon, if name.is_empty() { "…" } else { name })
            })));
            if let Some(problem) = problem {
                rows.push(boxed("problem", Tone::Red, problem, vec![]));
            }
        }
        _ => {
            let (s1, s2) = match step {
                Step::Running { registering: false, .. } => (StageState::Run, StageState::Wait),
                Step::Running { registering: true, .. } => (StageState::Ok, StageState::Run),
                Step::Done { .. } => (StageState::Ok, StageState::Ok),
                Step::Failed { .. } => (StageState::Fail, StageState::Wait),
                Step::Unregistered { .. } => (StageState::Ok, StageState::Fail),
                Step::Lost { registering: false, .. } => (StageState::Warn, StageState::Wait),
                _ => (StageState::Ok, StageState::Warn),
            };
            let repo = step.repo().cloned().unwrap_or_else(|| PickedRepo {
                spec: String::new(),
                label: String::new(),
                folder: None,
            });
            let since = match step {
                Step::Running {
                    since,
                    registering: false,
                    ..
                } => Some(*since),
                _ => None,
            };
            rows.push(Row::Stage {
                key: "clone".into(),
                state: s1,
                label: format!("gh repo clone {}", repo.label),
                mono: true,
                since,
            });
            rows.push(Row::Stage {
                key: "register".into(),
                state: s2,
                label: "サイドバーに出るように登録".into(),
                mono: false,
                since: None,
            });
            if matches!(step, Step::Running { .. }) {
                rows.push(note(
                    "wait",
                    "大きいリポジトリでは最長 10 分かかります。終わるまで、この画面は閉じられません。",
                    false,
                ));
            }
            let close = || {
                Row::Item(Box::new(Item {
                    action: Some(Action::Close),
                    ..Item::new("close", Icon::X, "閉じる")
                }))
            };
            match step {
                Step::Done { place, path, .. } => {
                    rows.push(note("path", path.clone(), true));
                    let start = Action::StartSession(place.machine.clone(), path.clone());
                    rows.push(Row::Item(Box::new(Item {
                        accent: true,
                        action: Some(start),
                        ..Item::new("start", Icon::Go, "ここでセッションを始める")
                    })));
                    rows.push(close());
                }
                Step::Failed { error, .. } => {
                    rows.push(boxed(
                        "failed",
                        Tone::Red,
                        "clone できませんでした",
                        vec![(error.clone(), true)],
                    ));
                    let again = Action::Again(repo.clone());
                    rows.push(Row::Item(Box::new(Item {
                        action: Some(again),
                        ..Item::new("again", Icon::Repo, "リポジトリを選び直す")
                    })));
                    rows.push(close());
                }
                Step::Unregistered { place, path, error, .. } => {
                    rows.push(boxed(
                        "unregistered",
                        Tone::Amber,
                        "clone できましたが、登録できませんでした",
                        vec![(path.clone(), true), (error.clone(), false)],
                    ));
                    let register = Action::Register(repo.clone(), place.clone(), path.clone());
                    rows.push(Row::Item(Box::new(Item {
                        accent: true,
                        action: Some(register),
                        ..Item::new("register", Icon::Go, "もう一度登録する")
                    })));
                    rows.push(close());
                }
                Step::Lost { unfinished: u, .. } => {
                    rows.push(boxed(
                        "lost",
                        Tone::Amber,
                        u.title.clone(),
                        vec![
                            (u.path.clone(), true),
                            (u.reason.clone(), false),
                            (u.hint.clone(), false),
                        ],
                    ));
                    rows.push(close());
                }
                _ => {}
            }
        }
    }
    rows
}

/// The rows that do something, in order: ↑↓ go through them.
pub(super) fn actions(rows: &[Row]) -> Vec<&Action> {
    rows.iter().filter_map(Row::action).collect()
}

/// The machines' list, the palette and the repositories read, from the screen.
fn palette_of(live: &Live) -> Option<&ClonePalette> {
    match &live.dialog {
        Some(Dialog::ClonePalette(d)) => Some(d),
        _ => None,
    }
}

fn usable_ids(live: &Live) -> Vec<String> {
    live.machines
        .list
        .iter()
        .filter(|m| can_clone(m))
        .map(|m| m.id.clone())
        .collect()
}

fn repos_of(live: &Live) -> CloneableRepos {
    let ids = usable_ids(live);
    live.cloneable
        .repos(&ids.iter().map(String::as_str).collect::<Vec<_>>())
}

impl Root {
    fn clone_palette_mut(&mut self) -> Option<&mut ClonePalette> {
        match &mut self.screen {
            Screen::Connected(live) => match &mut live.dialog {
                Some(Dialog::ClonePalette(d)) => Some(d),
                _ => None,
            },
            _ => None,
        }
    }

    /// Opens the clone palette at the repository, its box empty, and reads the repositories of the working servers.
    pub(super) fn open_clone_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.live_mut().is_none_or(|live| live.modal_busy()) {
            return;
        }
        let opener = self.dialog_opener_now(window, cx);
        let palette = ClonePalette::new(cx);
        self.set_value(CLONE_QUERY, "", cx);
        self.open_dialog(Dialog::ClonePalette(palette), cx);
        self.dialog_opener = opener;
        self.clone_palette_frame(cx);
        window.focus(&self.focus(CLONE_QUERY, cx), cx);
        cx.notify();
    }

    /// Reads the repositories of every working server that can clone, unless they are read or were read within the
    /// minute: as the palette opens, and as another working server can clone.
    fn load_cloneable(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let now = Instant::now();
        let wanted: Vec<String> = usable_ids(live)
            .into_iter()
            .filter(|m| live.cloneable.wants(m, now))
            .collect();
        for machine in wanted {
            let request_id = self.request_id();
            let Some(live) = self.live_mut() else {
                return;
            };
            let sent = live.send(&ClientToHub::RepoCloneable {
                request_id: request_id.clone(),
                machine: machine.clone(),
            });
            match sent {
                Ok(()) => live.cloneable.sent(&machine, request_id),
                Err(e) => {
                    live.cloneable.sent(&machine, request_id.clone());
                    live.cloneable.answered(&request_id, Err(e.to_string()), now);
                }
            }
        }
        cx.notify();
    }

    /// What the palette follows of the screen before it is drawn: the working servers that can clone (their
    /// repositories are read), the text of the box (another goes back to the first row), what it says while empty, and
    /// the time the clone takes.
    pub(super) fn clone_palette_frame(&mut self, cx: &mut Context<Self>) {
        let query = self.value(CLONE_QUERY, cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let usable = usable_ids(live);
        let offline = usable.is_empty();
        let Some(Dialog::ClonePalette(d)) = &mut live.dialog else {
            return;
        };
        let placeholder = d.step.placeholder();
        let ask = d.asked != usable;
        if ask {
            d.asked = usable;
        }
        if d.seen != query {
            d.seen = query;
            d.active = 0;
            d.scroll.set_offset(point(px(0.), px(0.)));
        }
        let running = d.busy();
        if running != d.tick.is_some() {
            d.tick = running.then(|| {
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        if this.update(cx, |_, cx| cx.notify()).is_err() {
                            return;
                        }
                    }
                })
            });
        }
        self.inputs[CLONE_QUERY].update(cx, |input, cx| {
            input.set_placeholder(placeholder, cx);
            input.set_read_only(offline);
        });
        if ask {
            self.load_cloneable(cx);
        }
    }

    /// Goes to `step`, the box holding `typed`, at its first row.
    fn clone_palette_go(&mut self, step: Step, typed: &str, window: &mut Window, cx: &mut Context<Self>) {
        let in_input = step.in_input();
        let Some(d) = self.clone_palette_mut() else {
            return;
        };
        d.step = step;
        d.active = 0;
        d.seen = typed.to_owned();
        d.scroll.set_offset(point(px(0.), px(0.)));
        let list = d.list_focus.clone();
        self.set_value(CLONE_QUERY, typed, cx);
        // At each step the keys go to the box; out of it, once the clone started, to the list.
        if in_input {
            window.focus(&self.focus(CLONE_QUERY, cx), cx);
        } else {
            window.focus(&list, cx);
        }
        self.clone_palette_frame(cx);
        cx.notify();
    }

    /// The rows of the palette open, as it draws them.
    fn clone_palette_rows(&self, cx: &App) -> Vec<Row> {
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let Some(d) = palette_of(live) else {
            return Vec::new();
        };
        rows(
            &live.machines.list,
            &repos_of(live),
            &d.step,
            self.inputs[CLONE_QUERY].read(cx).text(),
        )
    }

    /// ↑↓: the row before or after the one picked, round the ends.
    pub(super) fn clone_palette_move(&mut self, by: isize, cx: &mut Context<Self>) {
        let n = actions(&self.clone_palette_rows(cx)).len();
        let Some(d) = self.clone_palette_mut() else {
            return;
        };
        if n == 0 {
            return;
        }
        let active = d.active.min(n - 1);
        d.active = (active as isize + by).rem_euclid(n as isize) as usize;
        d.follow.set(true);
        cx.notify();
    }

    /// The pointer over a row that does something picks it.
    fn clone_palette_hover(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(d) = self.clone_palette_mut()
            && d.active != row
        {
            d.active = row;
            cx.notify();
        }
    }

    /// Enter: runs the row picked.
    pub(super) fn clone_palette_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.clone_palette_rows(cx);
        let actions = actions(&rows);
        let Some(active) = self.clone_palette_mut().map(|d| d.active) else {
            return;
        };
        let Some(action) = actions
            .get(active.min(actions.len().saturating_sub(1)))
            .cloned()
            .cloned()
        else {
            return;
        };
        self.clone_palette_run(action, window, cx);
    }

    /// Backspace in the empty box: back to the place, or to the repository.
    pub(super) fn clone_palette_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(d) = self.clone_palette_mut() else {
            return false;
        };
        match d.step.clone() {
            Step::Place { repo } => {
                let label = repo.label.clone();
                self.clone_palette_go(Step::Repo, &label, window, cx);
                true
            }
            Step::Name { repo, .. } => {
                self.clone_palette_go(Step::Place { repo }, "", window, cx);
                true
            }
            _ => false,
        }
    }

    pub(super) fn clone_palette_run(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Action::PickRepo(repo) => self.clone_palette_go(Step::Place { repo }, "", window, cx),
            Action::PickPlace(repo, place) => {
                let name = repo.folder.clone().unwrap_or_default();
                self.clone_palette_go(Step::Name { repo, place }, &name, window, cx);
            }
            Action::Again(repo) => {
                let label = repo.label.clone();
                self.clone_palette_go(Step::Repo, &label, window, cx);
            }
            Action::Start(repo, place, name) => {
                let path = child_path(&place.path, &name);
                let sent = self.send_clone_command(ClientToHub::RepoClone {
                    request_id: String::new(),
                    machine: place.machine.clone(),
                    parent: place.path.clone(),
                    repo: repo.spec.clone(),
                    name: Some(name),
                });
                let step = match sent {
                    Ok(request) => Step::Running {
                        repo,
                        place,
                        path,
                        since: Instant::now(),
                        registering: false,
                        request,
                    },
                    Err(error) => Step::Failed { repo, place, error },
                };
                self.clone_palette_go(step, "", window, cx);
            }
            Action::Register(repo, place, path) => {
                let step = self.register_cloned(repo, place, path);
                self.clone_palette_go(step, "", window, cx);
            }
            Action::StartSession(machine, path) => {
                self.close_modal(cx);
                self.open_launcher(&machine, &path, LaunchPlacement::Modal, cx);
            }
            Action::Close => self.close_modal(cx),
        }
    }

    /// Sends `command` with a new `requestId`: the `requestId`, or why it could not be sent.
    fn send_clone_command(&mut self, command: ClientToHub) -> Result<String, String> {
        let request_id = self.request_id();
        let command = match command {
            ClientToHub::RepoClone {
                machine,
                parent,
                repo,
                name,
                ..
            } => ClientToHub::RepoClone {
                request_id: request_id.clone(),
                machine,
                parent,
                repo,
                name,
            },
            ClientToHub::RepoRegister { machine, path, .. } => ClientToHub::RepoRegister {
                request_id: request_id.clone(),
                machine,
                path,
            },
            other => other,
        };
        let live = self
            .live_mut()
            .ok_or_else(|| "gasho-hub に接続していません".to_owned())?;
        live.send(&command).map(|()| request_id).map_err(|e| e.to_string())
    }

    /// Registers the repository cloned into `path` (again, after it failed): the step it is at then.
    fn register_cloned(&mut self, repo: PickedRepo, place: Place, path: String) -> Step {
        match self.send_clone_command(ClientToHub::RepoRegister {
            request_id: String::new(),
            machine: place.machine.clone(),
            path: path.clone(),
        }) {
            Ok(request) => Step::Running {
                repo,
                place,
                path,
                since: Instant::now(),
                registering: true,
                request,
            },
            Err(error) => Step::Unregistered {
                repo,
                place,
                path,
                error,
            },
        }
    }

    /// What an answer changes: the repositories read, and the clone and its registration (`cloneAndRegister`).
    pub(super) fn clone_palette_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let read = if result.ok {
            Ok(result.cloneable.clone().unwrap_or_default())
        } else {
            Err(result.error.clone().unwrap_or_else(|| "読み込めませんでした。".into()))
        };
        if live.cloneable.answered(request_id, read, Instant::now()) {
            cx.notify();
            return;
        }
        let Some(Dialog::ClonePalette(d)) = &live.dialog else {
            return;
        };
        let Step::Running {
            repo,
            place,
            path,
            registering,
            request,
            ..
        } = &d.step
        else {
            return;
        };
        if request != request_id {
            return;
        }
        let (repo, place, path, registering) = (repo.clone(), place.clone(), path.clone(), *registering);
        // gasho-daemon goes on without the Gasho server, so a working server that has gone says nothing of it.
        let gone = !result.ok && !live.machines.list.iter().any(|m| m.id == place.machine && m.connected);
        let step = if gone {
            Step::Lost {
                unfinished: unfinished(&path, registering, true),
                repo,
                place,
                registering,
            }
        } else if !registering {
            match result.path.clone().filter(|_| result.ok) {
                None => Step::Failed {
                    repo,
                    place,
                    error: result
                        .error
                        .clone()
                        .unwrap_or_else(|| "clone できませんでした。".into()),
                },
                Some(cloned) => match self.register_cloned(repo, place, cloned) {
                    // As gasho-web's: the folder it goes to, while it is registered.
                    Step::Running {
                        repo,
                        place,
                        since,
                        request,
                        ..
                    } => Step::Running {
                        repo,
                        place,
                        path,
                        since,
                        registering: true,
                        request,
                    },
                    other => other,
                },
            }
        } else if result.ok {
            let path = result.path.clone().unwrap_or(path);
            self.show_cloned(&place.machine, &path);
            Step::Done { repo, place, path }
        } else {
            Step::Unregistered {
                repo,
                place,
                path,
                error: result.error.clone().unwrap_or_else(|| "原因が分かりません。".into()),
            }
        };
        if let Some(d) = self.clone_palette_mut() {
            d.step = step;
            d.active = 0;
            d.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.clone_palette_frame(cx);
        cx.notify();
    }

    /// Once the box has gone (an answer moved the clone on), the keys go to the list, as gasho-web gives them to it at
    /// each step.
    pub(super) fn clone_palette_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let list = match &self.screen {
            Screen::Connected(live) => palette_of(live)
                .filter(|d| !d.step.in_input() && !d.list_focus.contains_focused(window, cx))
                .map(|d| d.list_focus.clone()),
            _ => None,
        };
        if let Some(list) = list {
            window.focus(&list, cx);
        }
    }

    /// Whether the keys are with the palette's list or a chip's ×.
    pub(super) fn clone_palette_focused(&self, window: &Window, cx: &App) -> bool {
        matches!(&self.screen, Screen::Connected(live)
            if palette_of(live).is_some_and(|d| d.list_focus.contains_focused(window, cx)))
    }

    /// The keys the palette takes before its box: ↑↓, Enter, Tab, and Backspace in the empty box.
    fn clone_palette_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.inputs[CLONE_QUERY].read(cx).is_composing() {
            return;
        }
        let keystroke = &event.keystroke;
        if keystroke.modifiers.modified() && !(keystroke.key == "tab" && keystroke.modifiers.shift) {
            return;
        }
        let taken = match keystroke.key.as_str() {
            "up" => {
                self.clone_palette_move(-1, cx);
                true
            }
            "down" => {
                self.clone_palette_move(1, cx);
                true
            }
            "enter" => {
                self.clone_palette_enter(window, cx);
                true
            }
            // The keys stay in the dialog (Radix's focus trap); the chips' × are left to the pointer.
            "tab" => true,
            "backspace"
                if self.focus(CLONE_QUERY, cx).is_focused(window)
                    && self.inputs[CLONE_QUERY].read(cx).text().is_empty() =>
            {
                self.clone_palette_back(window, cx)
            }
            _ => false,
        };
        if taken {
            cx.stop_propagation();
        }
    }
}

/// The palette, its moving parts laid out `over` the layer deferred after it, in a window `viewport` in size.
pub(super) fn render(
    live: &Live,
    d: &ClonePalette,
    input: &Entity<TextInput>,
    viewport: Size<Pixels>,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let query = input.read(cx).text().to_owned();
    let rows = rows(&live.machines.list, &repos_of(live), &d.step, &query);
    let n = actions(&rows).len();
    let active = d.active.min(n.saturating_sub(1));
    let in_input = d.step.in_input();
    let offline = !live.machines.list.iter().any(can_clone);
    let highlight = Rc::new(Cell::new(None));

    let repo_chip = d.step.repo().cloned();
    let place_chip = d.step.place().cloned();
    let mut top = div()
        .debug_selector(|| "clone-palette-box".into())
        .flex_none()
        .min_h(px(BOX_HEIGHT))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_4()
        .py(px(10.))
        .child(icon("search", 18., rgb(MUTED_FG)));
    if let Some(repo) = &repo_chip {
        let back = in_input.then(|| {
            let repo = repo.clone();
            ("リポジトリを選び直す", Action::Again(repo))
        });
        top = top.child(chip("clone-palette-chip-repo", repo.label.clone(), back, cx));
    }
    if let (Some(place), Some(repo)) = (&place_chip, &repo_chip) {
        let name = place.path.split('/').rfind(|p| !p.is_empty()).unwrap_or("/");
        let back = in_input.then(|| ("置き場所を選び直す", Action::PickRepo(repo.clone())));
        top = top.child(chip("clone-palette-chip-place", format!("…/{name}"), back, cx));
    }
    top = if in_input {
        top.child(
            div()
                .debug_selector(|| "clone-palette-input".into())
                .flex_1()
                .min_w(px(180.))
                .h(px(36.))
                .flex()
                .items_center()
                .when(offline, |b| b.opacity(0.6))
                .child(input.clone()),
        )
    } else {
        top.child(
            div()
                .debug_selector(|| "clone-palette-status".into())
                .flex_1()
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child(d.step.status().to_owned()),
        )
    };

    let mut action_index = 0;
    let list_rows: Vec<AnyElement> = rows
        .iter()
        .map(|row| {
            let index = row.action().map(|_| {
                action_index += 1;
                action_index - 1
            });
            render_row(row, index, index == Some(active), &highlight, over, cx)
        })
        .collect();
    let list = div()
        .debug_selector(|| "clone-palette-list".into())
        .track_focus(&d.list_focus)
        .relative()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(px(PADDING))
        .children(list_rows);
    let glide = Glide {
        list: list.into_any_element(),
        active: highlight,
        scroll: d.scroll.clone(),
        follow: d.follow.replace(false),
        reduced: motion_reduced(cx),
    };
    let scroller = div()
        .id("clone-palette-scroll")
        .debug_selector(|| "clone-palette-scroll".into())
        .flex_none()
        .h(px(LIST_HEIGHT))
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&d.scroll)
        .border_t_1()
        .border_color(border())
        .child(glide);

    let current = d.step.current();
    let done_all = matches!(d.step, Step::Done { .. });
    let steps = div()
        .debug_selector(|| "clone-palette-steps".into())
        .flex_none()
        .h(px(STEPS_HEIGHT))
        .flex()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .border_t_1()
        .border_color(border())
        .px_4()
        .tw_text_xs()
        .children(STEPS.iter().enumerate().map(|(i, label)| {
            let done = i < current || done_all;
            let now = i == current && !done;
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .when(i > 0, |b| b.child(icon("chevron-right", 12., rgb(NEUTRAL_700))))
                .child(
                    div()
                        .debug_selector(move || format!("clone-palette-step-{i}"))
                        .flex()
                        .items_center()
                        .gap_1()
                        .when(now, |b| {
                            b.font_weight(gpui::FontWeight::SEMIBOLD).text_color(rgb(FOREGROUND))
                        })
                        .when(!now, |b| b.text_color(rgb(if done { MUTED_FG } else { NEUTRAL_600 })))
                        .when(done, |b| b.child(icon("check-bold", 12., rgb(ACCENT))))
                        .child(*label),
                )
        }));

    let card = div()
        .id("clone-palette")
        .debug_selector(|| "clone-palette".into())
        .occlude()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .text_color(rgb(FOREGROUND))
        .tw_text_sm()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .capture_key_down(cx.listener(Root::clone_palette_key))
        .child(top)
        .child(scroller)
        .child(steps);
    let width = f32::from(viewport.width);
    let overlay = div()
        .id("clone-palette-overlay")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .items_start()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_modal(cx)))
        .child(enter::panel(
            "clone-palette-enter",
            // `top-[calc(var(--safe-top)+0.75rem)] sm:top-16`, `max-h-[calc(100dvh-var(--safe-top)-1.5rem)]`.
            div()
                .debug_selector(|| "clone-palette-frame".into())
                .w(px(WIDTH.min(width - 16.)))
                .mt(px(if width >= 640. { TOP } else { 12. }))
                .max_h(viewport.height - px(24.))
                .flex()
                .flex_col(),
            div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(rgb(SURFACE))
                .shadow(TwShadow::Xl2.layers()),
            card,
        ));
    deferred(enter::backdrop("clone-palette-backdrop", overlay, rgba(BACKDROP)))
        .with_priority(MODAL_PRIORITY)
        .into_any_element()
}

/// A repository or folder picked, at the left of the box: its ×, while there is one, goes back to it. It comes in from
/// transparent.
fn chip(id: &'static str, label: String, back: Option<(&'static str, Action)>, cx: &Context<Root>) -> impl IntoElement {
    let has_back = back.is_some();
    div()
        .debug_selector(move || id.into())
        .flex_none()
        .h(px(28.))
        .max_w(px(224.))
        .flex()
        .items_center()
        .gap_1()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(rgb(SURFACE_RAISED))
        .font_family(MONO)
        .tw_text_xs()
        .when(has_back, |b| b.pl(px(10.)).pr_1())
        .when(!has_back, |b| b.px(px(10.)))
        .child(div().min_w_0().truncate().child(label))
        .when_some(back, |b, (_label, action)| {
            b.child(
                div()
                    .id(SharedString::from(format!("{id}-back")))
                    .debug_selector(move || format!("{id}-back"))
                    .flex_none()
                    .size(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.clone_palette_run(action.clone(), window, cx)),
                    )
                    // `hover:text-foreground`, the ×'s `currentColor` too.
                    .child(
                        icon("x", 12., rgb(MUTED_FG)).group_hover_now(SharedString::from(format!("{id}-back")), |s| {
                            s.text_color(rgb(FOREGROUND))
                        }),
                    )
                    .hover_colors(HoverColors::default().bg(gpui::transparent_black(), rgb(SURFACE_HOVER)))
                    .hover_group(SharedString::from(format!("{id}-back"))),
            )
        })
        .with_transition(
            SharedString::from(format!("{id}-in")),
            1.,
            Timing::from(CHIP_IN),
            |chip, opacity| chip.opacity(opacity),
        )
        .entering([0.], [CHIP_IN.into()])
}

/// The icons of a row (`size-[30px] rounded-lg`, its icon 15px): the accent's on its ground at 10% (20% picked), the
/// others quiet on the raised surface (the hovered one's picked).
fn row_icon(icon_name: &'static str, accent: bool, on: bool, key: &str) -> impl IntoElement {
    let (color, ground) = match (accent, on) {
        (true, false) => (ACCENT, alpha(ACCENT, 0x1a)),
        (true, true) => (ACCENT, alpha(ACCENT, 0x33)),
        (false, false) => (MUTED_FG, rgb(SURFACE_RAISED)),
        (false, true) => (MUTED_FG, rgb(SURFACE_HOVER)),
    };
    let ground: gpui::Hsla = ground.into();
    div()
        .flex_none()
        .size(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .bg(ground)
        .child(icon(icon_name, 15., rgb(color)))
        // `transition-colors`: the ground goes to the picked one's in 150ms.
        .with_transitions(
            SharedString::from(format!("clone-palette-icon-{key}")),
            [ground.l, ground.a],
            [Tween::TRANSITION.into(); 2],
            move |b, [l, a]| b.bg(gpui::Hsla { l, a, ..ground }),
        )
}

/// `text-[13px]`, in monospace with `mono`.
fn text_13<E: Styled>(el: E, mono: bool) -> E {
    let el = el.text_size(px(TEXT_13)).line_height(px(LINE_13));
    if mono { el.font_family(MONO) } else { el }
}

fn render_row(
    row: &Row,
    index: Option<usize>,
    on: bool,
    highlight: &Rc<Cell<Option<Bounds<Pixels>>>>,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    match row {
        Row::Head {
            key,
            label,
            server,
            right,
            dim,
        } => {
            let key = key.clone();
            div()
                .debug_selector(move || format!("clone-palette-head-{key}"))
                .mx_3()
                .mt_2()
                .mb_1()
                .flex()
                .items_center()
                .gap(px(6.))
                .tw_text_xs()
                .text_color(rgb(if *dim { NEUTRAL_600 } else { MUTED_FG }))
                .when(*server, |b| {
                    b.child(icon("server", 13., rgb(if *dim { NEUTRAL_600 } else { MUTED_FG })))
                })
                .child(div().min_w_0().truncate().child(label.clone()))
                .when_some(right.clone(), |b, right| {
                    b.child(div().ml_auto().flex_none().text_color(rgb(MUTED_FG)).child(right))
                })
                .into_any_element()
        }
        Row::Item(item) => {
            let Item {
                key,
                icon: kind,
                accent,
                mono,
                pre,
                main,
                sub,
                right,
                action,
            } = &**item;
            let usable = action.is_some();
            let selector = format!("clone-palette-row-{key}");
            let measure = on.then(|| {
                let highlight = highlight.clone();
                canvas(move |bounds, _, _| highlight.set(Some(bounds)), |_, (), _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
            });
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector.clone())
                .relative()
                .flex()
                .items_center()
                .gap_3()
                .rounded(px(ROW_RADIUS))
                .px_3()
                .py_2()
                .when(usable, |b| b.cursor_pointer())
                .when(!usable, |b| b.opacity(0.5))
                .children(measure)
                .when_some(index.zip(action.clone()), |b, (index, action)| {
                    b.on_mouse_move(cx.listener(move |this, _, _, cx| this.clone_palette_hover(index, cx)))
                        // The box keeps the focus, and with it the keys.
                        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.clone_palette_run(action.clone(), window, cx)),
                        )
                })
                .child(row_icon(kind.name(), *accent, on && usable, key))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            // A long path loses the folders it is in first: the folder's own name stays.
                            text_13(div().flex().min_w_0().text_color(rgb(FOREGROUND)), *mono)
                                .when_some(pre.clone(), |b, pre| {
                                    b.child(div().min_w_0().truncate().text_color(rgb(MUTED_FG)).child(pre))
                                })
                                .child(
                                    div()
                                        .truncate()
                                        .when(pre.is_some(), |b| b.flex_none().max_w_full())
                                        .child(main.clone()),
                                ),
                        )
                        .when_some(sub.clone(), |b, sub| {
                            b.child(div().truncate().tw_text_xs().text_color(rgb(MUTED_FG)).child(sub))
                        }),
                )
                .when_some(right.clone(), |b, right| {
                    b.child(div().flex_none().tw_text_xs().text_color(rgb(MUTED_FG)).child(right))
                })
                .into_any_element()
        }
        Row::Skeleton { key, widths } => {
            let [first, second] = *widths;
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .py_2()
                .child(
                    div().flex_none().size(px(30.)).child(
                        skeleton(
                            SharedString::from(format!("clone-palette-{key}-icon")),
                            Round::By(RADIUS_LG),
                        )
                        .over(over),
                    ),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(7.))
                        .child(div().h(px(12.)).w(gpui::relative(first)).child(
                            skeleton(SharedString::from(format!("clone-palette-{key}-a")), Round::By(4.)).over(over),
                        ))
                        .child(div().h(px(10.)).w(gpui::relative(second)).child(
                            skeleton(SharedString::from(format!("clone-palette-{key}-b")), Round::By(4.)).over(over),
                        )),
                )
                .into_any_element()
        }
        Row::Stage {
            key,
            state,
            label,
            mono,
            since,
        } => {
            let mark: AnyElement = match state {
                StageState::Run => anim::spinner(
                    SharedString::from(format!("clone-palette-{key}-spin")),
                    "loader-circle",
                    15.,
                    rgb(ACCENT),
                )
                .over(over)
                .into_any_element(),
                StageState::Ok => icon("check-thick", 15., rgb(ACCENT)).into_any_element(),
                StageState::Fail => icon("x", 15., rgb(RED_400)).into_any_element(),
                StageState::Warn => icon("triangle-alert", 15., rgb(AMBER_400)).into_any_element(),
                StageState::Wait => div()
                    .size(px(6.))
                    .rounded_full()
                    .bg(rgb(NEUTRAL_700))
                    .into_any_element(),
            };
            let key = key.clone();
            div()
                .debug_selector(move || format!("clone-palette-stage-{key}"))
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .py(px(10.))
                .text_color(rgb(if *state == StageState::Wait {
                    MUTED_FG
                } else {
                    FOREGROUND
                }))
                .child(
                    div()
                        .flex_none()
                        .size(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(RADIUS_LG))
                        .bg(rgb(SURFACE_RAISED))
                        .child(mark),
                )
                .child(text_13(div().flex_1().min_w_0().truncate(), *mono).child(label.clone()))
                .when_some(*since, |b, since| {
                    b.child(
                        div()
                            .debug_selector(|| "clone-palette-elapsed".into())
                            .flex_none()
                            .tw_text_xs()
                            .text_color(rgb(MUTED_FG))
                            .child(elapsed(since.elapsed())),
                    )
                })
                .into_any_element()
        }
        Row::Note { key, text, mono } => {
            let key = key.clone();
            text_13(
                div()
                    .debug_selector(move || format!("clone-palette-note-{key}"))
                    .mx_3()
                    .mt(px(6.))
                    .mb(px(10.))
                    .text_color(rgb(MUTED_FG)),
                *mono,
            )
            .child(text.clone())
            .into_any_element()
        }
        Row::Box {
            key,
            tone,
            title,
            lines,
        } => {
            let (edge, ground, text) = match tone {
                Tone::Red => (alpha(RED_400, 0x4d), alpha(RED_400, 0x1a), RED_300),
                Tone::Amber => (alpha(AMBER, 0x4d), alpha(AMBER, 0x1a), AMBER_300),
                Tone::Plain => (border(), rgb(SURFACE_RAISED), FOREGROUND),
            };
            let plain = *tone == Tone::Plain;
            let key = key.clone();
            div()
                .debug_selector(move || format!("clone-palette-box-{key}"))
                .mx(px(6.))
                .mt_1()
                .mb_2()
                .flex()
                .flex_col()
                .gap_1()
                .rounded(px(ROW_RADIUS))
                .border_1()
                .border_color(edge)
                .bg(ground)
                .px_3()
                .py(px(10.))
                .text_color(rgb(text))
                .child(text_13(div().font_weight(gpui::FontWeight::SEMIBOLD), false).child(title.clone()))
                .children(lines.iter().map(|(line, mono)| {
                    div()
                        .tw_text_xs()
                        .when(*mono, |b| b.font_family(MONO))
                        .when(!*mono || plain, |b| b.text_color(rgb(MUTED_FG)))
                        .child(line.clone())
                }))
                .into_any_element()
        }
    }
}

/// How long it has gone on, as m:ss.
pub(super) fn elapsed(took: Duration) -> String {
    let s = took.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

/// The list, with its one highlight (`rounded-[10px] bg-surface-raised`, `inset-x-1.5`) under its rows: its top and its
/// height go to the active row's by [`Spring::GLIDE`], from where they are and as fast as they go, there at once as it
/// is first drawn (`initial={false}`) or with less motion. They are kept where they are in the list, which scrolls under
/// them. Where the active row lies is measured as the rows are laid out (`offsetTop`, `offsetHeight`).
struct Glide {
    list: AnyElement,
    active: Rc<Cell<Option<Bounds<Pixels>>>>,
    scroll: ScrollHandle,
    follow: bool,
    reduced: bool,
}

impl Element for Glide {
    type RequestLayoutState = ();
    type PrepaintState = Option<Bounds<Pixels>>;

    fn id(&self) -> Option<ElementId> {
        Some("clone-palette-highlight".into())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.list.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        self.active.set(None);
        self.list.prepaint(window, cx);
        let row = self.active.get();
        let to = row.map(|row| [f32::from(row.top() - bounds.top()), f32::from(row.size.height)]);
        if let (Some([top, height]), true) = (to, self.follow) {
            // As gasho-web's: as little as brings the row into view, 4px from the list's edge.
            let view = f32::from(self.scroll.bounds().size.height);
            let scrolled = -f32::from(self.scroll.offset().y);
            let most = f32::from(self.scroll.max_offset().y);
            let next = if top < scrolled {
                Some(top - KEPT_IN)
            } else if top + height > scrolled + view {
                Some(top + height - view + KEPT_IN)
            } else {
                None
            };
            if let Some(next) = next {
                self.scroll.set_offset(point(px(0.), px(-next.clamp(0., most))));
                window.refresh();
            }
        }
        let now = cx.background_executor().now();
        let timing: Timing = if self.reduced {
            Tween::TRANSITION.lasting(0).into()
        } else {
            Spring::GLIDE.into()
        };
        let courses = window.with_element_state(
            id.expect("the highlight has an id"),
            |was: Option<Option<[Course; 2]>>, _| {
                let courses = to.map(|to| match was.flatten() {
                    Some(mut courses) => {
                        for (course, to) in courses.iter_mut().zip(to) {
                            course.set(to, timing, now);
                        }
                        courses
                    }
                    None => to.map(Course::at),
                });
                (courses, courses)
            },
        );
        let [y, height] = courses?;
        if y.moving(now) || height.moving(now) {
            window.request_animation_frame();
        }
        Some(Bounds::new(
            point(bounds.left() + px(PADDING), bounds.top() + px(y.value(now))),
            size(bounds.size.width - px(2. * PADDING), px(height.value(now))),
        ))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        highlight: &mut Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        #[cfg(test)]
        tests::HIGHLIGHT.set(*highlight);
        if let Some(highlight) = *highlight {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.paint_quad(fill(highlight, rgb(SURFACE_RAISED)).corner_radii(px(ROW_RADIUS)));
            });
        }
        self.list.paint(window, cx);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::Cell;

    use gpui::Bounds;

    thread_local! {
        /// The highlight as painted last.
        pub(in crate::ui) static HIGHLIGHT: Cell<Option<Bounds<gpui::Pixels>>> = const { Cell::new(None) };
    }
}

#[cfg(all(test, target_os = "linux"))]
mod root_tests {
    use std::time::{Duration, Instant};

    use gasho_gpui::cloneable::CloneableRepos;
    use gasho_gpui::folders::PickedRepo;
    use gasho_gpui::motion::Spring;
    use gasho_gpui::state::{CloneableRepo, CommandResult, MachineInfo};
    use gpui::{Entity, VisualTestContext, px};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{CLONE_QUERY, Root, Screen};
    use super::{Action, Dialog, Place, Row, SKELETON_WIDTHS, Step, Tone, actions, elapsed, rows, tests::HIGHLIGHT};

    fn machine(value: serde_json::Value) -> MachineInfo {
        serde_json::from_value(value).unwrap()
    }

    fn box_machine() -> MachineInfo {
        machine(json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "0.10.0",
            "folders": ["/home/me/work"],
            "repos": [{"path": "/home/me/repos/a", "worktrees": [{"path": "/home/me/repos/a"}]}]
        }))
    }

    fn picked(label: &str) -> PickedRepo {
        PickedRepo {
            spec: label.into(),
            label: label.into(),
            folder: label.split('/').next_back().map(Into::into),
        }
    }

    fn place() -> Place {
        Place {
            machine: "m1".into(),
            machine_name: "box".into(),
            path: "/home/me/work".into(),
        }
    }

    fn keys(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|r| match r {
                Row::Head { key, .. }
                | Row::Skeleton { key, .. }
                | Row::Stage { key, .. }
                | Row::Note { key, .. }
                | Row::Box { key, .. } => key.clone(),
                Row::Item(item) => item.key.clone(),
            })
            .collect()
    }

    // gasho-web's: the skeleton of four rows while the repositories are read, then the list, the repository typed first.
    #[test]
    fn the_repositories_show_as_gasho_web_s_rows() {
        let machines = [box_machine()];
        let loading = CloneableRepos {
            loading: true,
            ..CloneableRepos::default()
        };
        let read = rows(&machines, &loading, &Step::Repo, "");
        assert_eq!(
            keys(&read),
            ["mine", "skeleton:0", "skeleton:1", "skeleton:2", "skeleton:3"]
        );
        assert_eq!(
            SKELETON_WIDTHS,
            [[0.46, 0.72], [0.38, 0.60], [0.52, 0.66], [0.34, 0.54]]
        );
        assert!(matches!(&read[0], Row::Head { right: Some(r), .. } if r == "読み込んでいます"));

        let failed = CloneableRepos {
            error: Some("gh がありません".into()),
            ..CloneableRepos::default()
        };
        let shown = rows(&machines, &failed, &Step::Repo, "owner/repo");
        assert_eq!(keys(&shown), ["typed", "listfail"]);
        assert!(matches!(&shown[1], Row::Box { tone: Tone::Plain, title, lines, .. }
            if title == "候補を取れませんでした" && lines[1] == ("gh がありません".to_owned(), true)));

        let listed = CloneableRepos {
            repos: vec![
                CloneableRepo {
                    owner: "me".into(),
                    name: "web".into(),
                    description: Some("the screens".into()),
                    language: Some("TypeScript".into()),
                },
                CloneableRepo {
                    owner: "me".into(),
                    name: "hub".into(),
                    description: None,
                    language: None,
                },
            ],
            ..CloneableRepos::default()
        };
        let all = rows(&machines, &listed, &Step::Repo, "");
        assert_eq!(keys(&all), ["mine", "repo:me/web", "repo:me/hub"]);
        let Row::Item(web) = &all[1] else { panic!("a row") };
        assert_eq!(
            (
                web.pre.as_deref(),
                web.main.as_str(),
                web.sub.as_deref(),
                web.right.as_deref()
            ),
            (Some("me/"), "web", Some("the screens"), Some("TypeScript"))
        );
        // A listed one typed is offered once, as listed.
        assert_eq!(
            keys(&rows(&machines, &listed, &Step::Repo, "ME/WEB")),
            ["mine", "repo:me/web"]
        );
        assert_eq!(keys(&rows(&machines, &listed, &Step::Repo, "zzz")), ["mine", "nomatch"]);
    }

    #[test]
    fn the_places_and_the_name_show_as_gasho_web_s_rows() {
        let machines = [
            box_machine(),
            machine(json!({"id": "m2", "name": "old", "connected": true, "daemonVersion": "0.9.0"})),
        ];
        let none = CloneableRepos::default();
        let places = rows(&machines, &none, &Step::Place { repo: picked("me/web") }, "");
        assert_eq!(
            keys(&places),
            [
                "server:m1",
                "place:m1:/home/me/repos",
                "place:m1:/home/me/work",
                "off:m2"
            ]
        );
        let Row::Item(first) = &places[1] else { panic!("a row") };
        assert_eq!(
            (first.pre.as_deref(), first.main.as_str(), first.sub.as_deref()),
            (
                Some("/home/me/"),
                "repos",
                Some("登録したリポジトリが 1 つあるフォルダー")
            )
        );
        assert!(matches!(&places[3], Row::Head { dim: true, right: Some(r), .. }
            if r == "gasho-daemon が 0.10.0 より古いのため、いまは clone できません"));
        assert_eq!(
            keys(&rows(
                &machines,
                &none,
                &Step::Place { repo: picked("me/web") },
                "/srv/x/"
            )),
            ["typed", "typed:m1", "off:m2"]
        );

        let name = Step::Name {
            repo: picked("me/web"),
            place: place(),
        };
        let fine = rows(&machines, &none, &name, "web");
        let Row::Item(target) = &fine[1] else { panic!("a row") };
        assert_eq!(
            (
                target.accent,
                target.pre.as_deref(),
                target.main.as_str(),
                target.sub.as_deref()
            ),
            (
                true,
                Some("/home/me/work/"),
                "web",
                Some("me/web を box に clone します")
            )
        );
        assert_eq!(
            target.action,
            Some(Action::Start(picked("me/web"), place(), "web".into()))
        );
        // Known already: not cloned there.
        let taken = Step::Name {
            repo: picked("me/a"),
            place: Place {
                path: "/home/me/repos".into(),
                ..place()
            },
        };
        let taken = rows(&machines, &none, &taken, "a");
        assert_eq!(actions(&taken).len(), 0);
        assert!(matches!(&taken[2], Row::Box { tone: Tone::Red, title, .. }
            if title == "このフォルダーはもうあります。別の名前にしてください。"));
        assert!(matches!(&rows(&machines, &none, &name, "")[1], Row::Item(item) if item.main == "…"));
    }

    #[test]
    fn the_clone_shows_its_steps_and_what_can_be_done_next() {
        let machines = [box_machine()];
        let none = CloneableRepos::default();
        let since = Instant::now();
        let running = Step::Running {
            repo: picked("me/web"),
            place: place(),
            path: "/home/me/work/web".into(),
            since,
            registering: false,
            request: "r1".into(),
        };
        let shown = rows(&machines, &none, &running, "");
        assert_eq!(keys(&shown), ["clone", "register", "wait"]);
        assert!(matches!(&shown[0], Row::Stage { label, since: Some(_), .. } if label == "gh repo clone me/web"));
        assert_eq!(elapsed(Duration::from_secs(65)), "1:05");
        assert_eq!(elapsed(Duration::from_millis(999)), "0:00");

        let done = Step::Done {
            repo: picked("me/web"),
            place: place(),
            path: "/home/me/work/web".into(),
        };
        let shown = rows(&machines, &none, &done, "");
        assert_eq!(keys(&shown), ["clone", "register", "path", "start", "close"]);
        assert_eq!(
            actions(&shown),
            [
                &Action::StartSession("m1".into(), "/home/me/work/web".into()),
                &Action::Close
            ]
        );
        assert_eq!(done.status(), "終わりました");
    }

    fn palette_window(app: &mut gpui::TestAppContext, beta: bool) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![box_machine()].into();
            if beta {
                let feature = json!({
                    "id": "clone-palette", "name": "", "description": "", "epic": "4rtofl/Gasho.Epic#335",
                    "status": "trial", "default": true, "requires": {}, "on": true, "chosen": false, "enabled": true,
                    "missing": []
                });
                live.machines.beta = serde_json::from_value(json!({"channel": "beta", "features": [feature]})).ok();
            }
            // Read a moment ago: not asked again.
            live.cloneable.sent("m1", "read".into());
            live.cloneable.answered(
                "read",
                Ok(vec![CloneableRepo {
                    owner: "me".into(),
                    name: "web".into(),
                    description: None,
                    language: None,
                }]),
                Instant::now(),
            );
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn step(root: &Entity<Root>, cx: &mut VisualTestContext) -> Step {
        root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => match &live.dialog {
                Some(Dialog::ClonePalette(d)) => d.step.clone(),
                _ => panic!("the palette is not open"),
            },
            _ => panic!("expected connected screen"),
        })
    }

    #[gpui::test]
    fn the_palette_opens_in_place_of_the_form_while_the_beta_feature_is_enabled(app: &mut gpui::TestAppContext) {
        let (root, cx) = palette_window(app, false);
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone(window, cx)));
        root.read_with(cx, |root, _| {
            assert!(matches!(&root.screen, Screen::Connected(live) if matches!(live.dialog, Some(Dialog::Clone(_)))));
        });
        root.update(cx, |root, cx| root.close_modal(cx));
        let (root, cx) = palette_window(app, true);
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone(window, cx)));
        cx.run_until_parked();
        assert_eq!(step(&root, cx), Step::Repo);
    }

    // `sm:top-16 w-[min(37.5rem,…)]`: the box 58 high, the list 380, the steps 40; the highlight on the first row.
    #[gpui::test]
    fn the_palette_lies_where_gasho_web_s_does(app: &mut gpui::TestAppContext) {
        let (root, cx) = palette_window(app, true);
        cx.simulate_resize(gpui::size(px(1440.), px(900.)));
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone_palette(window, cx)));
        cx.run_until_parked();
        let frame = cx.debug_bounds("clone-palette-frame").expect("drawn");
        assert_eq!(
            (frame.left(), frame.top(), frame.size.width),
            (px(420.), px(64.), px(600.))
        );
        let top = cx.debug_bounds("clone-palette-box").expect("drawn");
        let list = cx.debug_bounds("clone-palette-scroll").expect("drawn");
        let steps = cx.debug_bounds("clone-palette-steps").expect("drawn");
        assert_eq!(top.size.height, px(58.));
        // The border over the list is its own.
        assert_eq!(list.size.height, px(380.));
        assert_eq!(steps.size.height, px(40.));
        assert_eq!(frame.size.height, px(58. + 380. + 40. + 2.));
        let row = cx.debug_bounds("clone-palette-row-repo:me/web").expect("drawn");
        // `py-2` round the 30px of its icon.
        assert_eq!(row.size.height, px(46.));
        assert_eq!(
            HIGHLIGHT.get().map(|h| (h.top(), h.size.height)),
            Some((row.top(), row.size.height))
        );
        assert_eq!((row.left() - list.left(), list.right() - row.right()), (px(6.), px(6.)));
    }

    // Enter picks the row, Backspace in the empty box goes back, ↑↓ go round; the clone, its answers, and what is next.
    #[gpui::test]
    fn the_keys_go_through_the_steps_as_gasho_web_s(app: &mut gpui::TestAppContext) {
        let (root, cx) = palette_window(app, true);
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone_palette(window, cx)));
        cx.run_until_parked();
        root.update(cx, |root, cx| root.set_value(CLONE_QUERY, "owner/repo", cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(
            step(&root, cx),
            Step::Place {
                repo: picked("owner/repo")
            }
        );
        assert!(cx.debug_bounds("clone-palette-chip-repo").is_some());
        cx.simulate_keystrokes("backspace");
        cx.run_until_parked();
        assert_eq!(step(&root, cx), Step::Repo);
        assert_eq!(root.read_with(cx, |root, cx| root.value(CLONE_QUERY, cx)), "owner/repo");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        // ↓ to the second folder, round to the first, then ↑ to the last.
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        let active = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => match &live.dialog {
                    Some(Dialog::ClonePalette(d)) => d.active,
                    _ => usize::MAX,
                },
                _ => usize::MAX,
            })
        };
        assert_eq!(active(&root, cx), 1);
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        assert_eq!(active(&root, cx), 0);
        cx.simulate_keystrokes("up");
        cx.run_until_parked();
        assert_eq!(active(&root, cx), 1);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(
            step(&root, cx),
            Step::Name {
                repo: picked("owner/repo"),
                place: place()
            }
        );
        assert_eq!(root.read_with(cx, |root, cx| root.value(CLONE_QUERY, cx)), "repo");
        // Not empty: Backspace deletes.
        cx.simulate_keystrokes("backspace");
        cx.run_until_parked();
        assert!(matches!(step(&root, cx), Step::Name { .. }));
        root.update(cx, |root, cx| root.set_value(CLONE_QUERY, "", cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("backspace");
        cx.run_until_parked();
        assert!(matches!(step(&root, cx), Step::Place { .. }));

        // The answers to the clone and the registration; no gasho-hub here, so it is put as sent.
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let Some(Dialog::ClonePalette(d)) = &mut live.dialog else {
                panic!("the palette is open");
            };
            d.step = Step::Running {
                repo: picked("owner/repo"),
                place: place(),
                path: "/home/me/work/repo".into(),
                since: Instant::now(),
                registering: true,
                request: "r2".into(),
            };
            assert!(live.dialog.as_ref().is_some_and(Dialog::busy));
            root.close_modal(cx);
            let ok = CommandResult {
                ok: true,
                path: Some("/home/me/work/repo".into()),
                ..Default::default()
            };
            root.clone_palette_result("other", &ok, cx);
            root.clone_palette_result("r2", &ok, cx);
        });
        cx.run_until_parked();
        assert!(matches!(step(&root, cx), Step::Done { path, .. } if path == "/home/me/work/repo"));
        assert!(
            cx.debug_bounds("clone-palette-status").is_some(),
            "the box says where it is"
        );
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert!(live.dialog.is_none());
            assert_eq!(live.launcher.as_ref().map(|l| l.machine.as_str()), Some("m1"));
            assert_eq!(root.value(super::super::FOLDER, cx), "/home/me/work/repo");
        });
    }

    #[test]
    fn a_connection_lost_while_cloning_leaves_it_unknown() {
        gpui_platform::headless().run(|cx| {
            let mut palette = super::ClonePalette::new(cx);
            palette.step = Step::Running {
                repo: picked("me/web"),
                place: place(),
                path: "/home/me/work/web".into(),
                since: Instant::now(),
                registering: false,
                request: "r1".into(),
            };
            palette.connection_lost();
            assert!(
                matches!(&palette.step, Step::Lost { unfinished, registering: false, .. }
                if unfinished.title == "clone できたか分かりません" && unfinished.path == "/home/me/work/web")
            );
            assert!(!palette.busy());
            // framer-motion's spring of the highlight.
            assert_eq!(Spring::GLIDE, Spring::new(520., 40., 0.6));
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

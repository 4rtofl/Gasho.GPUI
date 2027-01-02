// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「リポジトリを追加」 at the right of the worktrees' title (the trial feature add-repo, 4rtofl/Gasho.Epic#1225, Gasho
//! Canary's), in place of the button that clones and of the dialog that registers repositories. It opens a panel at
//! the sidebar's right, or below it in the drawer: the repositories of the folders Claude Code trusts are registered
//! by pressing them, any other folder by its path typed in the search box, and 「GitHub から clone…」 opens the clone.
//! A repository registered can have a session started from its row, and is lit in the sidebar's list, scrolled to it.
//! One that cannot be read has no row in the sidebar: the panel tells of it first, and takes it off.

use crate::ui::touch::ScrollsDown as _;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, RegisteredRepo};
use gasho_gpui::worktree::grouping::Grouping;
use gasho_gpui::worktree::{WorktreeEntry, repo_name, unregister_problem};
use gpui::{
    Anchor, AnyElement, Bounds, Context, Div, Entity, FocusHandle, Focusable, FontWeight, HighlightStyle, KeyDownEvent,
    MouseButton, Pixels, ScrollHandle, SharedString, StyledText, UnderlineStyle, Window, anchored, canvas, deferred,
    div, point, prelude::*, px,
};

use super::super::anim::{self, GroupHoverExt, HoverColorsExt};
use super::super::dialogs::{Menu, MenuAction, folder_repo_name, lost, menu_actions, offered_repos, secondary};
use super::super::enter;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::{KeyedExt, act};
use super::super::theme::{
    EMERALD_400, FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_400, RADIUS_LG, RADIUS_MD, RADIUS_XL,
    RED_300, SUBTLE_FG, SUBTLE_ON_GRAY, SURFACE, SURFACE_RAISED, TwShadow, TwText, alpha, border, rgb, row_hover_bg,
    selected_bg, selected_fg, selected_subtle_fg,
};
use super::super::tooltip;
use super::super::touch;
use super::super::{Live, Root, Screen, SidebarState};
use super::view::SidebarView;
use super::{TITLE_BUTTON, TITLE_GAP, TITLE_RIGHT, section_button};

#[cfg(all(test, target_os = "linux"))]
mod tests;

const WIDTH: f32 = 400.;
/// The room between the panel and the sidebar (or its button), and between it and the window's edges.
const GAP: f32 = 4.;
const EDGE: f32 = 8.;
/// The search box, the list at its tallest and at its lowest, and the foot with its line and the panel's edges.
const BOX: f32 = 50.;
const LIST_MAX: f32 = 292.;
const LIST_MIN: f32 = 56.;
const FOOT: f32 = 59.;
const ROW: f32 = 44.;
const ROW_RADIUS: f32 = 9.;
/// The names' column.
const NAME: f32 = 116.;

/// A repository of a working server: the server's id, and the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Repo {
    machine: String,
    path: String,
}

impl Repo {
    fn new(machine: &str, path: &str) -> Self {
        Self {
            machine: machine.to_owned(),
            path: path.to_owned(),
        }
    }

    /// The id of the part `part` of its row.
    fn id(&self, part: &str) -> SharedString {
        format!("repo-add-{part}-{}:{}", self.machine, self.path).into()
    }
}

/// `repo.register` was sent for `repo`.
struct Waiting {
    request_id: String,
    repo: Repo,
}

/// Why `repo` was not registered.
struct Refused {
    repo: Repo,
    why: SharedString,
}

/// What the keys and the pointer are on: the row of a repository, or 「GitHub から clone…」.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pick {
    Repo(Repo),
    Clone,
}

/// The panel, and what the sidebar shows of the repository registered last.
#[derive(Default)]
pub struct AddRepo {
    open: bool,
    /// The press under way began on its button: it is not one outside the panel.
    pressed: bool,
    /// The search box, made as the panel opens.
    field: Option<Entity<TextInput>>,
    /// The keys went to the search box, and what had them before.
    keyed: bool,
    opener: Option<FocusHandle>,
    highlight: Option<Pick>,
    /// The one being registered: one at a time.
    waiting: Option<Waiting>,
    refused: Option<Refused>,
    /// Those registered since the panel opened, which keep their rows.
    done: Vec<Repo>,
    scroll: ScrollHandle,
    /// The repository lit in the sidebar's list, and whether the list is yet to be scrolled to it.
    lit: Option<Repo>,
    reveal: Rc<Cell<bool>>,
    /// Where the first part of it was laid out in the list.
    lit_at: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl AddRepo {
    pub(in crate::ui) fn is_open(&self) -> bool {
        self.open
    }

    /// Closes the panel. What it lit in the sidebar stays lit.
    pub(in crate::ui) fn close(&mut self) {
        self.open = false;
        self.highlight = None;
    }

    /// `opener` has the keys once the panel closes, not what they were in as it opened: whether the panel is open.
    pub(in crate::ui) fn opened_from(&mut self, opener: &FocusHandle) -> bool {
        if self.open {
            self.opener = Some(opener.clone());
        }
        self.open
    }

    /// The search box, while the panel is open.
    pub(in crate::ui) fn field(&self) -> Option<&Entity<TextInput>> {
        self.field.as_ref().filter(|_| self.open)
    }

    fn query(&self, cx: &gpui::App) -> String {
        self.field
            .as_ref()
            .map(|field| field.read(cx).text().trim().to_owned())
            .unwrap_or_default()
    }

    fn waits_for(&self, repo: &Repo) -> bool {
        self.waiting.as_ref().is_some_and(|w| w.repo == *repo)
    }

    /// Lights `repo` in the sidebar's list, and scrolls to it once it is drawn there.
    fn light(&mut self, repo: Repo) {
        self.lit = Some(repo);
        self.reveal.set(true);
    }

    #[cfg(all(test, target_os = "linux"))]
    fn refusal(&self) -> Option<&str> {
        self.refused.as_ref().map(|r| r.why.as_ref())
    }

    #[cfg(all(test, target_os = "linux"))]
    fn focused(&self, window: &Window, cx: &gpui::App) -> bool {
        self.field()
            .is_some_and(|field| field.read(cx).focus_handle(cx).is_focused(window))
    }
}

/// A line of the panel's list.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    Heading {
        text: String,
        offline: bool,
    },
    /// A repository registered that cannot be read. `place` names its working server too where there are several.
    Unreadable {
        repo: Repo,
        name: String,
        place: String,
        why: String,
    },
    /// One to register. `found`: the part of its name searched for.
    Offer {
        repo: Repo,
        name: String,
        found: Option<Range<usize>>,
        waiting: bool,
    },
    /// One registered since the panel opened.
    Done {
        repo: Repo,
        name: String,
    },
    /// One registered before, found by what was typed.
    Registered {
        name: String,
        path: String,
    },
    Refused(SharedString),
    Note(String),
}

fn name_of(repo: &RegisteredRepo) -> String {
    repo_name(&repo.path, repo.github.as_ref())
}

/// What is typed as a path: absolute, without the 「/」 at its end.
fn typed_path(query: &str) -> Option<&str> {
    query.starts_with('/').then(|| match query.trim_end_matches('/') {
        "" => "/",
        path => path,
    })
}

/// Where `query` is in `text`, whatever their case.
fn found_in(text: &str, query: &str) -> Option<Range<usize>> {
    let query: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let mut left = query.as_slice();
        for (at, c) in text[start..].char_indices() {
            for c in c.to_lowercase() {
                left = left.strip_prefix(&[c])?;
                if left.is_empty() {
                    break;
                }
            }
            if left.is_empty() {
                return Some(start..start + at + c.len_utf8());
            }
        }
        None
    })
}

/// Whether what is searched for is in a repository's name or folder.
fn found(name: &str, path: &str, query: &str) -> bool {
    query.is_empty() || found_in(&format!("{name} {path}"), query).is_some()
}

/// The panel's list: those that cannot be read, then, by working server, those to register with those registered since
/// the panel opened among them, and, of a search, those registered before. A path typed is the only one listed.
fn lines(machines: &[MachineInfo], query: &str, add: &AddRepo) -> Vec<Line> {
    if machines.is_empty() {
        return vec![Line::Note(i18n::text("clone-add-no-server").into())];
    }
    match typed_path(query) {
        Some(path) => typed_lines(machines, path, add),
        None => listed_lines(machines, query, add),
    }
}

/// Why a working server cannot register a repository, for people; none when it can.
fn register_problem(m: &MachineInfo) -> Option<String> {
    if !m.connected {
        Some(i18n::text_with(
            "clone-add-server-offline",
            [("server", m.name.as_str().into())],
        ))
    } else if m.repos.is_none() {
        Some(i18n::text_with(
            "clone-add-server-old",
            [("server", m.name.as_str().into())],
        ))
    } else {
        None
    }
}

fn typed_lines(machines: &[MachineInfo], path: &str, add: &AddRepo) -> Vec<Line> {
    let several = machines.len() > 1;
    let mut lines = Vec::new();
    for m in machines.iter().filter(|m| register_problem(m).is_none()) {
        lines.push(Line::Heading {
            text: if several {
                m.name.clone()
            } else {
                i18n::text("clone-add-typed").into()
            },
            offline: false,
        });
        let repo = Repo::new(&m.id, path);
        let waiting = add.waits_for(&repo);
        if let Some(r) = m.repos.iter().flatten().find(|r| r.path == path && !waiting) {
            lines.push(Line::Registered {
                name: name_of(r),
                path: r.path.clone(),
            });
            continue;
        }
        push_offer(&mut lines, repo, folder_repo_name(path).to_owned(), None, add);
    }
    if lines.is_empty() {
        lines.extend(machines.iter().filter_map(register_problem).map(Line::Note));
    }
    lines
}

/// One to register, and under it why it was not.
fn push_offer(lines: &mut Vec<Line>, repo: Repo, name: String, found: Option<Range<usize>>, add: &AddRepo) {
    let why = add.refused.as_ref().filter(|r| r.repo == repo).map(|r| r.why.clone());
    lines.push(Line::Offer {
        waiting: add.waits_for(&repo),
        repo,
        name,
        found,
    });
    lines.extend(why.map(Line::Refused));
}

fn listed_lines(machines: &[MachineInfo], query: &str, add: &AddRepo) -> Vec<Line> {
    let several = machines.len() > 1;
    let mut lines = Vec::new();
    if query.is_empty() {
        for m in machines {
            for r in m.repos.iter().flatten() {
                let Some(why) = &r.error else { continue };
                if lines.is_empty() {
                    lines.push(Line::Heading {
                        text: i18n::text("clone-add-unreadable").into(),
                        offline: false,
                    });
                }
                lines.push(Line::Unreadable {
                    repo: Repo::new(&m.id, &r.path),
                    name: name_of(r),
                    place: if several {
                        i18n::in_a_row([&m.name, &r.path])
                    } else {
                        r.path.clone()
                    },
                    why: why.clone(),
                });
            }
        }
    }
    let unreadable = !lines.is_empty();
    let mut listed = false;
    for m in machines {
        let of_server = server_lines(m, query, add);
        if of_server.is_empty() && m.connected {
            continue;
        }
        if several {
            lines.push(Line::Heading {
                text: m.name.clone(),
                offline: !m.connected,
            });
        } else if unreadable && !of_server.is_empty() {
            lines.push(Line::Heading {
                text: i18n::text("clone-add-offered").into(),
                offline: false,
            });
        }
        listed |= !of_server.is_empty();
        lines.extend(of_server);
    }
    if !listed {
        lines.extend(none_listed(machines, query).map(Line::Note));
    }
    lines
}

/// The rows of the working server `m`: none while it is offline, which its heading tells where there are several.
fn server_lines(m: &MachineInfo, query: &str, add: &AddRepo) -> Vec<Line> {
    if !m.connected {
        return Vec::new();
    }
    if let Some(problem) = register_problem(m) {
        return if query.is_empty() {
            vec![Line::Note(problem)]
        } else {
            Vec::new()
        };
    }
    let done: Vec<&Repo> = add.done.iter().filter(|r| r.machine == m.id).collect();
    let waiting = add.waiting.iter().map(|w| &w.repo).filter(|r| r.machine == m.id);
    let mut rows: Vec<(&str, bool)> = offered_repos(m)
        .into_iter()
        .map(|r| r.path.as_str())
        // Told of as registered already, the one waiting keeps its row until its answer comes.
        .chain(waiting.map(|r| r.path.as_str()))
        .filter(|path| !done.iter().any(|r| r.path == *path))
        .map(|path| (path, false))
        .chain(done.iter().map(|r| (r.path.as_str(), true)))
        .collect();
    rows.sort_by(|(a, _), (b, _)| {
        let by_name = gasho_gpui::worktree::by_name;
        by_name(folder_repo_name(a), folder_repo_name(b)).then_with(|| by_name(a, b))
    });
    rows.dedup();
    let registered = |path: &str| m.repos.iter().flatten().find(|r| r.path == path);
    let mut lines = Vec::new();
    for (path, done) in rows {
        let name = registered(path).map_or_else(|| folder_repo_name(path).to_owned(), name_of);
        if !found(&name, path, query) {
            continue;
        }
        let repo = Repo::new(&m.id, path);
        if done {
            lines.push(Line::Done { repo, name });
        } else {
            let part = found_in(&name, query);
            push_offer(&mut lines, repo, name, part, add);
        }
    }
    if query.is_empty() {
        if m.folder_repos.is_none() {
            lines.push(Line::Note(i18n::text_with(
                "clone-add-offers-old",
                [("server", m.name.as_str().into())],
            )));
        }
    } else {
        let before = (m.repos.iter().flatten())
            .filter(|r| !add.done.iter().any(|d| d.machine == m.id && d.path == r.path))
            .filter(|r| !add.waits_for(&Repo::new(&m.id, &r.path)))
            .map(|r| (name_of(r), r.path.clone()))
            .filter(|(name, path)| found(name, path, query));
        lines.extend(before.map(|(name, path)| Line::Registered { name, path }));
    }
    lines
}

/// What a list with no repository says: the reason, and that a path can be typed.
fn none_listed(machines: &[MachineInfo], query: &str) -> Option<String> {
    let usable: Vec<&MachineInfo> = machines.iter().filter(|m| register_problem(m).is_none()).collect();
    if usable.is_empty() {
        // Of several, the headings tell which are offline.
        return match machines {
            [m] => register_problem(m),
            _ => Some(i18n::text("clone-add-none-connected").into()),
        };
    }
    let none = if !query.is_empty() {
        "clone-add-no-match"
    } else if usable
        .iter()
        .all(|m| m.folder_repos.as_ref().is_some_and(Vec::is_empty))
    {
        "clone-add-none-trusted"
    } else {
        "clone-add-all-registered"
    };
    Some(i18n::text(none).into())
}

/// What the keys go through, in the order it shows.
fn picks(lines: &[Line]) -> Vec<Pick> {
    lines
        .iter()
        .filter_map(|line| match line {
            Line::Unreadable { repo, .. } | Line::Offer { repo, .. } | Line::Done { repo, .. } => {
                Some(Pick::Repo(repo.clone()))
            }
            _ => None,
        })
        .chain([Pick::Clone])
        .collect()
}

/// What Enter does: what is highlighted, or, once something is typed, the first repository to register.
fn picked(lines: &[Line], query: &str, highlight: Option<&Pick>) -> Option<Pick> {
    let highlighted = highlight.filter(|pick| picks(lines).contains(pick));
    highlighted.cloned().or_else(|| {
        lines.iter().filter(|_| !query.is_empty()).find_map(|line| match line {
            Line::Offer { repo, .. } => Some(Pick::Repo(repo.clone())),
            _ => None,
        })
    })
}

/// The worktree a session of `repo` starts in: its main one, or without it the first, as its heading's 「＋」.
fn main_worktree<'a>(entries: &'a [WorktreeEntry], repo: &Repo) -> Option<&'a WorktreeEntry> {
    let mut of_repo = entries
        .iter()
        .filter(|e| e.machine_id == repo.machine && e.repo_folder.as_deref() == Some(repo.path.as_str()));
    let first = of_repo.clone().next();
    of_repo.find(|e| e.path == repo.path).or(first)
}

/// Whether a session can be started in `repo` now: the working server lists it, and no other session is on its way.
fn can_start(live: &Live, repo: &Repo) -> bool {
    live.heading_launch.is_none()
        && live
            .machines
            .list
            .iter()
            .any(|m| m.id == repo.machine && m.connected && m.can_launch)
        && main_worktree(live.machines.list.worktrees(), repo).is_some()
}

/// 「リポジトリを追加」 beside the worktrees' title, with its panel while it is open. `beside`: how many buttons
/// are at its right.
pub(in crate::ui) fn button(root: &Root, live: &Live, beside: usize, cx: &Context<Root>) -> AnyElement {
    let state = root.sidebar_view.read(cx);
    let open = state.add_repo.open;
    let at = div().absolute().size_0();
    let at = if root.sidebar.narrow {
        at.top_full().right_0()
    } else {
        at.top_0().left_full()
    };
    div()
        .relative()
        .flex_none()
        .rounded(px(RADIUS_MD))
        .when(open, |b| b.bg(HIGHLIGHT()))
        .child(
            section_button("repo-add", "folder-plus", open, open)
                .debug_selector(|| "repo-add".into())
                .when(!open, |b| b.tooltip(tooltip::text(i18n::text("clone-add"))))
                // As the filter's: pressed with the panel open, the press is not one outside it.
                .capture_any_mouse_down(
                    cx.listener(|this, _, _, cx| this.update_sidebar(cx, |sidebar| sidebar.add_repo.pressed = true)),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.update_sidebar(cx, |sidebar| sidebar.add_repo.pressed = false);
                        if this.sidebar_view.read(cx).add_repo.open {
                            this.close_add_repo(cx);
                        } else {
                            this.open_add_repo(cx);
                        }
                    }),
                )
                // While the panel is open, the keys are its own.
                .keyed(
                    &state.stops.stop("repo-add", cx),
                    act(cx, |this, _, cx| this.open_add_repo(cx)),
                ),
        )
        .when(open, |b| {
            b.child(at.child(panel(&state.add_repo, &root.sidebar, live, beside, cx)))
        })
        .into_any_element()
}

/// The panel, at the sidebar's right, or below its button in the drawer.
fn panel(
    add: &AddRepo,
    state: &SidebarState,
    live: &Live,
    beside: usize,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let query = add.query(cx);
    let lines = lines(&live.machines.list, &query, add);
    let active = picked(&lines, &query, add.highlight.as_ref());
    let clone_selected = active == Some(Pick::Clone);
    let list_max = (state.window_height - 2. * EDGE - BOX - FOOT).clamp(LIST_MIN, LIST_MAX);
    let body = div()
        .id("repo-add-panel")
        .debug_selector(|| "repo-add-panel".into())
        .occlude()
        .flex()
        .flex_col()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .capture_key_down(cx.listener(Root::add_repo_key))
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            if !this.update_sidebar(cx, |sidebar| std::mem::take(&mut sidebar.add_repo.pressed)) {
                this.close_add_repo(cx);
            }
        }))
        // The pointer leaving it leaves nothing highlighted.
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            if !*hovered
                && this
                    .update_sidebar(cx, |sidebar| sidebar.add_repo.highlight.take())
                    .is_some()
            {
                this.sidebar_shows(cx);
            }
        }))
        .child(
            div()
                .flex_none()
                .h(px(BOX))
                .flex()
                .items_center()
                .gap(px(10.))
                .px_4()
                .border_b_1()
                .border_color(border())
                .child(icon("search", 18., MUTED_FG()))
                .children(add.field().map(|field| div().flex_1().min_w_0().child(field.clone()))),
        )
        .child(
            div()
                .id("repo-add-list")
                .debug_selector(|| "repo-add-list".into())
                .max_h(px(list_max))
                .scroll_down()
                .track_scroll(&add.scroll)
                .flex()
                .flex_col()
                .p(px(6.))
                .children(lines.iter().map(|l| line(l, live, active.as_ref(), cx)))
                .scrollbars()
                .handle(&add.scroll),
        )
        .child(
            div().flex_none().border_t_1().border_color(border()).p(px(6.)).child(
                div()
                    .id("repo-add-clone")
                    .debug_selector(|| "repo-add-clone".into())
                    .h(px(ROW))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .rounded(px(ROW_RADIUS))
                    .cursor_pointer()
                    .text_size(px(13.))
                    .text_color(MUTED_ON_GRAY())
                    .when(clone_selected, |b| {
                        b.bg(selected_bg(HIGHLIGHT())).text_color(selected_fg(MUTED_ON_GRAY()))
                    })
                    .hover_now(|b| {
                        if clone_selected {
                            b
                        } else {
                            b.bg(row_hover_bg(HIGHLIGHT()))
                        }
                    })
                    .on_mouse_move(highlights(Pick::Clone, cx))
                    .on_click(cx.listener(|this, _, window, cx| this.run_add_repo(Pick::Clone, window, cx)))
                    .child(icon("download", 16., MUTED_FG()))
                    .child(i18n::text("clone-add-from-github")),
            ),
        );
    let width = if state.narrow {
        WIDTH.min(state.window_width - 2. * EDGE)
    } else {
        WIDTH
    };
    let (corner, offset) = if state.narrow {
        (Anchor::TopRight, point(px(0.), px(GAP)))
    } else {
        // Past what the title has at the button's right, up to the sidebar's edge.
        let beside = beside as f32 * (TITLE_GAP + TITLE_BUTTON);
        (Anchor::TopLeft, point(px(beside + TITLE_RIGHT + GAP), px(0.)))
    };
    deferred(
        anchored()
            .anchor(corner)
            .offset(offset)
            .snap_to_window_with_margin(px(EDGE))
            .child(touch::fit(
                enter::panel(
                    "repo-add-enter",
                    div().w(px(width)).flex().flex_col(),
                    div()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE())
                        .shadow(TwShadow::Xl2.layers()),
                    body,
                ),
                EDGE,
            )),
    )
    .with_priority(1)
}

/// The pointer over `pick` highlights it, from where the keys go on.
fn highlights(pick: Pick, cx: &Context<Root>) -> impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |this, _, _, cx| {
        if this.sidebar_view.read(cx).add_repo.highlight.as_ref() != Some(&pick) {
            this.sidebar_view.as_mut(cx).add_repo.highlight = Some(pick.clone());
        }
    })
}

fn heading(text: String, offline: bool) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px(px(10.))
        .pt_2()
        .pb_1()
        .tw_text_xs()
        .text_color(SUBTLE_FG())
        .child(div().min_w_0().truncate().font_weight(FontWeight::MEDIUM).child(text))
        .when(offline, |b| {
            b.child(div().flex_none().child(i18n::text("common-offline")))
        })
}

/// A repository's folder, whose end tells it apart: too long for its room, its start is left out.
fn folder(path: String, current: bool) -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis_start()
        .font_family(MONO)
        .tw_text_xs()
        .text_color(if current {
            selected_subtle_fg(SUBTLE_ON_GRAY())
        } else {
            SUBTLE_ON_GRAY()
        })
        .child(mono_text(path))
}

fn line(line: &Line, live: &Live, active: Option<&Pick>, cx: &Context<Root>) -> AnyElement {
    let current = |repo: &Repo| matches!(active, Some(Pick::Repo(key)) if key == repo);
    let row = |repo: &Repo, part: &str| {
        let id = repo.id(part);
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .flex_none()
            .flex()
            .items_center()
            .rounded(px(ROW_RADIUS))
            .when(current(repo), |b| {
                b.bg(selected_bg(HIGHLIGHT())).text_color(selected_fg(FOREGROUND()))
            })
            .on_mouse_move(highlights(Pick::Repo(repo.clone()), cx))
    };
    let name_column = || div().flex_none().w(px(NAME)).truncate().font_weight(FontWeight::MEDIUM);
    let runs = |repo: &Repo| {
        let pick = Pick::Repo(repo.clone());
        cx.listener(move |this: &mut Root, _: &gpui::ClickEvent, window, cx| {
            this.run_add_repo(pick.clone(), window, cx)
        })
    };
    match line {
        Line::Heading { text, offline } => heading(text.clone(), *offline).into_any_element(),
        Line::Unreadable { repo, name, place, why } => {
            let enabled = live
                .machines
                .list
                .iter()
                .find(|m| m.id == repo.machine)
                .is_some_and(|m| unregister_problem(m, &repo.path).is_none());
            let why_at = repo.id("why").to_string();
            row(repo, "unreadable")
                .min_h(px(56.))
                .mb_1()
                .gap(px(10.))
                .py_2()
                .pl(px(10.))
                .pr(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .flex_none()
                                        .max_w(gpui::relative(0.5))
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(name.clone()),
                                )
                                .child(folder(place.clone(), current(repo))),
                        )
                        .child(
                            div()
                                .debug_selector(move || why_at)
                                .tw_text_xs()
                                .line_height(px(18.))
                                .text_color(rgb(RED_300))
                                .child(why.clone()),
                        ),
                )
                .child(
                    small_button(repo.id("unregister"), i18n::text("clone-add-unregister"), enabled)
                        .when(enabled, |b| b.on_click(runs(repo))),
                )
                .into_any_element()
        }
        Line::Offer {
            repo,
            name,
            found,
            waiting,
        } => {
            let group = repo.id("offer");
            let name = StyledText::new(name.clone()).with_highlights(found.clone().map(|part| (part, found_style())));
            let mark = if *waiting {
                anim::spinner(repo.id("waiting"), "loader-circle", 15., MUTED_FG()).into_any_element()
            } else {
                icon("plus", 15., SUBTLE_FG())
                    .group_hover_now(group.clone(), |icon| icon.text_color(rgb(EMERALD_400)))
                    .into_any_element()
            };
            row(repo, "offer")
                .hover_group(group)
                .h(px(ROW))
                .gap_3()
                .px(px(10.))
                .cursor_pointer()
                .hover_now(|b| {
                    if current(repo) {
                        b
                    } else {
                        b.bg(row_hover_bg(HIGHLIGHT()))
                    }
                })
                .tooltip(tooltip::text(repo.path.clone()))
                .on_click(runs(repo))
                .child(name_column().child(name))
                .child(folder(repo.path.clone(), current(repo)).flex_1())
                .child(div().flex_none().child(mark))
                .into_any_element()
        }
        Line::Done { repo, name } => {
            let enabled = can_start(live, repo);
            row(repo, "done")
                .h(px(ROW))
                .gap_2()
                .pl(px(10.))
                .pr(px(6.))
                .child(icon("check-thick", 15., rgb(EMERALD_400)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .whitespace_nowrap()
                        .pl_1()
                        .tw_text_xs()
                        .text_color(if current(repo) {
                            selected_subtle_fg(SUBTLE_ON_GRAY())
                        } else {
                            SUBTLE_ON_GRAY()
                        })
                        .child(i18n::text("clone-add-done")),
                )
                .child(
                    small_button(repo.id("start"), i18n::text("clone-add-start"), enabled)
                        .when(enabled, |b| b.on_click(runs(repo))),
                )
                .into_any_element()
        }
        Line::Registered { name, path } => div()
            .flex_none()
            .h(px(ROW))
            .flex()
            .items_center()
            .gap_3()
            .px(px(10.))
            .text_color(SUBTLE_FG())
            .child(name_column().child(name.clone()))
            .child(folder(path.clone(), false).flex_1())
            .child(div().flex_none().tw_text_xs().child(i18n::text("clone-add-registered")))
            .into_any_element(),
        Line::Refused(why) => div()
            .debug_selector(|| "repo-add-refused".into())
            .flex_none()
            .mx_1()
            .mt(px(2.))
            .mb(px(6.))
            .px_3()
            .py(px(10.))
            .rounded(px(ROW_RADIUS))
            .bg(alpha(RED_300, 0x17))
            .tw_text_xs()
            .line_height(px(20.))
            .text_color(rgb(RED_300))
            .child(why.clone())
            .into_any_element(),
        Line::Note(text) => div()
            .debug_selector(|| "repo-add-note".into())
            .flex_none()
            .mx_3()
            .my(px(14.))
            .text_size(px(13.))
            .line_height(px(20.))
            .text_color(SUBTLE_FG())
            .child(text.clone())
            .into_any_element(),
    }
}

/// The underline of the part searched for, as the "/" list's of the message box.
fn found_style() -> HighlightStyle {
    HighlightStyle {
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(NEUTRAL_400().into()),
            wavy: false,
        }),
        ..HighlightStyle::default()
    }
}

fn small_button(id: SharedString, label: impl Into<SharedString>, enabled: bool) -> anim::Hovered<gpui::Stateful<Div>> {
    secondary(id, label, enabled).h_8().px_3().tw_text_xs()
}

/// What the sidebar's list shows while no working server that can register one has a repository or a session: that
/// there is none, and a button that opens the panel.
pub(in crate::ui) fn none_yet(live: &Live, collapsed: bool, cx: &Context<Root>) -> Option<AnyElement> {
    let machines = &live.machines.list;
    if collapsed || !machines.worktrees().is_empty() || !machines.iter().any(|m| register_problem(m).is_none()) {
        return None;
    }
    // Registered and unreadable, it has no row here: the panel tells of it.
    let text = i18n::text(if machines.iter().any(|m| m.repos.iter().flatten().next().is_some()) {
        "clone-add-none-shown"
    } else {
        "clone-add-none-yet"
    });
    Some(
        div()
            .debug_selector(|| "repo-none".into())
            .mx(px(2.))
            .my_3()
            .px(px(14.))
            .py_5()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .rounded(px(12.))
            .border_1()
            .border_dashed()
            .border_color(border())
            .child(div().text_size(px(13.)).text_color(MUTED_FG()).child(text))
            .child(
                div()
                    .id("repo-add-first")
                    .debug_selector(|| "repo-add-first".into())
                    .h_9()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(14.))
                    .rounded(px(ROW_RADIUS))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE_RAISED())
                    .cursor_pointer()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(FOREGROUND())
                    .hover_now(|b| b.border_color(SUBTLE_FG()))
                    .on_click(cx.listener(|this, _, _, cx| this.open_add_repo(cx)))
                    .child(icon("plus", 15., FOREGROUND()))
                    .child(i18n::text("clone-add")),
            )
            .into_any_element(),
    )
}

/// `body`, a part of the sidebar's list of the repository in the folder `folder` of `machine`: lit while that is the
/// one registered last, from `top` down.
pub(in crate::ui) fn lit(state: &SidebarView, machine: &str, folder: Option<&str>, top: f32, body: Div) -> Div {
    let add = &state.add_repo;
    if !add
        .lit
        .as_ref()
        .is_some_and(|lit| lit.machine == machine && Some(lit.path.as_str()) == folder)
    {
        return body;
    }
    let at = add.lit_at.clone();
    let over = || {
        div()
            .absolute()
            .top(px(top))
            .left_0()
            .right_0()
            .bottom_0()
            .rounded(px(RADIUS_LG))
    };
    div()
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .child(
            over().bg(alpha(EMERALD_400, 0x17)).child(
                canvas(
                    move |bounds, _, _| {
                        if at.get().is_none() {
                            at.set(Some(bounds));
                        }
                    },
                    |_, _, _, _| {},
                )
                .size_full(),
            ),
        )
        .child(body)
        .child(
            over()
                .debug_selector(|| "repo-added-in-list".into())
                .border_1()
                .border_color(alpha(EMERALD_400, 0x52)),
        )
}

/// Put last in the sidebar's list, which scrolls in `scroll`: scrolls it to the repository registered, drawn before it,
/// once.
pub(in crate::ui) fn lit_in_view(state: &SidebarView, scroll: &ScrollHandle) -> Option<AnyElement> {
    let add = &state.add_repo;
    add.lit.as_ref()?;
    let (at, reveal, scroll) = (add.lit_at.clone(), add.reveal.clone(), scroll.clone());
    let scrolls = canvas(
        move |_, window, _| {
            if let Some(at) = at.take()
                && reveal.replace(false)
            {
                super::bring_into_view(at, &scroll, window);
            }
        },
        |_, _, _, _| {},
    );
    Some(scrolls.flex_none().h_0().into_any_element())
}

/// The menu of the worktree `key`'s row: while the worktrees are not grouped by repository, whose headings' menus take
/// them off, it takes off the one the worktree is in too.
pub(in crate::ui) fn worktree_menu(live: &Live, grouping: Grouping, key: &str) -> Menu {
    let in_repo = || {
        let entry = live.machines.list.worktrees().iter().find(|e| e.key == key)?;
        let machine = live.machines.list.iter().find(|m| m.id == entry.machine_id)?;
        let path = entry.repo_folder.as_deref()?;
        let repo = machine.repos.iter().flatten().find(|r| r.path == path)?;
        Some(Menu::WorktreeInRepo {
            key: key.to_owned(),
            machine: machine.id.clone(),
            path: path.to_owned(),
            title: name_of(repo),
        })
    };
    (grouping != Grouping::Repo)
        .then(in_repo)
        .flatten()
        .unwrap_or_else(|| Menu::Worktree(key.to_owned()))
}

/// What the items of [`Menu::WorktreeInRepo`] do: the worktree's, with the repository's after the first.
pub(in crate::ui) fn worktree_menu_actions(
    live: &Live,
    key: &str,
    machine: &str,
    path: &str,
    title: &str,
) -> Vec<Option<MenuAction>> {
    let mut actions = menu_actions(live, &Menu::Worktree(key.to_owned()));
    if !actions.is_empty() {
        let repo = Menu::Repo {
            machine: machine.to_owned(),
            path: path.to_owned(),
            title: title.to_owned(),
        };
        actions.splice(1..1, menu_actions(live, &repo));
    }
    actions
}

impl Root {
    /// The command palette's 「リポジトリを登録・解除…」: the sidebar is brought in, if it is folded, in the drawer or behind
    /// the settings, and the panel opens in it.
    pub(in crate::ui) fn show_add_repo(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy(cx) {
            return;
        }
        self.close_modal(cx);
        self.close_viewer(cx);
        self.close_settings(cx);
        if self.sidebar.narrow {
            self.open_drawer(cx);
        } else if self.sidebar.collapsed {
            self.toggle_sidebar(cx);
        }
        self.open_add_repo(cx);
    }

    /// Opens the panel, with nothing typed, refused, registered or lit.
    pub(in crate::ui) fn open_add_repo(&mut self, cx: &mut Context<Self>) {
        let field = cx.new(|cx| TextInput::new(false, "", Placeholder::Text("clone-add-search"), cx).search());
        cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, InputEvent::Edited) {
                let add = &mut this.sidebar_view.as_mut(cx).add_repo;
                add.refused = None;
                add.highlight = None;
                add.scroll.set_offset(point(px(0.), px(0.)));
            }
        })
        .detach();
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.close_menus();
        sidebar.add_repo = AddRepo {
            open: true,
            field: Some(field),
            waiting: sidebar.add_repo.waiting.take(),
            ..AddRepo::default()
        };
        drop(sidebar);
        cx.notify();
    }

    fn close_add_repo(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_view.read(cx).add_repo.open {
            self.sidebar_view.as_mut(cx).add_repo.close();
            cx.notify();
        }
    }

    /// Before each drawing: the keys are the search box's while the panel is open, and go back to what had them once it
    /// closes, or once the dialog opened from it does. It closes with what it is in: the drawer of a window widened.
    pub(in crate::ui) fn sync_add_repo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let own = self.focus.clone();
        let add = &self.sidebar_view.read(cx).add_repo;
        let Some(field) = add.field.as_ref().map(|field| field.read(cx).focus_handle(cx)) else {
            return;
        };
        if add.open && add.keyed && !own.contains(&field, window) {
            self.update_sidebar(cx, |sidebar| sidebar.add_repo.close());
        }
        if self.sidebar_view.read(cx).add_repo.open {
            if !field.is_focused(window) {
                let before = window.focused(cx).filter(|f| *f != own);
                self.update_sidebar(cx, |sidebar| {
                    if !std::mem::replace(&mut sidebar.add_repo.keyed, true) {
                        sidebar.add_repo.opener = before;
                    }
                });
                window.focus(&field, cx);
            }
        } else if self.update_sidebar(cx, |sidebar| std::mem::take(&mut sidebar.add_repo.keyed)) {
            let opener = self.update_sidebar(cx, |sidebar| sidebar.add_repo.opener.take());
            if self.dialog_open(cx) {
                if self.dialog_opener.as_ref().is_none_or(|f| *f == field) {
                    self.dialog_opener = opener;
                }
            } else if field.is_focused(window)
                && let Some(opener) = opener
            {
                self.focus_back(&opener, window, cx);
            }
        }
    }

    /// The panel's list, as [`panel`] shows it, and what is typed.
    fn add_repo_lines(&self, cx: &gpui::App) -> (Vec<Line>, String) {
        let Screen::Connected(live) = &self.screen else {
            return Default::default();
        };
        let query = self.sidebar_view.read(cx).add_repo.query(cx);
        (
            lines(&live.machines.list, &query, &self.sidebar_view.read(cx).add_repo),
            query,
        )
    }

    /// The keys the panel takes before its search box: ↑↓ go through its rows, Enter does what the one highlighted does,
    /// Esc closes it, and Tab stays in it.
    fn add_repo_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let composing = (self.sidebar_view.read(cx).add_repo.field()).is_none_or(|field| field.read(cx).is_composing());
        let keystroke = &event.keystroke;
        let shift_tab = keystroke.key == "tab" && keystroke.modifiers.shift;
        if composing || keystroke.modifiers.modified() && !shift_tab {
            return;
        }
        match keystroke.key.as_str() {
            "escape" => self.close_add_repo(cx),
            "up" => self.step_add_repo(false, cx),
            "down" => self.step_add_repo(true, cx),
            // Held, it would start a session in the repository it has just registered.
            "enter" if event.is_held => {}
            "enter" => {
                let (lines, query) = self.add_repo_lines(cx);
                if let Some(pick) = picked(&lines, &query, self.sidebar_view.read(cx).add_repo.highlight.as_ref()) {
                    self.run_add_repo(pick, window, cx);
                }
            }
            "tab" => {}
            _ => return,
        }
        cx.stop_propagation();
    }

    /// The highlight goes to the next of what can be picked, or back, not round the ends.
    fn step_add_repo(&mut self, down: bool, cx: &mut Context<Self>) {
        let (lines, query) = self.add_repo_lines(cx);
        let all = picks(&lines);
        let at = picked(&lines, &query, self.sidebar_view.read(cx).add_repo.highlight.as_ref())
            .and_then(|pick| all.iter().position(|p| *p == pick));
        let to = match (at, down) {
            (None, true) => 0,
            (None, false) => all.len() - 1,
            (Some(at), true) => (at + 1).min(all.len() - 1),
            (Some(at), false) => at.saturating_sub(1),
        };
        let pick = all[to].clone();
        let row = lines.iter().position(|line| match (line, &pick) {
            (Line::Unreadable { repo, .. } | Line::Offer { repo, .. } | Line::Done { repo, .. }, Pick::Repo(to)) => {
                repo == to
            }
            _ => false,
        });
        if let Some(row) = row {
            self.sidebar_view.read(cx).add_repo.scroll.scroll_to_item(row);
        }
        self.sidebar_view.as_mut(cx).add_repo.highlight = Some(pick);
    }

    /// Does what the row `pick` does: registers its repository, starts a session in the one registered, takes off the
    /// one that cannot be read, or opens the clone.
    fn run_add_repo(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        let repo = match pick {
            Pick::Repo(repo) => repo,
            Pick::Clone => {
                self.sidebar_view.as_mut(cx).add_repo.lit = None;
                self.close_add_repo(cx);
                self.close_drawer(cx);
                self.open_clone(window, cx);
                return;
            }
        };
        let (lines, _) = self.add_repo_lines(cx);
        let line = lines.into_iter().find(|line| {
            matches!(line, Line::Unreadable { repo: of, .. } | Line::Offer { repo: of, .. } | Line::Done { repo: of, .. }
                if *of == repo)
        });
        match line {
            Some(Line::Unreadable { name, .. }) => {
                self.sidebar_view.as_mut(cx).add_repo.lit = None;
                self.close_add_repo(cx);
                self.open_repo_unregister(&repo.machine, &repo.path, &name, cx);
            }
            Some(Line::Offer { .. }) => self.register_picked(repo, cx),
            Some(Line::Done { .. }) => self.start_in_repo(&repo, cx),
            _ => {}
        }
    }

    fn register_picked(&mut self, repo: Repo, cx: &mut Context<Self>) {
        if self.sidebar_view.read(cx).add_repo.waiting.is_some() {
            return;
        }
        let sent = self.send_command(|request_id| ClientToHub::RepoRegister {
            request_id,
            machine: repo.machine.clone(),
            path: repo.path.clone(),
        });
        self.sidebar_view.as_mut(cx).add_repo.refused = None;
        match sent {
            Ok(request_id) => self.sidebar_view.as_mut(cx).add_repo.waiting = Some(Waiting { request_id, repo }),
            Err(why) => self.refuse_repo(repo, why, cx),
        }
        cx.notify();
    }

    /// Tells why `repo` was not registered: under its row, or, with the panel closed since, over the page.
    fn refuse_repo(&mut self, repo: Repo, why: SharedString, cx: &mut Context<Self>) {
        if self.sidebar_view.read(cx).add_repo.open {
            self.sidebar_view.as_mut(cx).add_repo.refused = Some(Refused { repo, why });
        } else {
            let name = folder_repo_name(&repo.path);
            let notice = i18n::text_with(
                "clone-add-refused",
                [("name", name.into()), ("why", why.as_str().into())],
            );
            self.notice = Some(notice.into());
        }
    }

    /// A session starts in the main worktree of `repo`, as its heading's 「＋」 starts one, and the panel closes.
    fn start_in_repo(&mut self, repo: &Repo, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if !can_start(live, repo) {
            return;
        }
        let Some(key) = main_worktree(live.machines.list.worktrees(), repo).map(|e| e.key.clone()) else {
            return;
        };
        self.sidebar_view.as_mut(cx).add_repo.lit = None;
        self.close_add_repo(cx);
        self.launch_in(&key, None, None, cx);
    }

    /// The answer to `repo.register`, if `request_id` is the panel's: the repository, in the folder gasho-daemon answers
    /// with (that of the repository a worktree's folder typed is of), keeps its row and is lit in the sidebar.
    pub(in crate::ui) fn add_repo_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let answered = self.update_sidebar(cx, |sidebar| {
            (sidebar.add_repo.waiting).take_if(|w| w.request_id == request_id)
        });
        let Some(Waiting { repo, .. }) = answered else {
            return;
        };
        cx.notify();
        if !result.ok {
            let why = (result.error.clone()).unwrap_or_else(|| i18n::text("clone-add-failed").into());
            self.refuse_repo(repo, why.into(), cx);
            return;
        }
        let add = &self.sidebar_view.read(cx).add_repo;
        let typed = typed_path(&add.query(cx)) == Some(repo.path.as_str());
        let field = add.field.clone();
        let registered = Repo::new(&repo.machine, result.path.as_deref().unwrap_or(&repo.path));
        self.update_sidebar(cx, |sidebar| {
            if !sidebar.add_repo.done.contains(&registered) {
                sidebar.add_repo.done.push(registered.clone());
            }
        });
        if typed && let Some(field) = field {
            field.update(cx, |field, cx| field.set_text("", cx));
        }
        self.show_cloned(&registered.machine, &registered.path, cx);
        self.sidebar_view.as_mut(cx).add_repo.light(registered);
    }

    /// The connection has gone: whether the repository was registered is not known.
    pub(in crate::ui) fn add_repo_lost(&mut self, cx: &mut Context<Self>) {
        if let Some(waiting) = self.update_sidebar(cx, |sidebar| sidebar.add_repo.waiting.take()) {
            self.refuse_repo(waiting.repo, lost(), cx);
        }
    }

    /// The clone ended with the repository at `path` registered on `machine`: it is lit in the sidebar, as one
    /// registered from the panel.
    pub(in crate::ui) fn light_cloned(&mut self, machine: &str, path: &str, cx: &mut Context<Self>) {
        self.sidebar_view.as_mut(cx).add_repo.light(Repo::new(machine, path));
    }
}

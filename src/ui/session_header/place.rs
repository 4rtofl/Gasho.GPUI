// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where a session is: its agent, its repository and its branch, each saying the working server, the folder and the
//! account under the pointer.

use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::worktree::basename;
use gpui::{Context, Div, FontWeight, IntoElement, SharedString, div, prelude::*, px};

use super::super::accounts::account_name;
use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::session_tabs::{agent_mark, other_account, repo_list};
use super::super::theme::*;
use super::super::{Live, Popover, Root, tooltip};
use super::LIST_PRIORITY;

/// Where a session is.
pub(in crate::ui) struct Place {
    /// The agent that runs it, where the sessions show theirs.
    pub(in crate::ui) agent: Option<String>,
    pub(in crate::ui) repo: Repo,
    pub(in crate::ui) branch: Option<Branch>,
    /// The working server and the folder, then the account where it is not its agent's default.
    pub(in crate::ui) about: String,
}

pub(in crate::ui) enum Repo {
    /// Its name on GitHub, or the folder's; and where it is on GitHub.
    One { name: String, url: Option<String> },
    /// The folder has several, to pick from.
    Several,
}

pub(in crate::ui) enum Branch {
    /// The branch, and the repository it is of where that is not the session's folder itself.
    One { name: String, repo: Option<String> },
    /// Each repository has its own.
    Several,
}

/// How [`crumbs`] draws a place.
#[derive(Clone, Copy)]
pub(in crate::ui) struct Shown {
    /// With the repository's name. Several are there to pick from all the same.
    pub(in crate::ui) repo: bool,
    /// The panel of the branches is open.
    pub(in crate::ui) graph_open: bool,
    /// The list of the repositories is open.
    pub(in crate::ui) repos_open: bool,
}

impl Place {
    pub(in crate::ui) fn of(live: &Live, machine: &MachineInfo, session: &SessionInfo) -> Self {
        // A folder that holds exactly one repository shows it as if the session worked in it.
        let (repo, branch) = match session.repos.as_slice() {
            [_, _, ..] => (Repo::Several, Some(Branch::Several)),
            [only] => {
                let repo = Repo::One {
                    name: (only.github.as_ref())
                        .map_or_else(|| only.path.clone(), |g| format!("{}/{}", g.owner, g.name)),
                    url: only.github.as_ref().map(|g| g.url.clone()),
                };
                let branch = only.branch.clone().map(|name| Branch::One {
                    name,
                    repo: Some(only.path.clone()),
                });
                (repo, branch)
            }
            [] => {
                let github = session.github.as_ref();
                let repo = Repo::One {
                    name: github.map_or_else(
                        || basename(&session.cwd).to_owned(),
                        |g| format!("{}/{}", g.owner, g.name),
                    ),
                    url: github.map(|g| g.url.clone()),
                };
                // Claude Code records "HEAD" outside git repositories.
                let branch = (session.git_branch.clone()).filter(|branch| branch != "HEAD" || github.is_some());
                (repo, branch.map(|name| Branch::One { name, repo: None }))
            }
        };
        let agent = live.machines.shows_agents().then(|| session.agent().to_owned());
        Self {
            agent,
            repo,
            branch,
            about: about(machine, session),
        }
    }
}

fn about(machine: &MachineInfo, session: &SessionInfo) -> String {
    let mut about = format!("{} · {}", machine.name, session.cwd);
    if let Some(account) = other_account(machine, session) {
        let name = account_name(account).into_owned();
        about.push('\n');
        about.push_str(&i18n::text_with("tabs-header-account", [("account", name.into())]));
        if let Some(api) = &account.api {
            let model = api.model.as_str().into();
            about.push('\n');
            about.push_str(&i18n::text_with("tabs-session-api", [("model", model)]));
        }
    }
    about
}

/// The agent's mark, the repository and the branch in a row: pressed, the repository opens on GitHub (one of several is
/// picked first) and the branch opens the panel of the branches. Where there is no room for them, they are cut.
pub(in crate::ui) fn crumbs(
    place: &Place,
    session: &SessionInfo,
    shown: Shown,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    // What pressing it does, over where the session is.
    let says = |does: Option<&str>| match does {
        Some(does) => format!("{}\n{}", i18n::text(does), place.about),
        None => place.about.clone(),
    };
    let several = matches!(place.repo, Repo::Several);
    let repo = (shown.repo || several).then(|| match &place.repo {
        Repo::Several => repos(session, shown.repos_open, says(Some("tabs-repos-tip")), cx).into_any_element(),
        Repo::One { name, url } => {
            let url = url.clone().filter(|url| !url.is_empty());
            let part = part("meta-repo", says(url.is_some().then_some("tabs-repo-on-github"))).child(name.clone());
            match url {
                Some(url) => part
                    .cursor_pointer()
                    .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                    .hover_now(|b| b.text_color(FOREGROUND()))
                    .into_any_element(),
                None => part.into_any_element(),
            }
        }
    });
    let between =
        (repo.is_some() && place.branch.is_some()).then(|| icon("chevron-right", 14., SUBTLE_FG()).into_any_element());
    let branch = place.branch.as_ref().map(|branch| {
        let (id, does, name, repo): (_, _, SharedString, _) = match branch {
            Branch::Several => (
                "meta-branches",
                "tabs-branches-tip",
                i18n::text("tabs-branches").into(),
                None,
            ),
            Branch::One { name, repo } => (
                "meta-branch-graph",
                "tabs-branch-tip",
                name.clone().into(),
                repo.clone(),
            ),
        };
        let name = part(id, says(Some(does)))
            .cursor_pointer()
            .text_color(FOREGROUND())
            .font_weight(FontWeight::MEDIUM)
            .when(shown.graph_open, |b| b.underline())
            .on_click(cx.listener(move |this, _, _, cx| this.open_graph(repo.clone(), cx)))
            .hover_now(|b| b.underline())
            .child(name);
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(icon("git-branch", 14., MUTED_FG()))
            .child(name)
    });
    div()
        .debug_selector(|| "header-crumbs".into())
        // Before the buttons, which are scrolled across once this is as narrow as it gets.
        .flex_shrink(1000.)
        .min_w(px(72.))
        .flex()
        .items_center()
        .gap(px(6.))
        .children(
            place
                .agent
                .as_deref()
                .and_then(|agent| agent_mark("header-agent", agent)),
        )
        .children(repo)
        .children(between)
        .children(branch)
}

/// A part of the row that says `says` under the pointer, its text cut where there is no room for it.
fn part(id: &'static str, says: String) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || id.into())
        .min_w_0()
        .truncate()
        .tooltip(tooltip::text(says))
}

/// From the top of the name to 6px over where the lists of the header open, at its foot.
const UNDER: f32 = 26.;

/// "複数のリポジトリ…", and while it is open, the list of them under it.
fn repos(session: &SessionInfo, open: bool, says: String, cx: &Context<Root>) -> impl IntoElement + use<> {
    let button = part("meta-repos", says)
        .cursor_pointer()
        .when(open, |b| b.text_color(FOREGROUND()))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::Repos, cx)))
        .hover_now(|b| b.text_color(FOREGROUND()))
        .child(i18n::text("tabs-repos"));
    div()
        .relative()
        .min_w_0()
        .flex()
        .child(button)
        .when(open, |b| b.child(repo_list(&session.repos, UNDER, LIST_PRIORITY, cx)))
}

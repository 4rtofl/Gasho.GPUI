// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons that open the panels beside a session, by the plugins' order among Gasho's own: icons alone, 28px high,
//! which say their name and what they open under the pointer.

use gasho_gpui::folders::daemon_at_least;
use gasho_gpui::i18n;
use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_views::{Contributed, HeaderItem, header_items};
use gasho_gpui::state::{MachineInfo, SessionInfo, agent_speaker};
use gpui::{AnyElement, Context, Div, IntoElement, Rgba, SharedString, Stateful, Window, div, prelude::*, px};

use super::super::anim::{GroupHoverExt, HoverColorsExt, Listeners};
use super::super::browser_panel;
use super::super::builtin_plugins::TERMINAL_TEST;
use super::super::detail::View;
use super::super::focus_ring::FocusRingExt;
use super::super::icons::icon;
use super::super::plugin_tree_view::named;
use super::super::tab_stops::{Stops, act, on_keys};
use super::super::theme::*;
use super::super::touch::ScrollsAcross as _;
use super::super::{Live, Popover, Root, SidePanel, plugin_view, terminal, tooltip};
use super::group;

/// How high a button is, and how wide one of an icon alone.
pub(super) const SIZE: f32 = 28.;
pub(super) const ICON: f32 = 15.;
/// The room around the buttons for the ring of the one the keys are on, which the row would cut.
pub(super) const RING: f32 = 2.;
/// The icon of a panel or a group whose plugin gives none, or one this app has not.
const NO_ICON: &str = "puzzle";
/// The place of the files among the plugins' items, as gasho-web's.
const FILES_ORDER: f64 = 400.;
/// The keys that open the list of a group, as Radix's trigger.
const OPENS_LIST: &[&str] = &["enter", "space", "down"];

type Press = Box<dyn Fn(&mut Root, &mut Window, &mut Context<Root>)>;

/// What the buttons are drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// The header's row.
    Row,
    /// The header as an island ([`super::island`]): round, on a ground of the island's own.
    Island,
}

impl Look {
    fn radius(self) -> f32 {
        match self {
            Self::Row => 8.,
            Self::Island => SIZE / 2.,
        }
    }

    /// The ground of a button that is lit or under the pointer.
    fn ground(self) -> Rgba {
        match self {
            Self::Row => HIGHLIGHT(),
            Self::Island => overlay(0x1a),
        }
    }
}

/// A button over a session.
pub(in crate::ui) enum HeaderButton {
    /// The IntegratedBrowser (4rtofl/Gasho.Epic#1554); `lit` while it is open. While it is closed and the session's agent
    /// operates it, that agent.
    Browser {
        lit: bool,
        acting: Option<String>,
    },
    /// The terminal of the session's folder, and what the button says: where gasho-daemon opens it on its direct way,
    /// or of the plugin the terminals are tried with, by that one's id.
    Terminal(String),
    /// The files of the session's folder; `lit` while they are open.
    Files {
        lit: bool,
    },
    Panel(PanelButton),
    Group(GroupButton),
}

/// What opens a plugin's panel: a button of its own, or a row in the list of its group.
pub(in crate::ui) struct PanelButton {
    pub(in crate::ui) at: PluginAt,
    pub(in crate::ui) label: String,
    pub(in crate::ui) icon: &'static str,
    /// What it is for.
    pub(in crate::ui) title: Option<String>,
    /// Its panel is open, or the other panel it is lit for.
    pub(in crate::ui) lit: bool,
}

/// The one button of several panels, which lists them.
pub(in crate::ui) struct GroupButton {
    pub(in crate::ui) id: String,
    pub(in crate::ui) label: String,
    pub(in crate::ui) icon: &'static str,
    pub(in crate::ui) title: Option<String>,
    /// In their order, two at least.
    pub(in crate::ui) panels: Vec<PanelButton>,
}

impl PanelButton {
    fn of(item: Contributed, open: &SidePanel) -> Self {
        let of = item.contribution;
        let lit = matches!(open, SidePanel::Plugin(open) if open.plugin == item.plugin
            && (open.id == of.id || of.opens.as_ref() == Some(&open.id)));
        Self {
            at: PluginAt {
                plugin: item.plugin,
                id: of.id,
                params: Default::default(),
            },
            label: of.label.unwrap_or_default(),
            icon: icon_of(of.icon.as_deref()),
            title: of.title,
            lit,
        }
    }

    /// Its name, and what it is for under it.
    pub(in crate::ui) fn says(&self) -> String {
        says(&self.label, self.title.as_deref())
    }
}

impl GroupButton {
    /// One of its panels is open.
    pub(in crate::ui) fn lit(&self) -> bool {
        self.panels.iter().any(|panel| panel.lit)
    }

    /// The id of its button among the stops of the keys.
    pub(super) fn stop(&self) -> SharedString {
        format!("meta-group-{}", self.id).into()
    }
}

fn icon_of(name: Option<&str>) -> &'static str {
    name.and_then(named).unwrap_or(NO_ICON)
}

fn says(label: &str, title: Option<&str>) -> String {
    match title.filter(|title| *title != label) {
        Some(title) => format!("{label}\n{title}"),
        None => label.to_owned(),
    }
}

/// The buttons over `session` of `machine`, in their order, while the panel `open` is beside it.
pub(in crate::ui) fn buttons(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    open: &SidePanel,
) -> Vec<HeaderButton> {
    let (plugins, machines) = (&live.machines.plugins, &live.machines.list);
    let mut before = header_items(plugins, machines, &live.plugin_views.ran, &machine.id, session);
    let after = before.split_off(before.partition_point(|item| item.order() < FILES_ORDER));
    let button = |item: HeaderItem| match item {
        HeaderItem::Panel(panel) => HeaderButton::Panel(PanelButton::of(panel, open)),
        HeaderItem::Group(group) => HeaderButton::Group(GroupButton {
            id: group.id,
            label: group.label,
            icon: icon_of(group.icon.as_deref()),
            title: group.title,
            panels: (group.panels.into_iter())
                .map(|panel| PanelButton::of(panel, open))
                .collect(),
        }),
    };
    // gasho-daemon 0.11 reads and writes the files of the session's folder.
    let files = daemon_at_least(machine.daemon_version.as_deref(), 0, 11).then_some(HeaderButton::Files {
        lit: matches!(open, SidePanel::Folder { .. } | SidePanel::File { .. }),
    });
    let terminal = if live.direct {
        machine.can_terminal.then(|| i18n::text("files-terminal-title").into())
    } else {
        terminal::added(TERMINAL_TEST, plugins).then(|| TERMINAL_TEST.id().to_owned())
    };
    let browser = browser_panel::offered().then(|| {
        let lit = *open == SidePanel::Browser;
        let acting = (!lit && browser_panel::at_work(session)).then(|| session.agent().to_owned());
        HeaderButton::Browser { lit, acting }
    });
    (browser.into_iter())
        .chain(terminal.map(HeaderButton::Terminal))
        .chain(before.into_iter().map(button))
        .chain(files)
        .chain(after.into_iter().map(button))
        .collect()
}

/// The buttons in a row, and after them what the plugins put in the header themselves: scrolled across where there is no
/// room for them all.
pub(in crate::ui) fn row(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    view: &View<'_>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let state = &live.plugin_views.header;
    let buttons = buttons(live, machine, session, view.panel).into_iter().map(|button| {
        let open = matches!(&button, HeaderButton::Group(group)
            if view.popover == Some(Popover::PanelGroup) && state.group.as_deref() == Some(group.id.as_str()));
        let list = match &button {
            HeaderButton::Group(group) if open => Some(group::list(
                group,
                view.list_active,
                view.list_scroll,
                &Listeners::of(cx),
            )),
            _ => None,
        };
        let button = draw(button, open, Look::Row, view.stops, state, cx);
        match list {
            Some(list) => div()
                .relative()
                .flex_none()
                .child(button)
                .child(list)
                .into_any_element(),
            None => button,
        }
    });
    div()
        .id("header-buttons")
        .debug_selector(|| "header-buttons".into())
        .min_w_0()
        .p(px(RING))
        .flex()
        .items_center()
        .gap(px(2.))
        .scroll_across()
        .track_scroll(&state.scroll)
        .children(buttons)
        .children(plugin_view::header(live, cx))
}

/// The button of the browser alone, where the header is hidden and `session`'s agent operates the browser unseen, the
/// panel `open` being another or none: there is no other way to it.
pub(in crate::ui) fn hidden_browser(
    live: &Live,
    session: &SessionInfo,
    open: &SidePanel,
    stops: &Stops,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let acts = browser_panel::offered() && *open != SidePanel::Browser && browser_panel::at_work(session);
    acts.then(|| {
        let button = HeaderButton::Browser {
            lit: false,
            acting: Some(session.agent().to_owned()),
        };
        draw(button, false, Look::Row, stops, &live.plugin_views.header, cx)
    })
}

/// A button, lit while its list is `open`.
pub(super) fn draw(
    button: HeaderButton,
    open: bool,
    look: Look,
    stops: &Stops,
    state: &group::State,
    cx: &Context<Root>,
) -> AnyElement {
    let single = |id: SharedString, name: &'static str, says: String, lit: bool, press: Press| {
        let control = face(id.clone(), says, lit, look)
            .w(px(SIZE))
            .hover_group(id.clone())
            .hover_now(move |b| b.bg(look.ground()))
            .child(mark(id.clone(), name, ICON, lit));
        let press = act(cx, move |root, window, cx| {
            if look == Look::Island {
                root.leave_gathered();
            }
            press(root, window, cx);
        });
        let stop = stops.stop_in(id, &state.scroll, cx);
        stop.button(control, Some(press)).into_any_element()
    };
    match button {
        HeaderButton::Browser { lit, acting } => {
            let says: String = match &acting {
                _ if lit => i18n::text("browser-close").into(),
                None => i18n::text("browser-open").into(),
                Some(agent) => i18n::text_with("browser-open-acting", [("agent", agent_speaker(agent).into())]),
            };
            let button = single(
                "header-browser".into(),
                "globe",
                says,
                lit,
                Box::new(|root, _, cx| root.toggle_browser(cx)),
            );
            match acting {
                None => button,
                Some(agent) => div()
                    .relative()
                    .flex_none()
                    .child(button)
                    .child(browser_panel::header_mark(&agent))
                    .into_any_element(),
            }
        }
        HeaderButton::Terminal(says) => single(
            "header-terminal-test".into(),
            "terminal",
            says,
            false,
            Box::new(|root, window, cx| root.open_terminal(TERMINAL_TEST, window, cx)),
        ),
        HeaderButton::Files { lit } => single(
            "meta-files".into(),
            "folder-open",
            says(&i18n::text("tabs-files"), Some(&*i18n::text("tabs-files-tip"))),
            lit,
            Box::new(|root, _, cx| root.open_folder(String::new(), cx)),
        ),
        HeaderButton::Panel(panel) => {
            let id = format!("meta-plugin-{}-{}", panel.at.plugin, panel.at.id);
            let says = panel.says();
            let at = panel.at;
            single(
                id.into(),
                panel.icon,
                says,
                panel.lit,
                Box::new(move |root, _, cx| root.toggle_plugin_panel(at.clone(), cx)),
            )
        }
        HeaderButton::Group(group) => {
            let id = group.stop();
            let lit = open || group.lit();
            let control = face(id.clone(), says(&group.label, group.title.as_deref()), lit, look)
                .gap(px(1.))
                .pl(px(7.))
                .pr(px(5.))
                .hover_group(id.clone())
                .hover_now(move |b| b.bg(look.ground()))
                .child(mark(id.clone(), group.icon, ICON, lit))
                .child(mark(id.clone(), "chevron-down", 11., lit));
            let toggle = |by_keys: bool| {
                let of = group.id.clone();
                act(cx, move |root, window, cx| {
                    root.toggle_panel_group(&of, by_keys, window, cx)
                })
            };
            let stop = stops.stop_in(id, &state.scroll, cx);
            let control = stop.presses(control, &[], toggle(false));
            on_keys(control, OPENS_LIST, toggle(true))
                .focus_ring(Some(&stop.focus))
                .into_any_element()
        }
    }
}

/// A button without what it holds: on its ground while it is `lit`.
pub(super) fn face(id: SharedString, says: String, lit: bool, look: Look) -> Stateful<Div> {
    div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .flex_none()
        .h(px(SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(look.radius()))
        .cursor_pointer()
        .when(lit, |b| b.bg(look.ground()))
        .tooltip(tooltip::text(says))
}

/// An icon of the button `id`, in the foreground while that is `lit` or under the pointer.
pub(super) fn mark(id: SharedString, name: &'static str, size: f32, lit: bool) -> impl IntoElement {
    let color = if lit { FOREGROUND() } else { MUTED_FG() };
    icon(name, size, color).group_hover_now(id, |icon| icon.text_color(FOREGROUND()))
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 「自動処理」 screen (gasho-web's `views/automations.tsx`, 4rtofl/Gasho.Epic#251), opened from the sidebar: the
//! automations of each working server (made in a conversation
//! with `gasho-daemon automation`), a switch to pause or resume each, and what they started or let pass, in a table as
//! gasho-web's `DataTable` draws it. gasho-daemon keeps them and runs them; this screen only shows them and pauses them.

use crate::ui::theme::{NEUTRAL_100, NEUTRAL_200};
use crate::ui::theme::{Shade, overlay, rgb, shadow};
use crate::ui::theme::{Tint, alpha};
use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::Duration;

use egpui::layout_motion::layout_motion;
use gasho_gpui::automation::{
    Automation, AutomationFolder, AutomationRun, condition_texts, event_text, folder_text, result_text, skip_text,
    trigger_text,
};
use gasho_gpui::i18n;
use gasho_gpui::local_time;
use gasho_gpui::motion::DurationSpring;
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo};
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Context, Div, Entity, FocusHandle, FontWeight, ScrollHandle, SharedString,
    Window, div, hsla, point, prelude::*, px,
};

use super::anim::{self, HoverColorsExt};
use super::badge::{Tone, badge};
use super::clock::Clock;
use super::icons::icon;
use super::input::{Placeholder, TextInput};
use super::reading;
use super::scrollbar::ScrollbarsExt;
use super::select::{OnPick, SelectOption, select};
use super::tab_stops::{Stops, focusable};
use super::theme::{
    AMBER_400, BACKGROUND, FOREGROUND, MONO, MUTED_FG, NEUTRAL_300, NEUTRAL_800, Ping, RADIUS_2XL, RADIUS_XL, RED_400,
    SUBTLE_FG, TwText, border, switch,
};
use super::tooltip;
use super::{Link, Live, Root, Route, Screen, window_controls};

mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

pub(super) use view::AutomationsView;

/// The runs read from each working server.
const RUNS: u32 = 100;
/// The rows of the table shown at first, and the more shown each time (`pageSize`).
const PAGE: usize = 20;
/// How long an answer is waited for (gasho-web's `sendCommand`).
const WAIT: Duration = Duration::from_secs(60);
/// Below this width the table becomes cards (`cardBreakpoint`).
const CARDS_BELOW: f32 = 640.;
/// How high the table scrolls before its header stays (`maxHeight`).
const TABLE_HIGH: f32 = 520.;
/// How a row moves to where it is laid out anew (`DataTable`'s `{ type: "spring", duration: 0.55, bounce: 0.04 }`).
const ROW_SLIDE: DurationSpring = DurationSpring::new(0.55, 0.04);

/// `DataTable`'s `hairline` and `ring` in the dark: white at 7%.
fn hairline() -> gpui::Rgba {
    overlay(0x12)
}

/// `text-neutral-100`, `-200`.
/// `--surface`, at 40% as a ground (`bg-surface/40`).
const SURFACE_40: Shade = Shade::new(0x121212, 0xfafafa);

/// The column the runs are sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Column {
    At,
    Name,
}

impl Column {
    /// What its heading says: the automations are called Reactions while the trial feature `reactions` shows them so.
    fn header(self, reactions: bool) -> Cow<'static, str> {
        match (self, reactions) {
            (Self::At, _) => i18n::text("reactions-column-time"),
            (Self::Name, false) => i18n::text("reactions-column-automation"),
            (Self::Name, true) => "Reaction".into(),
        }
    }
}

/// A run, with the working server it is of.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct RunRow {
    pub(super) machine: String,
    pub(super) run: AutomationRun,
}

/// What the 「自動処理」 screen keeps and shows ([`AutomationsView`]).
pub(super) struct Automations {
    search: Entity<TextInput>,
    pub(super) sort_focus: FocusHandle,
    /// The switches pressed, by request: the working server and the automation.
    switching: HashMap<String, (String, String)>,
    /// Why a switch did not change, by working server and automation.
    errors: HashMap<(String, String), String>,
    /// The runs read, the latest answers of every working server asked: none until they all answered.
    pub(super) runs: Option<Vec<RunRow>>,
    runs_error: Option<String>,
    /// What the runs were last asked for (gasho-web's `changed`): they are asked again as it changes.
    asked: Option<String>,
    /// The answers waited for, by request: the working server's.
    waiting: HashMap<String, String>,
    /// The answers in so far.
    answers: Vec<(String, CommandResult)>,
    /// The column the runs are sorted by, and whether the other way (descending).
    sort: Option<(Column, bool)>,
    /// How many rows are shown.
    limit: usize,
    /// The table's own scroll, whose header casts a shadow once it has scrolled.
    table_scroll: ScrollHandle,
    /// The focus of the screen's controls Tab goes among.
    pub(super) stops: Stops,
}

impl Automations {
    fn new(cx: &mut Context<AutomationsView>) -> Self {
        let search = cx.new(|cx| {
            TextInput::new(false, "", Placeholder::Text("reactions-filter-automations"), cx)
                .search()
                .on_gray()
                .pass_tab()
        });
        cx.observe(&search, |this, _, cx| {
            // A new search shows the first page again (`setLimit(pageSize)`).
            this.page.limit = PAGE;
            cx.notify();
        })
        .detach();
        Self {
            search,
            sort_focus: cx.focus_handle().tab_stop(true),
            switching: HashMap::new(),
            errors: HashMap::new(),
            runs: None,
            runs_error: None,
            asked: None,
            waiting: HashMap::new(),
            answers: Vec::new(),
            sort: Some((Column::At, true)),
            limit: PAGE,
            table_scroll: ScrollHandle::new(),
            stops: Stops::default(),
        }
    }

    /// Opened from another screen: read again from the start, as gasho-web's view mounts anew. The search names what
    /// the screen calls the automations (`reactions`: Reactions).
    pub(super) fn enter(&mut self, reactions: bool, cx: &mut App) {
        let placeholder = Placeholder::Text(if reactions {
            "reactions-filter"
        } else {
            "reactions-filter-automations"
        });
        self.search.update(cx, |search, cx| {
            search.set_text("", cx);
            search.set_placeholder(placeholder, cx);
        });
        self.errors.clear();
        self.runs = None;
        self.runs_error = None;
        self.asked = None;
        self.waiting.clear();
        self.answers.clear();
        self.sort = Some((Column::At, true));
        self.limit = PAGE;
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        std::iter::once(&self.search)
    }

    /// The connection was lost: no answer comes, and the runs are asked for again once it is back.
    pub(super) fn connection_lost(&mut self) {
        self.switching.clear();
        self.waiting.clear();
        self.answers.clear();
        self.asked = None;
    }

    /// A heading pressed: sorted by it, then the other way, then as read (`clickHeader`).
    pub(super) fn change_sort(&mut self, column: Column) {
        self.sort = match self.sort {
            Some((c, false)) if c == column => Some((column, true)),
            Some((c, true)) if c == column => None,
            _ => Some((column, false)),
        };
    }

    /// Why the switch of the automation `id` of `machine` was refused.
    pub(super) fn error(&self, machine: &str, id: &str) -> Option<&str> {
        self.errors
            .get(&(machine.to_owned(), id.to_owned()))
            .map(String::as_str)
    }

    /// An answer of a working server: whether it was one this screen waited for.
    pub(super) fn result(&mut self, machine: &str, request_id: &str, result: &CommandResult) -> bool {
        if let Some((machine, id)) = self.switching.remove(request_id) {
            if result.ok {
                self.errors.remove(&(machine, id));
            } else {
                let error = (result.error.clone()).unwrap_or_else(|| i18n::text("common-not-changed").into());
                self.errors.insert((machine, id), error);
            }
            return true;
        }
        if self.waiting.remove(request_id).is_some() {
            self.answers.push((machine.to_owned(), result.clone()));
            if self.waiting.is_empty() {
                self.finish_runs();
            }
            return true;
        }
        false
    }

    /// Every answer in: the runs of them all, and the first error (`Promise.all`).
    fn finish_runs(&mut self) {
        let answers = std::mem::take(&mut self.answers);
        self.runs_error = answers
            .iter()
            .find(|(_, r)| !r.ok)
            .map(|(_, r)| r.error.clone().unwrap_or_default());
        self.runs_error = self.runs_error.take().filter(|e| !e.is_empty());
        self.runs = Some(
            answers
                .into_iter()
                .flat_map(|(machine, r)| {
                    r.automation_runs.into_iter().flatten().map(move |run| RunRow {
                        machine: machine.clone(),
                        run,
                    })
                })
                .collect(),
        );
    }

    /// The rows shown of `runs`, each with the name it is shown by: those the search finds, in the order picked.
    fn rows<'a>(&self, runs: Vec<(&'a RunRow, &str)>, typed: &str, offset: i64) -> Vec<&'a RunRow> {
        let query = typed.trim().to_lowercase();
        let mut rows: Vec<(&RunRow, &str)> = runs
            .into_iter()
            .filter(|(r, name)| {
                query.is_empty()
                    || format!("{name} {}", event_text(&r.run.event, offset))
                        .to_lowercase()
                        .contains(&query)
                    || r.run.at.to_string().contains(&query)
            })
            .collect();
        if let Some((column, descending)) = self.sort {
            // Stable, as `sortRows`: rows of the same value keep the order they were read in.
            rows.sort_by(|(a, a_name), (b, b_name)| {
                let order = match column {
                    Column::At => a.run.at.total_cmp(&b.run.at),
                    Column::Name => a_name.to_lowercase().cmp(&b_name.to_lowercase()),
                };
                if descending { order.reverse() } else { order }
            });
        }
        rows.into_iter().map(|(r, _)| r).collect()
    }
}

/// The working servers whose gasho-daemon told its automations.
fn with_automations(live: &Live) -> Vec<(&MachineInfo, &[Automation])> {
    (live.machines.list.iter())
        .filter_map(|m| m.automations.as_deref().map(|a| (m, a)))
        .collect()
}

/// What the runs are read for: the working servers asked and the last runs of their automations. A run changes an
/// automation's `lastRunAt`, so the runs are read again then.
fn runs_key(live: &Live) -> (String, Vec<String>) {
    let asked: Vec<&MachineInfo> = with_automations(live)
        .into_iter()
        .map(|(m, _)| m)
        .filter(|m| m.connected && m.can_automations)
        .collect();
    let key = asked
        .iter()
        .map(|m| {
            let runs: Vec<String> = (m.automations.iter().flatten())
                .map(|a| a.last_run_at.unwrap_or(0.).to_string())
                .collect();
            format!("{}:{}", m.id, runs.join(","))
        })
        .collect::<Vec<_>>()
        .join("|");
    (key, asked.into_iter().map(|m| m.id.clone()).collect())
}

impl Root {
    pub(super) fn automations_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Automations)
    }

    /// Reads the runs again where what they are read for changed, while the screen is open.
    pub(super) fn sync_automation_runs(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        // The Reactions read their own records ([`super::reactions`]).
        if live.route != Route::Automations || !matches!(live.link, Link::Online) || super::reactions::shown(live) {
            return;
        }
        let (key, machines) = runs_key(live);
        if self.automations.read(cx).page.asked.as_ref() == Some(&key) {
            return;
        }
        let none = machines.is_empty();
        self.automations.update(cx, |automations, cx| {
            let page = &mut automations.page;
            page.asked = Some(key);
            page.waiting.clear();
            page.answers.clear();
            if none {
                page.finish_runs();
            }
            cx.notify();
        });
        for machine in machines {
            let request_id = self.request_id();
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let sent = live.send(&ClientToHub::AutomationRuns {
                request_id: request_id.clone(),
                machine: machine.clone(),
                id: None,
                limit: RUNS,
            });
            self.automations.update(cx, |automations, _| {
                let page = &mut automations.page;
                page.waiting.insert(request_id.clone(), machine.clone());
                if let Err(error) = &sent {
                    let not_sent = CommandResult {
                        error: Some(error.to_string()),
                        ..Default::default()
                    };
                    page.result(&machine, &request_id, &not_sent);
                }
            });
            if sent.is_ok() {
                self.automation_timeout(machine, request_id, cx);
            }
        }
    }

    /// No answer in [`WAIT`]: as one that failed.
    fn automation_timeout(&self, machine: String, request_id: String, cx: &mut Context<Self>) {
        self.automations.update(cx, |_, cx| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(WAIT).await;
                this.update(cx, |this, cx| {
                    let no_reply = CommandResult {
                        error: Some(i18n::text("common-no-reply").into()),
                        ..Default::default()
                    };
                    if this.page.result(&machine, &request_id, &no_reply) {
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        });
    }

    /// Pauses or resumes an automation (`automation.set`).
    pub(super) fn set_automation(&mut self, machine: &str, id: &str, enabled: bool, cx: &mut Context<Self>) {
        let mut switching = self.automations.read(cx).page.switching.values();
        if switching.any(|(m, a)| m == machine && a == id) {
            return;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let key = (machine.to_owned(), id.to_owned());
        let sent = live.send(&ClientToHub::AutomationSet {
            request_id: request_id.clone(),
            machine: machine.to_owned(),
            id: id.to_owned(),
            enabled,
        });
        if sent.is_ok() {
            self.automation_timeout(machine.to_owned(), request_id.clone(), cx);
        }
        self.automations.update(cx, |automations, cx| {
            let page = &mut automations.page;
            match sent {
                Ok(()) => {
                    page.errors.remove(&key);
                    page.switching.insert(request_id, key);
                }
                Err(error) => {
                    page.errors.insert(key, error.to_string());
                }
            }
            cx.notify();
        });
    }
}

/// `change` of what the screen keeps, as what an event on it does: the screen alone is drawn again.
fn on_page<E>(
    cx: &Context<Root>,
    change: impl Fn(&mut Automations, &E) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    cx.listener(move |this, event, _, cx| {
        this.automations.update(cx, |automations, cx| {
            change(&mut automations.page, event);
            cx.notify();
        });
    })
}

/// The screen, `width` wide, in a window `narrow` or not.
pub(super) fn render(
    live: &Live,
    page: &Automations,
    width: f32,
    narrow: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machines = with_automations(live);
    let many = machines.len() > 1;
    let clock = &Clock::new(now_ms());
    let padding = super::pages::padding(narrow);
    let content = window_controls::page()
        .debug_selector(|| "automations-content".into())
        .w_full()
        .max_w(px(768.))
        .mx_auto()
        .p(px(padding))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            window_controls::words()
                .tw_text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("reactions-automations")),
        );
    let content = if !live.machines.received {
        content.child(note_box(i18n::text("common-loading")))
    } else {
        let none = machines.iter().all(|(_, a)| a.is_empty());
        let list = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(heading(i18n::text("reactions-automations-list")))
            .when(none, |b| b.child(note_box(i18n::text("reactions-automations-none"))))
            .when(!none, |b| {
                b.children(machines.iter().flat_map(|(m, automations)| {
                    automations
                        .iter()
                        .map(move |a| automation_card(m, a, many, page, clock, cx).into_any_element())
                }))
            });
        content
            .child(list)
            .child(runs_section(live, page, width - 2. * padding < CARDS_BELOW, clock, cx))
    };
    div()
        .id("automations")
        .size_full()
        .flex_1()
        .min_w_0()
        .scroll_down()
        .child(content)
        .scrollbars()
}

fn heading(text: Cow<'static, str>) -> Div {
    div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(text)
}

/// gasho-web's `NOTE`: `rounded-2xl border border-border bg-surface/40 p-4 text-sm text-muted-foreground`.
fn note_box(text: Cow<'static, str>) -> Div {
    div()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE_40, 0x66))
        .p_4()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text)
}

/// gasho-web's `Badge` in its outline look, `neutral`: a border of neutral-800, its words neutral-300.
fn outline_badge(mark: &'static str, words: Cow<'static, str>) -> Div {
    div()
        .flex_none()
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .rounded_full()
        .border_1()
        .border_color(NEUTRAL_800())
        .px(px(10.))
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_300())
        .child(icon(mark, 12., NEUTRAL_300()))
        .child(words)
}

/// An automation's card (gasho-web's `AutomationCard`). A Reaction's draft has its own, with no event, folder nor text
/// to send yet, and a switch that cannot be pressed.
fn automation_card(
    m: &MachineInfo,
    a: &Automation,
    show_server: bool,
    page: &Automations,
    clock: &Clock,
    cx: &Context<Root>,
) -> Div {
    let busy = (page.switching.values()).any(|(machine, id)| *machine == m.id && *id == a.id);
    let error = page.error(&m.id, &a.id).map(str::to_owned);
    let conditions = a.trigger.as_ref().map(condition_texts).unwrap_or_default();
    let can = !busy && m.connected && !a.draft;
    let (machine, id, on) = (m.id.clone(), a.id.clone(), a.enabled);
    let toggle = focusable(
        switch(
            SharedString::from(format!("automation-switch-{}-{}", m.id, a.id)),
            a.enabled,
            can,
        )
        .debug_selector({
            let selector = format!("automation-switch-{}-{}", m.id, a.id);
            move || selector
        })
        .tooltip(tooltip::text(i18n::text(if a.enabled {
            "reactions-enabled"
        } else {
            "reactions-paused"
        })))
        .when(can, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.set_automation(&machine, &id, !on, cx)))
        }),
        &page.stops.get(format!("switch-{}-{}", m.id, a.id), cx),
    );
    let term = |text: Cow<'static, str>| div().text_color(MUTED_FG()).child(text);
    let mut terms: Vec<(Div, Div)> = vec![(
        term(i18n::text("common-folder")),
        div()
            .min_w_0()
            .when(matches!(a.folder, Some(AutomationFolder::Path { .. })), |b| {
                b.font_family(MONO)
            })
            .child(folder_text(a).into_owned()),
    )];
    if let Some(prompt) = &a.prompt {
        terms.push((
            term(i18n::text("reactions-prompt")),
            div()
                .min_w_0()
                .font_family(MONO)
                .child(reading::as_it_reads(prompt, div().child(prompt.clone()))),
        ));
    }
    if show_server {
        terms.push((
            term(i18n::text("reactions-working-server")),
            div().min_w_0().child(m.name.clone()),
        ));
    }
    terms.push((
        term(i18n::text("reactions-last-run")),
        div().min_w_0().child(match a.last_run_at {
            Some(at) if at > 0. => clock.relative(at),
            _ => i18n::text("reactions-never-ran").into(),
        }),
    ));
    let term_width = if show_server { TERM_WIDE } else { TERM_WIDTH };
    let selector = format!("automation-card-{}-{}", m.id, a.id);
    div()
        .debug_selector(move || selector)
        .flex()
        .flex_col()
        .gap_2()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE_40, 0x66))
        .p_4()
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x_2()
                                .gap_y_1()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child(icon("bot", 16., MUTED_FG()))
                                .child(a.name.clone())
                                .child(if a.enabled {
                                    badge(
                                        SharedString::from(format!("automation-on-{}-{}", m.id, a.id)),
                                        Tone::Success,
                                        Some(Ping::Still),
                                        i18n::text("reactions-enabled").into(),
                                        None,
                                    )
                                } else {
                                    badge(
                                        SharedString::from(format!("automation-on-{}-{}", m.id, a.id)),
                                        Tone::Neutral,
                                        Some(Ping::Still),
                                        i18n::text("reactions-paused").into(),
                                        None,
                                    )
                                })
                                .when(a.chrome, |b| {
                                    let id = format!("automation-chrome-{}-{}", m.id, a.id);
                                    b.child(
                                        outline_badge("globe", i18n::text("reactions-with-chrome"))
                                            .id(SharedString::from(id.clone()))
                                            .debug_selector(move || id)
                                            .tooltip(tooltip::text(i18n::text("reactions-with-chrome-tip"))),
                                    )
                                }),
                        )
                        .child(
                            div().mt_1().tw_text_xs().text_color(MUTED_FG()).child(
                                a.trigger
                                    .as_ref()
                                    .map_or_else(|| i18n::text("reactions-draft").into_owned(), trigger_text),
                            ),
                        )
                        .when(!conditions.is_empty(), |b| {
                            let conditions = i18n::listed(&conditions);
                            b.child(div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text_with(
                                "reactions-conditions",
                                [("conditions", conditions.into())],
                            )))
                        }),
                )
                .child(toggle),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_y_1()
                .tw_text_xs()
                .children(terms.into_iter().map(|(dt, dd)| {
                    div()
                        .flex()
                        .gap_x_3()
                        .child(dt.flex_none().w(px(term_width)))
                        .child(dd.flex_1())
                })),
        )
        .when_some(a.error.clone(), |b, e| {
            b.child(div().tw_text_xs().text_color(rgb(AMBER_400)).child(e))
        })
        .when_some(error, |b, e| {
            b.child(div().tw_text_xs().text_color(rgb(RED_400)).child(e))
        })
}

/// The width of the first column of a card's `dl` (`grid-cols-[auto_minmax(0,1fr)]`): its widest term in
/// `text-xs`, 「最後に動いた」, or 「working server」 where it is shown.
const TERM_WIDTH: f32 = 68.;
const TERM_WIDE: f32 = 82.;

/// `DataTable`'s `SortIcon`: two chevrons, the one of the way it is sorted lit, both dim while it is not.
fn sort_icon(state: Option<bool>, color: impl Tint) -> Div {
    let (up, down) = match state {
        Some(false) => (1., 0.2),
        Some(true) => (0.2, 1.),
        None => (0.4, 0.4),
    };
    div()
        .relative()
        .flex_none()
        .size(px(12.))
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(up)
                .child(icon("sort-up", 12., color.tint())),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(down)
                .child(icon("sort-down", 12., color.tint())),
        )
}

/// The record: what the automations started or let pass, the latest first (gasho-web's `Runs`).
fn runs_section(live: &Live, page: &Automations, cards: bool, clock: &Clock, cx: &Context<Root>) -> Div {
    let section = div()
        .flex()
        .flex_col()
        .gap_3()
        .child(heading(i18n::text("reactions-history")));
    let runs = page.runs.as_ref().map(|runs| runs.iter().collect());
    section.child(records(
        live,
        page,
        runs,
        page.runs_error.as_slice(),
        cards,
        clock,
        None,
        cx,
    ))
}

/// What a row of the Reactions' records opens: the post of its run in its Reaction's conversation.
pub(super) type OpenPost = fn(&mut Root, &RunRow, &mut Context<Root>);

/// The records `runs` (none until they are read), with why some could not be read (`errors`, a line each): the table,
/// or 「読み込み中…」.
/// `open_post`: they are the Reactions' (4rtofl/Gasho.Epic#823), called so: a row's event opens its post, its name the
/// Reaction's conversation.
#[allow(clippy::too_many_arguments)]
pub(super) fn records(
    live: &Live,
    page: &Automations,
    runs: Option<Vec<&RunRow>>,
    errors: &[String],
    cards: bool,
    clock: &Clock,
    open_post: Option<OpenPost>,
    cx: &Context<Root>,
) -> Div {
    let section = div()
        .debug_selector(|| "records".into())
        .flex()
        .flex_col()
        .gap_3()
        .children(errors.iter().map(|error| {
            let selector = format!("records-error-{error}");
            div()
                .debug_selector(move || selector)
                .tw_text_xs()
                .text_color(rgb(RED_400))
                .child(error.clone())
        }));
    match runs {
        None => section.child(
            div()
                .debug_selector(|| "records-reading".into())
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("common-loading")),
        ),
        Some(runs) => section.child(table(live, page, runs, cards, clock, open_post, cx)),
    }
}

/// gasho-web's `DataTable` as the record uses it: searched, sorted, 20 rows at a time, cards on a narrow screen.
fn table(
    live: &Live,
    page: &Automations,
    runs: Vec<&RunRow>,
    cards: bool,
    clock: &Clock,
    open_post: Option<OpenPost>,
    cx: &Context<Root>,
) -> Div {
    let offset = clock.offset();
    let typed = page.search.read(cx).text().to_owned();
    let reactions = open_post.is_some();
    // A Reaction's record goes by the name the Reaction has now, as its row shows it; an automation's by the name it
    // ran by, as gasho-web's.
    let runs = (runs.into_iter())
        .map(|r| {
            let now = automation_of(live, r).filter(|_| reactions);
            (r, now.map_or(&r.run.name, |a| &a.name).as_str())
        })
        .collect();
    let rows = page.rows(runs, &typed, offset);
    let count = rows.len();
    let shown: Vec<&RunRow> = rows.into_iter().take(page.limit).collect();
    let order = {
        let mut hasher = DefaultHasher::new();
        shown.iter().for_each(|r| (&r.machine, &r.run.id).hash(&mut hasher));
        hasher.finish()
    };
    let moves = !anim::motion_reduced(cx);
    let toolbar = div()
        .h_11()
        .mb_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .debug_selector(|| "records-search".into())
                .flex()
                .items_center()
                .flex_1()
                .min_w_0()
                .max_w(px(320.))
                .h_9()
                .gap_2()
                .pl_3()
                .pr_3()
                .rounded(px(RADIUS_XL))
                .bg(overlay(0x0d))
                .text_size(px(13.5))
                .child(icon("search", 16., rgb(Shade::new(0xa3a3a3, 0x737373))))
                .child(div().flex_1().min_w_0().child(page.search.clone())),
        )
        .child(
            div()
                .debug_selector(|| "records-count".into())
                .flex_none()
                .text_size(px(12.5))
                .tabular_nums()
                .text_color(SUBTLE_FG())
                .child(i18n::text_with("reactions-runs", [("count", i18n::plain(count))])),
        );
    let body: Vec<AnyElement> = shown
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let id = SharedString::from(format!("automation-run-{}-{}", row.machine, row.run.id));
            let drawn = if cards {
                run_card(live, row, clock, offset, open_post, &page.stops, cx).into_any_element()
            } else {
                run_row(
                    live,
                    row,
                    i + 1 == shown.len(),
                    clock,
                    offset,
                    open_post,
                    &page.stops,
                    cx,
                )
                .into_any_element()
            };
            layout_motion(id, ROW_SLIDE, order, drawn)
                .animated(moves)
                .into_any_element()
        })
        .collect();
    let empty = (count == 0).then(|| {
        div()
            .flex()
            .flex_col()
            .items_center()
            .px_6()
            .py(px(56.))
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("reactions-no-runs"))
    });
    let more = (count > page.limit).then(|| {
        let next = PAGE.min(count - page.limit);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .px_4()
            .py_3()
            .text_size(px(12.5))
            .when(!cards, |b| b.border_t_1().border_color(hairline()))
            .when(cards, |b| b.pt_4())
            .child(div().tabular_nums().text_color(SUBTLE_FG()).child(i18n::text_with(
                "reactions-runs-shown",
                [("total", i18n::plain(count)), ("shown", i18n::plain(shown.len()))],
            )))
            .child(focusable(
                div()
                    .id("automation-runs-more")
                    .h_9()
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .rounded(px(RADIUS_XL))
                    .bg(overlay(0x12))
                    .hover_now(|s| s.bg(overlay(0x1c)))
                    .cursor_pointer()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(NEUTRAL_200())
                    .child(i18n::text_with("reactions-runs-more", [("count", i18n::plain(next))]))
                    .on_click(on_page(cx, |page, _: &ClickEvent| page.limit += PAGE)),
                &page.stops.get("more", cx),
            ))
    });
    let frame = if cards {
        div()
            .flex()
            .flex_col()
            .child(card_header(page, reactions, cx))
            .child(div().flex().flex_col().gap(px(10.)).children(body).children(empty))
            .children(more)
    } else {
        let scrolled = page.table_scroll.offset().y < px(-2.);
        table_frame()
            .child(table_header(page, scrolled, reactions, cx))
            .child(
                div()
                    .id("automation-runs-scroll")
                    .max_h(px(TABLE_HIGH - 44.))
                    .scroll_down()
                    .track_scroll(&page.table_scroll)
                    .child(div().flex().flex_col().children(body).children(empty)),
            )
            .children(more)
    };
    div().w_full().flex().flex_col().child(toolbar).child(frame)
}

/// The shares of the name, the event and the result: the Reactions' record's are gasho-web's `RunsPane`'s
/// (`minmax(0, 1.2fr)`, `minmax(0, 2fr)`, `minmax(0, 1.6fr)`).
fn grows(reactions: bool) -> [f32; 3] {
    if reactions { [1.2, 2., 1.6] } else { [1., 2., 2.] }
}

/// The share of the row each column takes (`110px`, `minmax(0, 1fr)`, `minmax(0, 2fr)`, `minmax(0, 2fr)`), its
/// content `px-3` in it: the padding is in the share, as a grid's track has it.
fn cell(grow: Option<f32>, content: impl IntoElement) -> Div {
    let track = div().min_w_0().flex().items_center();
    let track = match grow {
        None => track.flex_none().w(px(110.)),
        Some(grow) => {
            let mut track = track.flex_basis(px(0.));
            track.style().flex_grow = Some(grow);
            track.style().flex_shrink = Some(1.);
            track
        }
    };
    track.child(div().w_full().min_w_0().px_3().flex().items_center().child(content))
}

fn table_header(page: &Automations, scrolled: bool, reactions: bool, cx: &Context<Root>) -> Div {
    let sortable = |column: Column| {
        let state = page.sort.filter(|(c, _)| *c == column).map(|(_, d)| d);
        let header = div()
            .id(SharedString::from(format!("automation-sort-{column:?}")))
            .h_8()
            .ml(px(-8.))
            .px_2()
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(10.))
            .cursor_pointer()
            .text_color(rgb(if state.is_some() { NEUTRAL_100() } else { SUBTLE_FG() }))
            .hover_now(move |s| {
                if state.is_none() {
                    s.text_color(NEUTRAL_100())
                } else {
                    s
                }
            })
            .child(div().truncate().child(column.header(reactions)))
            .child(sort_icon(
                state,
                if state.is_some() { NEUTRAL_100() } else { SUBTLE_FG() },
            ))
            .on_click(on_page(cx, move |page, _: &ClickEvent| page.change_sort(column)));
        focusable(header, &page.stops.get(format!("sort-{column:?}"), cx))
    };
    let plain = |id: &str| div().truncate().text_color(SUBTLE_FG()).child(i18n::text(id));
    div()
        .flex()
        .items_center()
        .h_11()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .border_b_1()
        .border_color(hairline())
        .bg(alpha(BACKGROUND(), 0xe6))
        .when(scrolled, |b| {
            b.shadow(vec![BoxShadow {
                color: shadow(hsla(0., 0., 0., 0.25)),
                offset: point(px(0.), px(8.)),
                blur_radius: px(16.),
                spread_radius: px(-12.),
                inset: false,
            }])
        })
        .child(cell(None, sortable(Column::At)).h_full())
        .child(cell(Some(grows(reactions)[0]), sortable(Column::Name)).h_full())
        .child(cell(Some(grows(reactions)[1]), plain("reactions-column-event")).h_full())
        .child(cell(Some(grows(reactions)[2]), plain("reactions-column-result")).h_full())
}

/// The frame of the table (`DataTable`'s, not as cards): its corners, its ground, its `shadow-[…]` and its `ring-1`, a
/// 1px line round it, which Tailwind 4 draws as a box-shadow over the others.
fn table_frame() -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .overflow_hidden()
        .bg(BACKGROUND())
        .shadow(vec![
            BoxShadow {
                color: hsla(0., 0., 0., 0.04),
                offset: point(px(0.), px(1.)),
                blur_radius: px(2.),
                spread_radius: px(0.),
                inset: false,
            },
            BoxShadow {
                color: hsla(0., 0., 0., 0.2),
                offset: point(px(0.), px(24.)),
                blur_radius: px(48.),
                spread_radius: px(-32.),
                inset: false,
            },
            BoxShadow {
                color: hairline().into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: false,
            },
        ])
}

/// The cards' header: the column to sort by, and which way (`DataTable`'s `select` and its button).
fn card_header(page: &Automations, reactions: bool, cx: &Context<Root>) -> Div {
    let options = vec![
        SelectOption::new(i18n::text("reactions-sort-none")),
        SelectOption::new(i18n::text("reactions-sort-time")),
        SelectOption::new(i18n::text(if reactions {
            "reactions-sort-reaction"
        } else {
            "reactions-sort-automation"
        })),
    ];
    let selected = match page.sort {
        None => 0,
        Some((Column::At, _)) => 1,
        Some((Column::Name, _)) => 2,
    };
    let listener = on_page(cx, |page, &i: &usize| {
        let way = page.sort.is_none_or(|(_, d)| d);
        page.sort = match i {
            1 => Some((Column::At, way)),
            2 => Some((Column::Name, way)),
            _ => None,
        };
    });
    let pick = Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick;
    let sorted = page.sort.is_some();
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_1()
        .pb_3()
        .child(div().ml_1().flex_1().min_w_0().child(select(
            "automation-runs-sort",
            page.sort_focus.clone(),
            options,
            Some(selected),
            Some(pick),
        )))
        .child(focusable(
            div()
                .id("automation-runs-way")
                .size_10()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_XL))
                .bg(overlay(0x0d))
                .when(!sorted, |b| b.opacity(0.4))
                .when(sorted, |b| {
                    b.cursor_pointer().on_click(on_page(cx, |page, _: &ClickEvent| {
                        page.sort = page.sort.map(|(c, d)| (c, !d));
                    }))
                })
                .child(sort_icon(page.sort.map(|(_, d)| d), Shade::new(0xd4d4d4, 0x404040))),
            &page.stops.get("sort-way", cx),
        ))
}

/// The event a run was for, a link to its page on GitHub where it has one; of a Reaction's, to its post.
fn event_cell(row: &RunRow, offset: i64, open_post: Option<OpenPost>, stops: &Stops, cx: &Context<Root>) -> AnyElement {
    let text = event_text(&row.run.event, offset);
    let focus = stops.get(format!("event-{}-{}", row.machine, row.run.id), cx);
    if let Some(open) = open_post {
        let shown = row.clone();
        let link = div()
            .id(SharedString::from(format!(
                "automation-event-{}-{}",
                row.machine, row.run.id
            )))
            .min_w_0()
            .underline()
            .cursor_pointer()
            .hover_now(|s| s.text_color(FOREGROUND()))
            .child(text)
            .on_click(cx.listener(move |this, _, _, cx| open(this, &shown, cx)));
        return focusable(link, &focus);
    }
    match row.run.event.url.clone() {
        Some(url) => focusable(
            div()
                .id(SharedString::from(format!(
                    "automation-event-{}-{}",
                    row.machine, row.run.id
                )))
                .min_w_0()
                .underline()
                .cursor_pointer()
                .hover_now(|s| s.text_color(FOREGROUND()))
                .child(text)
                .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url))),
            &focus,
        ),
        None => div().min_w_0().child(text).into_any_element(),
    }
}

/// The session a run started (a link while it is there), or why it started none (gasho-web's `RunResult`); in the
/// Reactions' record, what came of it ([`result_text`]), as its post has the session.
fn result_cell(live: &Live, row: &RunRow, reactions: bool, stops: &Stops, cx: &Context<Root>) -> Div {
    let r = &row.run;
    if reactions {
        return div()
            .min_w_0()
            .tw_text_xs()
            .text_color(if r.skipped.is_some() {
                rgb(AMBER_400)
            } else {
                alpha(FOREGROUND(), 0xcc)
            })
            .child(result_text(r));
    }
    let there = r.session_id.as_ref().filter(|id| {
        (live.machines.list.iter())
            .find(|m| m.id == row.machine)
            .is_some_and(|m| m.sessions.iter().any(|s| s.session_id == **id))
    });
    let shown = if let Some(skipped) = skip_text(r) {
        div().text_color(rgb(AMBER_400)).child(skipped).into_any_element()
    } else if let Some(session) = there.cloned() {
        let machine = row.machine.clone();
        focusable(
            div()
                .id(SharedString::from(format!("automation-open-{}-{}", row.machine, r.id)))
                .underline()
                .cursor_pointer()
                .hover_now(|s| s.text_color(FOREGROUND()))
                .child(i18n::text("reactions-open-session"))
                .on_click(cx.listener(move |this, _, _, cx| this.open_session(&machine, &session, cx))),
            &stops.get(format!("open-{}-{}", row.machine, r.id), cx),
        )
    } else {
        div()
            .text_color(MUTED_FG())
            .child(i18n::text("reactions-session-ended"))
            .into_any_element()
    };
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .tw_text_xs()
        .child(shown)
        .when_some(r.error.clone(), |b, e| b.child(div().text_color(MUTED_FG()).child(e)))
}

/// The automation `row` is of, while it is there.
fn automation_of<'a>(live: &'a Live, row: &RunRow) -> Option<&'a Automation> {
    (live.machines.list.iter())
        .find(|m| m.id == row.machine)
        .and_then(|m| m.automations.iter().flatten().find(|a| a.id == row.run.automation_id))
}

/// When a run was: 「3 分前」, and its date and seconds under the pointer.
fn time_cell(row: &RunRow, clock: &Clock) -> impl IntoElement + use<> {
    let id = format!("automation-run-at-{}-{}", row.machine, row.run.id);
    div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id)
        .tooltip(tooltip::text(local_time::date_time(
            row.run.at,
            local_time::offset_seconds((row.run.at / 1000.) as i64),
        )))
        .child(clock.relative(row.run.at))
}

/// The name of a run's automation; a Reaction's, with its emoji or initials, opens its conversation (gasho-web's
/// `RunsPane`), or says it was removed.
fn name_cell(live: &Live, row: &RunRow, open_post: Option<OpenPost>, stops: &Stops, cx: &Context<Root>) -> AnyElement {
    if open_post.is_none() {
        return div().min_w_0().child(row.run.name.clone()).into_any_element();
    }
    let Some(a) = automation_of(live, row) else {
        return div()
            .min_w_0()
            .truncate()
            .font_weight(FontWeight::NORMAL)
            .text_color(MUTED_FG())
            .child(i18n::text_with(
                "reactions-name-deleted",
                [("name", row.run.name.as_str().into())],
            ))
            .into_any_element();
    };
    let (text, emoji) = gasho_gpui::automation::glyph(a);
    let (machine, id) = (row.machine.clone(), a.id.clone());
    let name = format!("automation-name-{}-{}", row.machine, row.run.id);
    let focus = stops.get(format!("name-{}-{}", row.machine, row.run.id), cx);
    let link = div()
        .id(SharedString::from(name.clone()))
        .debug_selector(move || name)
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .hover_now(|s| s.underline())
        .child(
            div()
                .flex_none()
                .text_size(px(if emoji { 14. } else { 12. }))
                .text_color(MUTED_FG())
                .child(text),
        )
        .child(div().min_w_0().truncate().child(a.name.clone()))
        .on_click(cx.listener(move |this, _, _, cx| this.open_reaction(&machine, &id, cx)));
    focusable(link, &focus)
}

#[allow(clippy::too_many_arguments)]
fn run_row(
    live: &Live,
    row: &RunRow,
    last: bool,
    clock: &Clock,
    offset: i64,
    open_post: Option<OpenPost>,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement {
    let pad = |grow, content: AnyElement| cell(grow, div().py(px(14.)).min_w_0().child(content));
    let reactions = open_post.is_some();
    let grow = grows(reactions);
    div()
        .id(SharedString::from(format!(
            "automation-row-{}-{}",
            row.machine, row.run.id
        )))
        .flex()
        .items_center()
        .min_h(px(60.))
        .bg(BACKGROUND())
        .hover_now(|s| s.bg(overlay(0x06)))
        .when(!last, |b| b.border_b_1().border_color(hairline()))
        .text_size(px(13.5))
        .text_color(NEUTRAL_300())
        .child(pad(None, time_cell(row, clock).into_any_element()))
        .child(
            pad(Some(grow[0]), name_cell(live, row, open_post, stops, cx))
                .font_weight(FontWeight::MEDIUM)
                .text_color(NEUTRAL_100()),
        )
        .child(pad(Some(grow[1]), event_cell(row, offset, open_post, stops, cx)))
        .child(pad(
            Some(grow[2]),
            result_cell(live, row, reactions, stops, cx).into_any_element(),
        ))
}

/// A run as a card, on a narrow screen: its automation's name, then the other columns two to a line.
fn run_card(
    live: &Live,
    row: &RunRow,
    clock: &Clock,
    offset: i64,
    open_post: Option<OpenPost>,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement {
    let field = |label: &str, value: AnyElement| {
        div()
            .min_w_0()
            .child(
                div()
                    .mb_1()
                    .text_size(px(11.5))
                    .text_color(SUBTLE_FG())
                    .child(i18n::text(label)),
            )
            .child(div().text_size(px(13.5)).text_color(NEUTRAL_200()).child(value))
    };
    div()
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .border_1()
        .border_color(hairline())
        .p_4()
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(NEUTRAL_100())
                .child(name_cell(live, row, open_post, stops, cx)),
        )
        .child(
            div().mt(px(14.)).flex().flex_wrap().gap_y(px(14.)).children(
                [
                    field("reactions-column-time", time_cell(row, clock).into_any_element()),
                    field("reactions-column-event", event_cell(row, offset, open_post, stops, cx)),
                    field(
                        "reactions-column-result",
                        result_cell(live, row, open_post.is_some(), stops, cx).into_any_element(),
                    ),
                ]
                .into_iter()
                .map(|f| f.w(gpui::relative(0.5)).pr_2()),
            ),
        )
}

// `root_for_test` is the Linux tests' (`ui::tests`), as the other screens' that draw a `Root`.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn run(id: &str, name: &str, at: f64) -> RunRow {
        RunRow {
            machine: "m".into(),
            run: serde_json::from_value(serde_json::json!({
                "id": id, "automationId": "a", "name": name, "at": at, "event": {"kind": "checks", "at": at},
            }))
            .unwrap(),
        }
    }

    /// Runs `check` on a connected root's screen, then quits.
    fn with_page(check: impl FnOnce(&mut Automations) + 'static) {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| crate::ui::tests::root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.automations
                    .update(cx, |automations, _| check(&mut automations.page))
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_record_is_the_latest_first_and_a_heading_sorts_it_then_the_other_way_then_not() {
        with_page(|page| {
            page.runs = Some(vec![run("1", "b", 1.), run("2", "a", 3.), run("3", "c", 2.)]);
            let rows = |page: &Automations, typed: &str| -> Vec<String> {
                let runs = page.runs.iter().flatten().map(|r| (r, r.run.name.as_str())).collect();
                page.rows(runs, typed, 0).iter().map(|r| r.run.id.clone()).collect()
            };
            let ids = |page: &Automations| rows(page, "");
            assert_eq!(ids(page), ["2", "3", "1"]);
            page.change_sort(Column::Name);
            assert_eq!(ids(page), ["2", "1", "3"]);
            page.change_sort(Column::Name);
            assert_eq!(ids(page), ["3", "1", "2"]);
            page.change_sort(Column::Name);
            assert_eq!(ids(page), ["1", "2", "3"]);
            // The search finds the name and the event.
            assert_eq!(rows(page, "A").len(), 1);
            assert_eq!(rows(page, "CI の終了").len(), 3);
        });
    }

    #[test]
    fn the_runs_show_once_every_working_server_answered_with_the_first_error() {
        with_page(|page| {
            page.waiting.insert("r1".into(), "m1".into());
            page.waiting.insert("r2".into(), "m2".into());
            let one = CommandResult {
                ok: true,
                automation_runs: Some(vec![run("1", "a", 1.).run]),
                ..Default::default()
            };
            assert!(page.result("m1", "r1", &one));
            assert!(page.runs.is_none());
            let failed = CommandResult {
                error: Some("読めません".into()),
                ..Default::default()
            };
            assert!(page.result("m2", "r2", &failed));
            assert_eq!(page.runs.as_ref().map(Vec::len), Some(1));
            assert_eq!(page.runs_error.as_deref(), Some("読めません"));
            assert!(!page.result("m2", "r3", &failed));
        });
    }

    // `DataTable`'s frame of the table, `ring-1 ring-white/[0.07]` besides its `shadow-[…]`: Tailwind 4 draws both,
    // the ring a 1px line round the frame, as a box-shadow over the other.
    #[test]
    fn the_table_s_frame_has_gasho_web_s_ring_round_it() {
        let mut frame = table_frame();
        let shadows = frame.style().box_shadow.clone().expect("it has shadows");
        let ring = shadows.last().expect("the ring, over the others");
        assert_eq!(
            (ring.offset, ring.blur_radius, ring.spread_radius, ring.inset),
            (point(px(0.), px(0.)), px(0.), px(1.), false),
            "{shadows:?}"
        );
        assert_eq!(ring.color, hairline().into());
    }

    #[test]
    fn a_switch_refused_says_why_on_its_card() {
        with_page(|page| {
            page.switching.insert("r".into(), ("m".into(), "a".into()));
            assert!(page.result("m", "r", &CommandResult::default()));
            assert_eq!(
                page.errors.get(&("m".into(), "a".into())).map(String::as_str),
                Some("変えられませんでした。")
            );
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gpui::{TestAppContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::tooltip::said_over;
    use super::*;

    // The parent's 2 and 3: gasho-web's `AutomationsView` is `p-4 md:p-6`, 16px in from its page in a window narrower
    // than 768px and 24px from there, by the window's width. Its records' `DataTable` makes the search box `h-10
    // text-[16px]` and hides the count only below `sm` (640px), narrower than any window of Gasho's (720px at the
    // least): so at 720px, the search box is 36px high, with the count beside it.
    #[test]
    fn the_screen_is_16px_in_below_768px_and_24px_from_there_and_its_search_is_as_from_640px() {
        for (width, padding) in [(720., 16.), (767., 16.), (768., 24.), (1280., 24.)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window_for_test(&mut app, |cx| {
                let mut root = root_for_test("m1", "s1", cx);
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = serde_json::from_value(json!([{
                    "id": "m1", "name": "box", "connected": true, "canAutomations": true,
                    "automations": [{"id": "a1", "name": "ci-fix", "enabled": true}]
                }]))
                .expect("a machine");
                live.machines.received = true;
                root.go(Route::Automations, cx);
                root.automations
                    .update(cx, |automations, _| automations.page.runs = Some(Vec::new()));
                root
            });
            cx.simulate_resize(size(px(width), px(900.)));
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let content = cx.debug_bounds("automations-content").expect("the screen is drawn");
            let records = cx.debug_bounds("records").expect("its records are drawn");
            let padding = px(padding);
            assert_eq!(
                (records.left() - content.left(), content.right() - records.right()),
                (padding, padding),
                "{width}"
            );
            let search = cx.debug_bounds("records-search").expect("the search box is drawn");
            assert_eq!(search.size.height, px(36.), "{width}");
            assert!(cx.debug_bounds("records-count").is_some(), "{width}");
        }
    }

    // 4rtofl/Gasho.Epic#1239 (6-12), as gasho-web's `title`s: the mark of Claude in Chrome says what it is, the switch
    // whether the automation is on, and the time of a record its date and seconds, in the table and in a card.
    #[test]
    fn the_marks_the_switches_and_the_times_say_what_they_are_under_the_pointer() {
        const AT: f64 = 1_796_447_040_000.;
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "canAutomations": true,
                "automations": [
                    {"id": "a1", "name": "ci-fix", "enabled": true, "chrome": true},
                    {"id": "a2", "name": "nightly", "enabled": false}
                ]
            }]))
            .expect("a machine");
            live.machines.received = true;
            root.go(Route::Automations, cx);
            let runs = vec![RunRow {
                machine: "m1".into(),
                run: serde_json::from_value(json!({
                    "id": "p1", "automationId": "a1", "name": "ci-fix", "at": AT,
                    "event": {"kind": "manual", "at": AT}
                }))
                .expect("a run"),
            }];
            root.automations
                .update(cx, |automations, _| automations.page.runs = Some(runs));
            root
        });
        let time = local_time::date_time(AT, local_time::offset_seconds((AT / 1000.) as i64));
        for width in [1280., 640.] {
            cx.simulate_resize(size(px(width), px(900.)));
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            for (part, said) in [
                (
                    "automation-chrome-m1-a1",
                    "起動するセッションに Claude in Chrome が付きます",
                ),
                ("automation-switch-m1-a1", "有効"),
                ("automation-switch-m1-a2", "停止中"),
                ("automation-run-at-m1-p1", time.as_str()),
            ] {
                let (says, _) = said_over(cx, part).unwrap_or_else(|| panic!("{part} says something"));
                assert_eq!(says, said, "{part} at {width}");
            }
        }
    }
}

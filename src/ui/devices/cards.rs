// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 端末 screen as gasho-web's `views/devices-cards.tsx` (4rtofl/Gasho.Epic#337): the sentence at the top that says
//! how everything stands (with 「すべて更新」 and 「今すぐ調べる」), then a card for each part: the Gasho server and this
//! app, each working server with its agents, and the browsers in a list. What can be done to one is in its card's
//! 「…」 ([`card_items`]); a card says something only when something is to be done about it
//! ([`gasho_gpui::devices_cards`]). Registering is the 「＋」 by the sections' headings ([`super::register`]).

use crate::ui::touch::ScrollsDown as _;
use std::iter;

use gasho_gpui::{
    bulk_update::{self, UpdateTarget},
    devices_cards::{self, AgentState, CardNote, Mark, Part, PartOf, Run, Summary, SummaryMark, SummaryOf, Tone},
    hub::DeviceInfo,
    i18n,
    motion::Tween,
    state::{MachineInfo, Machines},
    usage::now_ms,
};
use gpui::{
    AnyElement, App, Context, Div, ElementId, FontWeight, Hsla, Rgba, SharedString, Window, div, prelude::*, px,
    relative,
};

use super::super::{
    Link, Live, Root, Screen,
    anim::{self, HoverColors, HoverColorsExt, Slots, TransitionExt},
    badge::{Tone as BadgeTone, badge},
    clock::Clock,
    dialogs::{Menu, MenuAction},
    icons::icon,
    screens,
    scrollbar::ScrollbarsExt,
    tab_stops::focusable,
    theme::{
        AMBER_400, AMBER_950, DESTRUCTIVE, EMERALD_300, EMERALD_400, EMERALD_950, FOREGROUND, HIGHLIGHT, MONO,
        MUTED_FG, NEUTRAL_600, RADIUS_2XL, RADIUS_LG, RADIUS_XL, RED_400, SURFACE, TwText, alpha, border, border_hover,
        button, command_line, rgb, spinning,
    },
    tooltip, trial, window_controls,
};
use super::{Devices, UPDATES_ITEM, register::RegisterTab};

/// gasho-web's `sm:`: the Gasho server's cards side by side, and a card's notes in under its name.
const SM: f32 = 640.;
/// gasho-web's `md:`: the page's wider padding.
const MD: f32 = 768.;
/// The page's width at most (`max-w-[920px]`), its padding in it.
const PAGE_WIDTH: f32 = 920.;
/// gasho-web's `@min-[40rem]` on the sentence at the top, which goes by its own width inside its border and padding:
/// from this one, 「変更を見る」 and 「すべて更新」 lie beside the sentence.
const SUMMARY_WIDE: f32 = 640.;
/// The sentence's padding at its sides (`px-5`).
const SUMMARY_PX: f32 = 20.;
/// The sentence's mark (`size-11`).
const SUMMARY_MARK: f32 = 44.;
/// Its bar as the updates go on (`transition-[width] duration-1000`).
const SUMMARY_BAR: Tween = Tween::TRANSITION.lasting(1000);

/// How wide this app's card is at least with its button beside its name; under it while the card is narrower.
const APP_BUTTON_BESIDE: f32 = 390.;

/// What this app's card shows of its update, which gasho-web's page has not ([`Root::app_update`]): nothing while it is
/// the latest.
#[derive(Default)]
pub(in crate::ui) struct AppUpdate {
    /// Where it stands, for the sentence at the top.
    pub(in crate::ui) part: Option<Part>,
    pub(in crate::ui) note: Option<CardNote>,
    /// Its button.
    pub(in crate::ui) action: Option<AnyElement>,
    /// How much of the new version is downloaded (0 to 1).
    pub(in crate::ui) done: Option<f32>,
}

/// The page, as gasho-web's `DevicesCards`. What goes on moving in it is laid out in `over`, drawn over it; `viewport`
/// is the window's width, which gasho-web's `sm:` and `md:` go by, and `room` what the sidebar leaves the page, which the
/// sentence at the top goes by. `together`: what Gasho Canary keeps of updating all at once; `direct`: its card in the
/// place of the Gasho server's, where there is none ([`Devices::alone`]).
#[allow(clippy::too_many_arguments)]
pub(in crate::ui) fn render(
    live: &Live,
    devices: &Devices,
    together: &trial::Together,
    direct: Option<AnyElement>,
    app: AppUpdate,
    viewport: f32,
    room: f32,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let clock = &Clock::new(now_ms());
    let wide = viewport >= SM;
    let connected = matches!(live.link, Link::Online);
    let machines = &live.machines;
    let latest = machines.latest.as_ref();
    let server = machines.server.as_ref();
    let all = devices.all.as_ref();
    let running = devices.updating_all();
    // What a run of all at once gave up on (Gasho Canary's update-together), where 「すべて更新」 tells of none.
    let gave_up = |machine: Option<&str>| trial::update_together_failure(together, machine);
    let Standing {
        hub,
        machines: machine_parts,
        summary,
        count,
        changes,
    } = standing(live, devices, together, app.part.as_ref(), true, clock);
    let waiting = |machine: Option<&str>| running && all.is_some_and(|a| a.waits(machine));
    let failure = |machine: Option<&str>| {
        (all.and_then(|a| a.failures.get(&machine.map(str::to_owned))).cloned()).or_else(|| gave_up(machine))
    };
    let checking = latest.is_some_and(|l| l.checking);

    let alone = devices.alone.get();
    let hub_card = direct.unwrap_or_else(|| {
        part_card(
            "hub",
            "server",
            i18n::text("common-gasho-server"),
            match server.filter(|_| connected) {
                Some(s) => format!("gasho-hub {}", s.version),
                None => i18n::text("devices-hub-version-unknown").into(),
            },
            devices_cards::mark_of(&hub, waiting(None)),
            devices_cards::hub_notes(server, connected, hub.lost, failure(None).as_deref(), clock),
            card_menu(live, devices, None, cx),
            wide,
            over,
        )
    });
    // `max-w-[920px] p-4 md:px-7 md:py-8`, its padding in its width.
    let (px_page, py_page) = if viewport >= MD { (28., 32.) } else { (16., 16.) };
    let page_width = room.min(PAGE_WIDTH) - 2. * px_page;
    // This app, where gasho-web's page has gasho-web's card.
    let app_width = if wide { (page_width - 12.) / 2. } else { page_width };
    let app_card = app_card(app, app_width >= APP_BUTTON_BESIDE, wide, over);
    let server_cards = if wide {
        div()
            .flex()
            .items_start()
            .gap_3()
            .child(div().flex_1().min_w_0().flex().flex_col().child(hub_card))
            .child(div().flex_1().min_w_0().flex().flex_col().child(app_card))
    } else {
        div().flex().flex_col().gap_3().child(hub_card).child(app_card)
    };

    let rows = devices.rows.as_deref();
    // The working servers the Gasho server knows (each has connected once), then the ones registered that never did.
    let never: Vec<&DeviceInfo> = (rows.into_iter().flatten())
        .filter(|d| d.kind == "machine" && !machines.list.iter().any(|m| m.id == d.id))
        .collect();
    let machine_section = if !connected {
        note_box("devices-shown-once-connected").into_any_element()
    } else if !machines.received {
        // Before the Gasho server's first snapshot, no working server is known yet.
        note_box("common-loading").into_any_element()
    } else if machines.list.is_empty() && never.is_empty() {
        note_box("devices-no-machines").into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(machines.list.iter().zip(&machine_parts).map(|(m, part)| {
                let notes =
                    devices_cards::machine_notes(m, latest, part.lost, failure(Some(m.id.as_str())).as_deref(), clock);
                machine_card(
                    live,
                    devices,
                    m,
                    devices_cards::mark_of(part, waiting(Some(m.id.as_str()))),
                    notes,
                    wide,
                    clock,
                    over,
                    cx,
                )
            }))
            .children(never.iter().map(|d| {
                let seen = match d.last_seen_at {
                    Some(at) => offline_since(clock.relative(at)),
                    None => i18n::text("devices-not-connected-yet").into(),
                };
                let id = d.id.clone();
                card()
                    .debug_selector(move || format!("devices-machine-{id}"))
                    .child(card_header(
                        &d.id,
                        "monitor",
                        d.name.clone(),
                        status_line(false, seen).into_any_element(),
                        None,
                        card_menu(live, devices, Some(d.id.as_str()), cx),
                        over,
                    ))
                    .into_any_element()
            }))
            .into_any_element()
    };

    let browser_section = if !connected {
        note_box("devices-shown-once-connected").into_any_element()
    } else if let Some(error) = devices.error.clone() {
        div()
            .tw_text_sm()
            .text_color(DESTRUCTIVE())
            .child(error)
            .into_any_element()
    } else if let Some(rows) = rows {
        card()
            .children(
                (rows.iter().filter(|d| d.kind == "browser"))
                    .enumerate()
                    .map(|(i, d)| browser_row(live, devices, d, i > 0, clock, cx)),
            )
            .into_any_element()
    } else {
        note_box("common-loading").into_any_element()
    };

    // The Senjus, while the trial feature senju is enabled (gasho-web's `senjuEnabled`): what the Gasho server last told
    // of them is not shown while it cannot be reached.
    let senju_section = screens::shown_senju(live).map(|list| {
        let body = if !connected {
            note_box("devices-shown-once-connected")
                .debug_selector(|| "senju-offline".into())
                .into_any_element()
        } else if list.is_empty() {
            note_box("devices-no-senju").into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .children(
                    list.iter()
                        .map(|s| screens::senju_card(live, devices, together, s, wide, clock, over, cx)),
                )
                .into_any_element()
        };
        section(section_heading("senju", "Senju", None, devices, connected, cx), body)
            .debug_selector(|| "senju-section".into())
            .into_any_element()
    });

    // What the page holds is the scrolled box's own, one after another, so that the sentence at the top is its item to
    // scroll to (gasho-web's `section: "updates"`, which the settings' versions open the screen with).
    let item = move |item: AnyElement| {
        window_controls::page()
            .w_full()
            .max_w(px(PAGE_WIDTH))
            .mx_auto()
            .px(px(px_page))
            .flex()
            .flex_col()
            .child(item)
            .into_any_element()
    };
    // The sentence's own width: the page's, in its padding, less the sentence's border and padding.
    let summary_wide = page_width - 2. * (SUMMARY_PX + 1.) >= SUMMARY_WIDE;
    if devices.to_updates.take() {
        devices.scroll.scroll_to_top_of_item(UPDATES_ITEM);
    }
    // The code of the dialog over the screen counts down, and its copy button shows a check for a while: drawn again
    // with the screen's clock.
    if let Some(d) = super::register::open(live, cx) {
        d.redraw_with(clock);
    }
    let screen = div()
        .id("devices")
        .size_full()
        .flex_1()
        .min_w_0()
        .scroll_down()
        .track_scroll(&devices.scroll)
        .py(px(py_page))
        .flex()
        .flex_col()
        .gap_6()
        .child(item(
            window_controls::words()
                .tw_text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("devices-title"))
                .into_any_element(),
        ))
        .children((!alone).then(|| {
            item(summary_panel(
                &summary,
                count,
                changes,
                checking,
                running,
                summary_wide,
                devices,
                over,
                cx,
            ))
        }))
        .child(item(
            section(
                section_heading("hub", i18n::text("common-gasho-server"), None, devices, connected, cx),
                server_cards.into_any_element(),
            )
            .into_any_element(),
        ))
        .child(item(
            section(
                section_heading(
                    "machines",
                    i18n::text("devices-machines"),
                    (!alone).then_some(RegisterTab::Machine),
                    devices,
                    connected,
                    cx,
                ),
                machine_section,
            )
            .into_any_element(),
        ))
        .children(senju_section.map(item))
        .children((!alone).then(|| {
            item(
                section(
                    section_heading(
                        "browsers",
                        i18n::text("devices-browsers"),
                        Some(RegisterTab::Browser),
                        devices,
                        connected,
                        cx,
                    ),
                    browser_section,
                )
                .into_any_element(),
            )
        }))
        .scrollbars()
        .handle(&devices.scroll);
    devices.redraw_at.set(clock.changes.get());
    screen
}

/// How everything stands: each part, the sentence at the top, and how many 「すべて更新」 updates.
pub(in crate::ui) struct Standing {
    pub(in crate::ui) hub: Part,
    /// The working servers', in their order.
    pub(in crate::ui) machines: Vec<Part>,
    pub(in crate::ui) summary: Summary,
    pub(in crate::ui) count: usize,
    /// Where the changes are told.
    pub(in crate::ui) changes: Option<String>,
}

/// `app`: where this app's update stands. `logins`: whether the sentence tells of an agent not logged in to.
pub(in crate::ui) fn standing(
    live: &Live,
    devices: &Devices,
    together: &trial::Together,
    app: Option<&Part>,
    logins: bool,
    clock: &Clock,
) -> Standing {
    let connected = matches!(live.link, Link::Online);
    let machines = &live.machines;
    let latest = machines.latest.as_ref();
    let server = machines.server.as_ref();
    // 「すべて更新」's items: what each part is updated to, unless it went back by itself from that very version.
    let targets = bulk_update::targets(machines);
    let all = devices.all.as_ref();
    let part_of = |machine: Option<&str>| {
        let key = machine.map(str::to_owned);
        PartOf {
            latest,
            to: (targets.iter())
                .find(|t| t.machine.as_deref() == machine)
                .map(|t| t.version.clone()),
            started: devices.started.get(&key).map(String::as_str),
            failure: all.and_then(|a| a.failures.get(&key)).map(String::as_str),
        }
    };
    let hub = devices_cards::hub_part(server, connected, &part_of(None), clock);
    let machine_parts: Vec<Part> = (machines.list.iter())
        .map(|m| devices_cards::machine_part(m, &part_of(Some(m.id.as_str())), clock))
        .collect();
    // While the Gasho server cannot be reached, what it last told of the working servers is not shown.
    let parts: Vec<Part> = iter::once(hub.clone())
        .chain(machine_parts.iter().filter(|_| connected).cloned())
        .collect();
    let run = all
        .and_then(|a| a.running().zip(a.progress()))
        .map(|(target, (index, total, name))| Run {
            machine: target.machine.as_deref(),
            name,
            index,
            total,
        });
    let logins = if logins {
        devices_cards::login_problems(&machines.list)
    } else {
        vec![]
    };
    let summary = devices_cards::summarize(
        &SummaryOf {
            parts: &parts,
            run,
            connected,
            latest,
            logins: &logins,
            db_failing: connected && server.is_some_and(|s| s.db_write_failed.is_some()),
            version: server.map(|s| s.version.as_str()),
            app,
        },
        clock,
    );
    let (summary, count) = trial::update_together_summary(
        live,
        together,
        summary,
        targets.len(),
        parts.iter().any(|part| part.manual.is_some()),
    );
    let changes = changes_url(machines, &targets);
    Standing {
        hub,
        machines: machine_parts,
        summary,
        count,
        changes,
    }
}

/// What this app's card says of it: its program and version, as gasho-web's says gasho-web's.
pub(in crate::ui) fn app_version() -> String {
    format!("gasho-gpui {}", env!("CARGO_PKG_VERSION"))
}

/// The changes of the first part 「すべて更新」 updates, from the version it runs: the Gasho server's, else a
/// working server's whose version is known (gasho-web's `changes`).
fn changes_url(machines: &Machines, targets: &[UpdateTarget]) -> Option<String> {
    let hub = (targets.iter().find(|t| t.machine.is_none()))
        .zip(machines.server.as_ref())
        .map(|(t, s)| bulk_update::changes_url(true, &s.version, &t.version));
    hub.or_else(|| {
        targets.iter().find_map(|t| {
            let m = machines
                .list
                .iter()
                .find(|m| Some(m.id.as_str()) == t.machine.as_deref())?;
            Some(bulk_update::changes_url(
                false,
                m.daemon_version.as_deref()?,
                &t.version,
            ))
        })
    })
}

/// gasho-web's `SECTION_HEADING` with its 「＋」, which opens the registration on `register`'s tab and cannot be pressed
/// while the Gasho server cannot be reached. `key` tells the section apart from the others.
fn section_heading(
    key: &'static str,
    title: impl Into<SharedString>,
    register: Option<RegisterTab>,
    devices: &Devices,
    connected: bool,
    cx: &Context<Root>,
) -> Div {
    div()
        .debug_selector(move || format!("devices-heading-{key}"))
        .flex()
        .min_h_8()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_FG())
                .child(title.into()),
        )
        .children(register.map(|tab| {
            let (id, does) = match tab {
                RegisterTab::Machine => ("register-machine", "devices-add-machine"),
                _ => ("register-browser", "devices-add-browser"),
            };
            focusable(
                div()
                    .id(id)
                    .debug_selector(move || format!("devices-{id}"))
                    .tooltip(tooltip::text(i18n::text(does)))
                    .size_8()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .child(icon("plus", 15., alpha(FOREGROUND(), 0xcc)))
                    .hover_colors(
                        HoverColors::default().border(border(), if connected { border_hover() } else { border() }),
                    )
                    .when(!connected, |b| b.opacity(0.5))
                    .when(connected, |b| {
                        b.cursor_pointer().on_click(
                            cx.listener(move |this, _, window, cx| this.open_device_register(tab, window, cx)),
                        )
                    }),
                &devices.stops.get(id, cx),
            )
        }))
}

/// A section of the page: its heading over what it holds (`flex flex-col gap-2.5`).
fn section(heading: Div, body: AnyElement) -> Div {
    div().flex().flex_col().gap(px(10.)).child(heading).child(body)
}

/// gasho-web's `NOTE_BOX`: the text `id`, which a section says while it has nothing to show.
fn note_box(id: &str) -> Div {
    div()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .px_5()
        .py_4()
        .text_size(px(13.))
        .text_color(MUTED_FG())
        .child(i18n::text(id))
}

/// gasho-web's `CARD`: `rounded-xl border border-border bg-surface/40`.
pub(in crate::ui) fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE(), 0x66))
}

/// The look of the sentence's mark (`SUMMARY_MARK`): its icon, its ground and its color, and whether it turns.
fn summary_look(mark: SummaryMark) -> (&'static str, Rgba, Hsla, bool) {
    let raised = HIGHLIGHT();
    let emerald = rgb(EMERALD_950);
    match mark {
        SummaryMark::Latest => ("check", raised, MUTED_FG().into(), false),
        SummaryMark::Done => ("check", emerald, rgb(EMERALD_300).into(), false),
        SummaryMark::Up => ("arrow-up", emerald, rgb(EMERALD_300).into(), false),
        SummaryMark::Busy => ("loader-circle", raised, alpha(FOREGROUND(), 0xcc).into(), true),
        SummaryMark::Warn => (
            "triangle-alert",
            alpha(rgb(AMBER_950), 0xb3),
            rgb(AMBER_400).into(),
            false,
        ),
        SummaryMark::Off => ("wifi-off", raised, MUTED_FG().into(), false),
    }
}

/// The sentence at the top (gasho-web's `SummaryPanel`): how everything stands, and 「変更を見る」, 「すべて更新（N）」
/// and 「今すぐ調べる」 where it offers them. 「今すぐ調べる」 stays at the right of the sentence's line however narrow the
/// panel is (4rtofl/Gasho.Epic#970); the other two go under the sentence while the panel is not `wide`, and beside it,
/// 8px from 「今すぐ調べる」, while it is.
#[allow(clippy::too_many_arguments)]
fn summary_panel(
    summary: &Summary,
    count: usize,
    changes: Option<String>,
    checking: bool,
    running: bool,
    wide: bool,
    devices: &Devices,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let (glyph, ground, color, spins) = summary_look(summary.mark);
    let mark = if spins {
        anim::spinner("devices-summary-busy", glyph, 20., color)
            .over(over)
            .into_any_element()
    } else {
        icon(glyph, 20., color).into_any_element()
    };
    let update = summary.update && count > 0;
    let all_enabled = update && !running;
    let sentence = div()
        .flex()
        .items_center()
        .gap_4()
        .child(
            div()
                .debug_selector(|| "devices-summary-mark".into())
                .size(px(SUMMARY_MARK))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_XL))
                .bg(ground)
                .child(mark),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(px(17.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(summary.title.clone()),
                )
                .children(
                    summary
                        .sub
                        .clone()
                        .map(|sub| div().text_size(px(13.)).text_color(MUTED_FG()).child(sub)),
                )
                .children(summary.bar.map(|bar| {
                    let bar = (bar * 100.).round() as f32 / 100.;
                    div().mt_1().h_1().rounded_full().bg(HIGHLIGHT()).child(
                        div()
                            .debug_selector(|| "devices-summary-bar".into())
                            .h_1()
                            .rounded_full()
                            .bg(alpha(FOREGROUND(), 0xcc))
                            .with_transition("devices-summary-bar", bar, SUMMARY_BAR, |fill, bar| {
                                fill.w(relative(bar))
                            }),
                    )
                })),
        );
    let updates = update.then(|| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .map(|b| {
                if wide {
                    // `-mr-2` against the gap: 8px from 「今すぐ調べる」.
                    b.flex_none().mr(px(-8.))
                } else {
                    // Under the sentence, from where it starts beside its mark.
                    b.pl(px(SUMMARY_MARK + 16.))
                }
            })
            .children(changes.map(|url| {
                focusable(
                    div()
                        .id("devices-changes")
                        .debug_selector(|| "devices-changes".into())
                        .h_9()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        // `-ml-2` under the sentence: its words in line with the sentence's.
                        .when(!wide, |b| b.ml(px(-8.)))
                        .text_size(px(13.))
                        .cursor_pointer()
                        .hover_colors(HoverColors::default().text(alpha(FOREGROUND(), 0xcc), FOREGROUND()))
                        .child(i18n::text("devices-see-changes"))
                        .child(icon("external-link", 14., alpha(FOREGROUND(), 0xcc)))
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                    &devices.stops.get("changes", cx),
                )
            }))
            .child(focusable(
                button(
                    "devices-update-all",
                    i18n::text_with("devices-update-all", [("count", i18n::plain(count))]),
                    all_enabled,
                )
                .debug_selector(|| "devices-update-all".into())
                .h_9()
                .px_4()
                .text_size(px(13.))
                .when(all_enabled, |b| {
                    b.on_click(cx.listener(|this, _, window, cx| this.ask_update_all(window, cx)))
                }),
                &devices.stops.get("update-all", cx),
            ))
    });
    let check = summary.check.then(|| {
        let enabled = !checking;
        let glyph = if checking {
            spinning("devices-checking", "refresh-cw", 15., MUTED_FG(), 1., over)
        } else {
            icon("refresh-cw", 15., MUTED_FG()).into_any_element()
        };
        focusable(
            icon_button("devices-latest", glyph, enabled)
                .debug_selector(|| "devices-latest".into())
                .tooltip(tooltip::text(i18n::text("devices-check-now")))
                .border_1()
                .border_color(border())
                .when(enabled, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.check_latest(cx)))
                }),
            &devices.stops.get("latest", cx),
        )
    });
    let panel = div()
        .debug_selector(|| "devices-summary".into())
        .flex()
        .flex_col()
        .gap_3()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE(), 0x66))
        .px(px(SUMMARY_PX))
        .py_4();
    if wide {
        panel.child(sentence.children(updates).children(check))
    } else {
        // Laid out from the bottom: drawn before the sentence's line, the two under it come before 「今すぐ調べる」 for
        // Tab, which goes in the order drawn, as gasho-web's DOM has them.
        panel
            .flex_col_reverse()
            .children(updates)
            .child(sentence.children(check))
    }
    .into_any_element()
}

/// gasho-web's `ICON_BUTTON`: 36 square, muted, raised under the pointer, at half where it cannot be pressed.
fn icon_button(id: impl Into<ElementId>, glyph: AnyElement, enabled: bool) -> anim::Hovered<gpui::Stateful<Div>> {
    div()
        .id(id)
        .size_9()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .child(glyph)
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
        .hover_colors(HoverColors::default().bg(
            alpha(HIGHLIGHT(), 0),
            if enabled { HIGHLIGHT() } else { alpha(HIGHLIGHT(), 0) },
        ))
}

/// The mark at the right of a card (gasho-web's `MarkView`).
fn mark_view(key: &str, mark: Mark, over: &Slots) -> AnyElement {
    match mark {
        Mark::Busy => anim::spinner(
            SharedString::from(format!("card-busy-{key}")),
            "loader-circle",
            16.,
            MUTED_FG(),
        )
        .over(over)
        .into_any_element(),
        Mark::Waiting => div()
            .flex_none()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text("devices-queued"))
            .into_any_element(),
        Mark::To(version) => div()
            .flex_none()
            .font_family(MONO)
            .tw_text_xs()
            .text_color(rgb(EMERALD_300))
            .child(i18n::from_to(None, &version))
            .into_any_element(),
        Mark::Done => icon("check", 16., rgb(EMERALD_300)).into_any_element(),
        Mark::Warn => icon("triangle-alert", 16., rgb(AMBER_400)).into_any_element(),
        Mark::Failed => icon("circle-x", 16., rgb(RED_400)).into_any_element(),
    }
}

/// A card's head (gasho-web's `CardHeader`): its icon, its name over `sub`, its mark and its 「…」. `key` tells its mark
/// apart from the other cards'.
pub(in crate::ui) fn card_header(
    key: &str,
    glyph: &'static str,
    name: impl Into<SharedString>,
    sub: AnyElement,
    mark: Option<Mark>,
    menu: Option<AnyElement>,
    over: &Slots,
) -> Div {
    div()
        .flex()
        .min_h(px(60.))
        .items_center()
        .gap_3()
        .py(px(10.))
        .pr(px(10.))
        .pl_4()
        .child(icon(glyph, 20., MUTED_FG()))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .debug_selector(|| format!("card-name-{key}"))
                        .truncate()
                        .tw_text_base()
                        .font_weight(FontWeight::MEDIUM)
                        .child(name.into()),
                )
                .child(div().tw_text_xs().text_color(MUTED_FG()).child(sub)),
        )
        .children(mark.map(|mark| mark_view(key, mark, over)))
        .children(menu)
}

/// What a card says when something is to be done about it (gasho-web's `Notes`).
pub(in crate::ui) fn notes(id: &str, notes: Vec<CardNote>, wide: bool) -> Option<Div> {
    (!notes.is_empty()).then(|| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .pb(px(14.))
            .when(wide, |b| b.pl_12())
            .children(notes.into_iter().enumerate().map(|(i, n)| {
                let color: Hsla = match n.tone {
                    Tone::Muted => MUTED_FG().into(),
                    Tone::Warn => rgb(AMBER_400).into(),
                    Tone::Error => rgb(RED_400).into(),
                };
                div()
                    .child(
                        div()
                            .debug_selector(|| format!("{id}-note-{i}"))
                            .tw_text_xs()
                            .text_color(color)
                            .child(n.text),
                    )
                    .children(n.detail.map(|detail| {
                        div()
                            .mt_1()
                            .font_family(MONO)
                            .text_size(px(11.))
                            .text_color(MUTED_FG())
                            .child(detail)
                    }))
                    .children(n.command.map(|command| {
                        let name = SharedString::from(format!("{id}-command-{i}"));
                        command_line(name.clone(), command).debug_selector(|| name.to_string())
                    }))
            }))
    })
}

/// This app's card: its version, and its update, asked for by the button at its right (`beside`) or under its name.
fn app_card(app: AppUpdate, beside: bool, wide: bool, over: &Slots) -> AnyElement {
    let sub = div()
        .flex()
        .flex_wrap()
        .child(div().font_family(MONO).child(app_version()))
        .child(i18n::in_a_row(["", &i18n::text("devices-this-app")]));
    let (at_right, under) = if beside { (app.action, None) } else { (None, app.action) };
    // In line with the notes under the name.
    let inset = |b: Div| b.px_4().when(wide, |b| b.pl_12());
    card()
        .debug_selector(|| "devices-card-app".into())
        .child(card_header(
            "app",
            "app-window",
            "GPUI",
            sub.into_any_element(),
            None,
            at_right.map(|action| div().flex_none().pr(px(6.)).child(action).into_any_element()),
            over,
        ))
        .children(app.done.map(|done| {
            inset(div()).pb(px(6.)).child(
                div()
                    .debug_selector(|| "app-progress".into())
                    .h_1()
                    .rounded_full()
                    .bg(HIGHLIGHT())
                    .child(
                        div()
                            .debug_selector(|| "app-progress-done".into())
                            .h_1()
                            .rounded_full()
                            .bg(alpha(FOREGROUND(), 0xcc))
                            .w(relative(done)),
                    ),
            )
        }))
        .children(notes("app", app.note.into_iter().collect(), wide))
        .children(under.map(|action| inset(div()).pb(px(14.)).flex().child(action)))
        .into_any_element()
}

/// The Gasho server's card (gasho-web's `PartCard`).
#[allow(clippy::too_many_arguments)]
fn part_card(
    id: &'static str,
    glyph: &'static str,
    name: impl Into<SharedString>,
    sub: String,
    mark: Option<Mark>,
    card_notes: Vec<CardNote>,
    menu: Option<AnyElement>,
    wide: bool,
    over: &Slots,
) -> AnyElement {
    card()
        .debug_selector(move || format!("devices-card-{id}"))
        .child(card_header(
            id,
            glyph,
            name,
            div().font_family(MONO).child(sub).into_any_element(),
            mark,
            menu,
            over,
        ))
        .children(notes(id, card_notes, wide))
        .into_any_element()
}

/// 「オフライン・3 分前」: not connected, and since when.
pub(in crate::ui) fn offline_since(ago: String) -> String {
    i18n::dotted([i18n::text("common-offline"), ago.into()])
}

/// When a device was last connected (`at`), as `ago` tells it; a hyphen where it is not known, as gasho-web's
/// `relativeTime`.
pub(in crate::ui) fn last_seen(at: Option<f64>, ago: impl FnOnce(f64) -> String) -> String {
    at.map_or_else(|| "-".into(), ago)
}

/// Whether it is connected, by a dot, and `text` (gasho-web's `StatusLine`).
pub(in crate::ui) fn status_line(connected: bool, text: impl IntoElement) -> Div {
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(6.))
        .child(div().flex_none().size(px(6.)).rounded_full().bg(if connected {
            rgb(EMERALD_400)
        } else {
            NEUTRAL_600()
        }))
        .child(div().min_w_0().child(text))
}

/// A working server's card (gasho-web's `MachineCard`): whether it is connected, its gasho-daemon, and its agents, a
/// line each.
#[allow(clippy::too_many_arguments)]
fn machine_card(
    live: &Live,
    devices: &Devices,
    m: &MachineInfo,
    mark: Option<Mark>,
    card_notes: Vec<CardNote>,
    wide: bool,
    clock: &Clock,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let hub_version = live.machines.server.as_ref().map(|s| s.version.as_str());
    let lines = devices_cards::agent_lines(m, hub_version);
    let version = match &m.daemon_version {
        Some(v) => format!("gasho-daemon {v}"),
        None => i18n::text("devices-version-unknown").into(),
    };
    let state = if m.connected {
        i18n::text("common-connected").into()
    } else {
        offline_since(last_seen(m.last_seen, |at| clock.relative(at)))
    };
    let sub = status_line(
        m.connected,
        div()
            .flex()
            .flex_wrap()
            .child(format!("{state}{}", i18n::text("common-dot")))
            .child(
                div()
                    .when(m.daemon_version.is_some(), |b| b.font_family(MONO))
                    .child(version),
            ),
    );
    let id = m.id.clone();
    card()
        .debug_selector(move || format!("devices-machine-{id}"))
        .child(card_header(
            &m.id,
            "monitor",
            m.name.clone(),
            sub.into_any_element(),
            mark,
            card_menu(live, devices, Some(m.id.as_str()), cx),
            over,
        ))
        .children(notes(&format!("machine-{}", m.id), card_notes, wide))
        .children(lines.into_iter().enumerate().map(|(i, a)| {
            let dot = match a.state {
                AgentState::Ok => rgb(EMERALD_400),
                AgentState::Problem => rgb(AMBER_400),
                AgentState::Absent => NEUTRAL_600(),
            };
            let problem = a.state == AgentState::Problem;
            div()
                .border_t_1()
                .border_color(alpha(border(), 0x99))
                .px_4()
                .py_2()
                .child(
                    div()
                        .debug_selector(|| format!("agent-{}-{i}", m.id))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(10.))
                        .gap_y(px(2.))
                        .text_size(px(13.))
                        .child(div().flex_none().size(px(6.)).rounded_full().bg(dot))
                        .child(div().text_color(alpha(FOREGROUND(), 0xe6)).child(a.name))
                        .children(
                            a.version
                                .map(|v| div().font_family(MONO).tw_text_xs().text_color(MUTED_FG()).child(v)),
                        )
                        .children(a.note.map(|note| {
                            div()
                                .ml_auto()
                                .min_w_0()
                                .text_right()
                                .tw_text_xs()
                                .text_color(if problem { rgb(AMBER_400) } else { MUTED_FG() })
                                .child(note)
                        })),
                )
                .children(a.command.map(|command| {
                    let name = SharedString::from(format!("agent-command-{}-{i}", m.id));
                    div()
                        .pl_4()
                        .child(command_line(name.clone(), command.to_owned()).debug_selector(|| name.to_string()))
                }))
        }))
        .into_any_element()
}

/// A browser of the list (gasho-web's `li` of 「ブラウザ」): a phone's icon or a laptop's, its name, 「この端末」, its last
/// connection, and its 「…」.
fn browser_row(
    live: &Live,
    devices: &Devices,
    d: &DeviceInfo,
    divided: bool,
    clock: &Clock,
    cx: &Context<Root>,
) -> AnyElement {
    let phone = d.name.contains("iPhone") || d.name.contains("Android");
    let id = d.id.clone();
    div()
        .debug_selector(move || format!("devices-browser-{id}"))
        .flex()
        .min_w_0()
        .items_center()
        .gap_3()
        .py(px(6.))
        .pr(px(10.))
        .pl_4()
        .when(divided, |b| b.border_t_1().border_color(border()))
        .child(icon(if phone { "smartphone" } else { "laptop" }, 18., MUTED_FG()))
        .child(
            div()
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(d.name.clone()),
        )
        .when(d.current, |b| {
            b.child(badge(
                SharedString::from(format!("this-device-{}", d.id)),
                BadgeTone::Neutral,
                None,
                i18n::text("devices-this-device").into(),
                None,
            ))
        })
        .child(
            div()
                .id(SharedString::from(format!("last-seen-{}", d.id)))
                .debug_selector(|| format!("devices-last-seen-{}", d.id))
                .tooltip(tooltip::text(i18n::text("devices-last-seen")))
                .ml_auto()
                .flex_none()
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(last_seen(d.last_seen_at, |at| clock.relative(at))),
        )
        .children(card_menu(live, devices, Some(d.id.as_str()), cx))
        .into_any_element()
}

/// A card's 「…」 (gasho-web's `CardMenu`): none where there is nothing to do to it. `card` is a device's id, or none
/// for the Gasho server's.
pub(in crate::ui) fn card_menu(
    live: &Live,
    devices: &Devices,
    card: Option<&str>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let running = devices.updating_all();
    if devices.alone.get() || card_items(live, card, running).is_empty() {
        return None;
    }
    let key = card.unwrap_or("hub").to_owned();
    let triggers = devices.triggers.clone();
    let stop = format!("menu-{key}");
    let card = card.map(str::to_owned);
    let opens = key.clone();
    let button = focusable(
        icon_button(
            SharedString::from(format!("card-menu-{key}")),
            icon("ellipsis", 16., MUTED_FG()).into_any_element(),
            true,
        )
        .debug_selector({
            let key = key.clone();
            move || format!("devices-card-menu-{key}")
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_card_menu(
                Menu::DeviceCard {
                    card: card.clone(),
                    running,
                },
                &opens,
                cx,
            )
        })),
        &devices.stops.get(stop, cx),
    );
    Some(
        div()
            .flex_none()
            .child(button)
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    triggers.borrow_mut().insert(key.clone(), *bounds);
                }
            })
            .into_any_element(),
    )
}

/// An item of a card's 「…」: its words, what it does (none while it cannot be done), and whether it is in red.
pub(in crate::ui) struct CardItem {
    pub(in crate::ui) label: String,
    pub(in crate::ui) action: Option<MenuAction>,
    pub(in crate::ui) danger: bool,
}

/// What a card's 「…」 offers (gasho-web's `hubItems` and a working server's and a device's items): an update and the
/// version it came from, which cannot be asked while 「すべて更新」 runs, then renaming and revoking a device.
pub(in crate::ui) fn card_items(live: &Live, card: Option<&str>, running: bool) -> Vec<CardItem> {
    let connected = matches!(live.link, Link::Online);
    let latest = live.machines.latest.as_ref();
    let update = |machine: Option<&str>, name: &str, to: Option<String>, previous: Option<&str>| {
        let target = |version: &str, back: bool| UpdateTarget {
            machine: machine.map(str::to_owned),
            name: name.to_owned(),
            version: version.to_owned(),
            back,
        };
        let back = previous.filter(|v| Some(*v) != to.as_deref());
        let one = to.as_deref().map(|v| CardItem {
            label: i18n::text_with("devices-menu-update", [("version", v.into())]),
            action: (!running).then(|| MenuAction::DeviceUpdate(target(v, false))),
            danger: false,
        });
        let back = back.map(|v| CardItem {
            label: i18n::text_with("devices-menu-revert", [("version", v.into())]),
            action: (!running).then(|| MenuAction::DeviceUpdate(target(v, true))),
            danger: false,
        });
        one.into_iter().chain(back).collect::<Vec<_>>()
    };
    // The version it came from, while it can be updated and is not under way (a trial is over once it is kept).
    fn previous(u: Option<&gasho_gpui::state::UpdateInfo>) -> Option<&str> {
        u.filter(|u| u.can_update && u.progress.as_ref().is_none_or(|p| p.step == "trial"))
            .and_then(|u| u.previous.as_deref())
    }
    let Some(id) = card else {
        let server = live.machines.server.as_ref().filter(|_| connected);
        let to = bulk_update::hub_update_to(server, latest);
        return update(
            None,
            &i18n::text("common-gasho-server"),
            to,
            previous(server.and_then(|s| s.update.as_ref())),
        );
    };
    let device = [
        CardItem {
            label: i18n::text("common-rename").into(),
            action: Some(MenuAction::DeviceRename(id.to_owned())),
            danger: false,
        },
        CardItem {
            label: i18n::text("devices-unregister").into(),
            action: Some(MenuAction::DeviceRevoke(id.to_owned())),
            danger: true,
        },
    ];
    let updates = match live.machines.list.iter().find(|m| m.id == id) {
        Some(m) => update(
            Some(id),
            &m.name,
            bulk_update::daemon_update_to(m, latest),
            previous(m.update.as_ref().filter(|_| m.connected)),
        ),
        None => trial::senju_update_items(live, id, running),
    };
    updates.into_iter().chain(device).collect()
}

impl Root {
    /// Opens a card's 「…」 under it, its right edge at the button's (`align="end" sideOffset={4}`).
    pub(in crate::ui) fn open_card_menu(&mut self, menu: Menu, key: &str, cx: &mut Context<Self>) {
        let Some(bounds) = self.devices.read(cx).page.triggers.borrow().get(key).copied() else {
            return;
        };
        self.open_menu_anchored(
            menu,
            gpui::point(bounds.right(), bounds.bottom() + px(4.)),
            gpui::Anchor::TopRight,
            cx,
        );
    }

    /// The device of a card's 「…」: the one listed, else the working server or the Senju as one (gasho-web's
    /// `deviceOf`, and the Senjus' `{ id, kind: "senju", name }`).
    pub(in crate::ui) fn card_device(&self, id: &str, cx: &App) -> Option<DeviceInfo> {
        let listed = (self.devices.read(cx).page.rows.iter().flatten())
            .find(|d| d.id == id)
            .cloned();
        listed.or_else(|| {
            let Screen::Connected(live) = &self.screen else {
                return None;
            };
            let machine = (live.machines.list.iter())
                .find(|m| m.id == id)
                .map(|m| ("machine", &m.name));
            let senju = || {
                (live.machines.senju.iter().flatten())
                    .find(|s| s.id == id)
                    .map(|s| ("senju", &s.name))
            };
            let (kind, name) = machine.or_else(senju)?;
            Some(DeviceInfo {
                id: id.to_owned(),
                kind: kind.into(),
                name: name.clone(),
                created_at: 0.,
                last_seen_at: None,
                current: false,
            })
        })
    }

    /// Does what an item of a card's 「…」 does.
    pub(in crate::ui) fn run_card_action(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            MenuAction::DeviceUpdate(target) => {
                let ask = trial::update_ask(self, target);
                self.confirm_device_action(ask, window, cx)
            }
            MenuAction::DeviceRename(id) => {
                if let Some(device) = self.card_device(&id, cx) {
                    self.open_device_rename(&device, cx);
                }
            }
            MenuAction::DeviceRevoke(id) => {
                if let Some(device) = self.card_device(&id, cx) {
                    let beside = trial::registered_beside(self, &id, cx);
                    self.open_device_revoke(&device, beside, cx);
                }
            }
            #[cfg(feature = "canary")]
            MenuAction::MachineEdit(id) => self.edit_machine(&id, cx),
            _ => {}
        }
    }
}

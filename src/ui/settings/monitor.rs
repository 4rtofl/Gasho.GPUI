// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › モニタ (the trial feature monitor, 4rtofl/Gasho.Epic#2234, Gasho Canary's alone): how much of the processor, the
//! memory, the GPUs, the disks and the network of a working server is in use, and how that went over the last five
//! minutes. gasho-daemon reads it only while a screen watches it: gasho-hub is told which one is watched, and that none
//! is as soon as this is not shown. gasho-daemon itself is told the same where the app is connected to it, with no
//! gasho-hub between ([`gasho_gpui::direct`]).
//!
//! A value comes every two seconds. What shows it is a view of its own, which a value is told to and [`Root`] is not: the
//! dialog of the settings leaves it its place ([`MonitorView::place`]), and [`Shell`] draws it there, over the dialog
//! ([`layer`]), as it would be drawn with the settings where it was in them.
//!
//! [`Shell`]: super::super::parts::Shell

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::direct::is_direct;
use gasho_gpui::i18n;
use gasho_gpui::state::{HubToClient, MachineInfo};
use gasho_gpui::trial::monitor::{
    GpuUnreadable, History, MonitorDisk, MonitorGpu, MonitorSample, Piece, Series, Watch, amount, bytes_of,
    disk_amount, gpu_name, percent, whole,
};
use gasho_gpui::usage::memory_tone;
use gpui::{
    AnyElement, AnyView, App, Bounds, Context, Div, Empty, Entity, FontWeight, PathBuilder, Pixels, Render, Rgba,
    SharedString, StyleRefinement, Task, WeakEntity, Window, canvas, deferred, div, fill, point, prelude::*, px, size,
};

use super::super::footer::{memory_bar, meter, tone_text};
use super::super::parts::{Spot, drawn_at};
use super::super::scrollbar::ScrollbarsExt;
use super::super::select::{OnPick, SelectOption, select};
use super::super::stat_card::{CHART_BLUE, tile_surface};
use super::super::theme::{FOREGROUND, MUTED_FG, RADIUS_2XL, TwText, border, rgb};
use super::super::touch::ScrollsDown as _;
use super::super::{Link, Live, Root, Screen, trial};
use super::{Category, PRIORITY, Settings, card, notes};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// The field that picks the working server.
const MACHINE: &str = "monitor-machine";
/// The second line of a graph that has two: a color of the home screen's breakdown.
const SECOND: u32 = 0x199e70;
/// Where nothing came for so long, it says that the values stopped.
const QUIET: Duration = Duration::from_secs(10);
/// The tiles are in two columns where there is this much room for them.
const TWO_COLUMNS: f32 = 560.;
/// How high a graph is, and in one column.
const GRAPH: f32 = 56.;
const GRAPH_LOW: f32 = 40.;
const LINE: f32 = 1.5;

pub(in crate::ui) struct MonitorView {
    root: WeakEntity<Root>,
    /// Where the dialog of the settings has room for it.
    spot: Spot,
    /// The working server picked, or the one shown until one is.
    machine: Option<String>,
    /// What came of each, for as long as the app runs.
    histories: HashMap<String, History>,
    watch: Watch,
    coming: Coming,
    /// Whether the window is seen.
    seen: bool,
}

/// Whether the values of the working server watched come.
enum Coming {
    /// None came yet since it is watched.
    Awaited,
    Fresh {
        /// Waits for none to come for [`QUIET`].
        _quiet: Task<()>,
    },
    Stopped,
}

impl MonitorView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>) -> Self {
        Self {
            root,
            spot: Spot::default(),
            machine: None,
            histories: HashMap::new(),
            watch: Watch::default(),
            coming: Coming::Awaited,
            seen: true,
        }
    }

    /// Forgets all that came, and the working server picked: another registration has others.
    pub(super) fn reset(&mut self) {
        self.machine = None;
        self.histories.clear();
        self.watch.forget();
        self.coming = Coming::Awaited;
    }

    /// The place the dialog of the settings leaves it, in a row.
    pub(super) fn place(&self) -> AnyElement {
        div()
            .debug_selector(|| "settings-modal-page".into())
            .flex_1()
            .min_h_0()
            .flex()
            .child(self.spot.hold().size_full())
            .into_any_element()
    }

    /// One of `machines` is shown: until another is picked, the first that can be watched as it is opened.
    fn settle_on(&mut self, machines: &[MachineInfo]) {
        let there = |id: &String| machines.iter().any(|m| m.id == *id);
        if !self.machine.as_ref().is_some_and(there) {
            let first = (machines.iter())
                .find(|m| m.connected && m.can_monitor)
                .or_else(|| machines.first());
            self.machine = first.map(|m| m.id.clone());
        }
    }

    /// A value of `machine`, or that none comes any more.
    fn take(&mut self, machine: &str, sample: Option<&MonitorSample>, cx: &mut Context<Self>) {
        let watched = self.watch.watches(machine);
        if let Some(sample) = sample {
            (self.histories.entry(machine.to_owned()).or_default()).push(sample.clone());
        }
        if watched {
            self.coming = match sample {
                Some(_) => Coming::Fresh {
                    _quiet: cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(QUIET).await;
                        this.update(cx, |this, cx| {
                            this.coming = Coming::Stopped;
                            cx.notify();
                        })
                        .ok();
                    }),
                },
                None => Coming::Stopped,
            };
        }
    }

    /// What is said of `machine`, and whether its values are those of now. `direct`: it is gasho-daemon that the app is
    /// connected to, with no Gasho server to be updated.
    fn says(&self, in_front: bool, direct: bool, live: &Live, machine: &MachineInfo) -> (Cow<'static, str>, bool) {
        let old = self.histories.contains_key(&machine.id);
        let id = if !matches!(live.link, Link::Online) {
            "common-not-connected"
        } else if !machine.connected {
            if old {
                "usage-offline"
            } else {
                "common-working-server-offline"
            }
        } else if !machine.can_monitor {
            if direct {
                "settings-monitor-outdated-direct"
            } else {
                "settings-monitor-outdated"
            }
        } else if !in_front || !self.seen {
            "settings-monitor-behind"
        } else {
            match self.coming {
                Coming::Awaited => "common-loading",
                Coming::Fresh { .. } => return (i18n::text("settings-monitor-every"), true),
                Coming::Stopped => "settings-monitor-stopped",
            }
        };
        (i18n::text(id), false)
    }
}

impl Root {
    /// Whether 「モニタ」 is the category shown in the settings open.
    fn monitor_shown(&self, cx: &App) -> bool {
        self.settings_modal_open() && self.settings_page(cx).category() == Some(Category::Monitor)
    }

    /// Has gasho-hub know which working server is watched, where it was not told that yet: the one shown, while the
    /// window is seen, in front and connected. Run before each drawing, and as what is not drawn changes.
    pub(in crate::ui) fn sync_monitor(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let shown = self.monitor_shown(cx);
        let in_front = shown && self.window_active && matches!(live.link, Link::Online);
        self.monitor.update(cx, |view, cx| {
            let machines = &live.machines.list;
            if shown {
                view.settle_on(machines);
            }
            let can = |id: &String| machines.iter().any(|m| m.id == *id && m.can_monitor);
            let watched = view.machine.clone().filter(|id| in_front && view.seen && can(id));
            if (view.watch).tell(watched.as_deref(), |message| live.send(message).is_ok()) {
                view.coming = Coming::Awaited;
                cx.notify();
            }
        });
    }

    /// The connection was lost, or is another: gasho-hub takes nothing to be watched.
    pub(in crate::ui) fn monitor_connection(&mut self, cx: &mut Context<Self>) {
        self.monitor.update(cx, |view, _| {
            view.watch.forget();
            view.coming = Coming::Awaited;
        });
        self.sync_monitor(cx);
    }

    /// The window has come to be seen, or is no longer.
    pub(in crate::ui) fn monitor_seen(&mut self, seen: bool, cx: &mut Context<Self>) {
        self.monitor.update(cx, |view, _| view.seen = seen);
        self.sync_monitor(cx);
    }

    /// Takes a value come from gasho-hub: whether `message` is one. Only what shows it is drawn again.
    pub(in crate::ui) fn monitor_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        let HubToClient::MachineMonitor { machine, sample } = message else {
            return false;
        };
        let shown = self.monitor_shown(cx);
        self.monitor.update(cx, |view, cx| {
            view.take(machine, sample.as_deref(), cx);
            if shown {
                cx.notify();
            }
        });
        true
    }

    /// What it is drawn from in [`Root`] may have changed.
    pub(in crate::ui) fn monitor_changed(&self, cx: &mut Context<Self>) {
        if self.monitor_shown(cx) {
            App::notify(cx, self.monitor.entity_id());
        }
    }

    fn pick_monitored(&mut self, machine: String, cx: &mut Context<Self>) {
        self.monitor.update(cx, |view, cx| {
            view.machine = Some(machine);
            cx.notify();
        });
        self.sync_monitor(cx);
    }
}

/// What 「モニタ」 holds, over the dialog of the settings, which is deferred before it at the same priority; none while
/// it is not shown.
pub(in crate::ui) fn layer(root: &Root, cx: &App) -> Option<AnyElement> {
    root.monitor_shown(cx).then(|| {
        let (spot, view) = (root.monitor.read(cx).spot.clone(), root.monitor.clone());
        let drawn = drawn_at(move || {
            let place = spot.get()?;
            let view = AnyView::from(view).cached(StyleRefinement::default().size_full());
            Some((view.into_any_element(), place.bounds, place.mask))
        });
        deferred(drawn).with_priority(PRIORITY).into_any_element()
    })
}

impl Render for MonitorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        let view = &*self;
        self.root
            .update(cx, |root, cx| draw(root, view, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

fn draw(root: &Root, view: &MonitorView, cx: &Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let settings = root.settings_page(cx);
    let machines = &live.machines.list;
    let machine = view
        .machine
        .as_ref()
        .and_then(|id| machines.iter().find(|m| m.id == *id));
    let direct = (root.connection.connected()).is_some_and(|connected| is_direct(&connected.server));
    let (says, fresh) = match machine {
        Some(machine) => view.says(root.window_active, direct, live, machine),
        None => (i18n::text("home-machines-none"), false),
    };
    let room = view.spot.get().map_or(0., |place| f32::from(place.bounds.size.width));
    let two = room >= TWO_COLUMNS;
    let tiles = machine.and_then(|machine| {
        let history = view.histories.get(&machine.id)?;
        let tiles = tiles(history, if two { GRAPH } else { GRAPH_LOW });
        Some(
            div()
                .grid()
                .grid_cols(if two { 2 } else { 1 })
                .gap_3()
                .when(!fresh, |b| b.opacity(0.5))
                .children(tiles),
        )
    });
    let held = card(
        "monitor".into(),
        i18n::text("settings-monitor").into(),
        None,
        machine.map(|machine| {
            div()
                .w(px(220.))
                .child(machine_field(machines, machine, settings, cx))
                .into_any_element()
        }),
        notes([div()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(SharedString::from(says))]),
        tiles,
        settings,
        cx,
    );
    // As a page of the settings in the dialog is, which has no round corners where it fills the window.
    let (pad, radius) = if trial::settings_narrow(&root.sidebar) {
        (0., 0.)
    } else {
        (8., RADIUS_2XL)
    };
    div()
        .size_full()
        .flex()
        .text_color(FOREGROUND())
        .tw_text_sm()
        .child(
            div()
                .id("monitor-page")
                .flex_1()
                .min_w_0()
                .h_full()
                .scroll_down()
                .track_scroll(&settings.scroll)
                .child(div().w_full().max_w(px(768.)).mx_auto().px(px(pad)).child(held))
                .scrollbars()
                .handle(&settings.scroll)
                .inside_corners(0., radius, 1.),
        )
        .into_any_element()
}

/// The field that picks one of `machines`, with the name of `machine`, the one shown.
fn machine_field(
    machines: &[MachineInfo],
    machine: &MachineInfo,
    settings: &Settings,
    cx: &Context<Root>,
) -> AnyElement {
    let options = (machines.iter()).map(|m| SelectOption::new(m.name.clone())).collect();
    let selected = machines.iter().position(|m| m.id == machine.id);
    let ids: Vec<String> = machines.iter().map(|m| m.id.clone()).collect();
    let pick = cx.listener(move |root, &i: &usize, _, cx| {
        if let Some(id) = ids.get(i) {
            root.pick_monitored(id.clone(), cx);
        }
    });
    let pick: OnPick = Rc::new(move |i, window, cx| pick(&i, window, cx));
    select(MACHINE, settings.stops.get(MACHINE, cx), options, selected, Some(pick))
}

/// What came of a working server, a tile each: of what it never told there is none, but of its GPUs, which are said not
/// to be read.
fn tiles(history: &History, height: f32) -> Vec<Div> {
    let Some(latest) = history.latest() else {
        return Vec::new();
    };
    let mut tiles = Vec::new();
    let line = history.line(Series::Cpu);
    if latest.cpu.is_some() || !line.is_empty() {
        let note = latest.cpu.as_ref().map(|cpu| {
            let cores = (cpu.cores.as_ref().filter(|cores| !cores.is_empty()))
                .map(|cores| i18n::text_with("settings-monitor-cores", [("count", cores.len().into())]));
            let load = (cpu.load1).map(|load| {
                let load = i18n::decimal(&format!("{load:.2}"));
                i18n::text_with("settings-monitor-load", [("load", load.into())])
            });
            i18n::dotted(cores.into_iter().chain(load))
        });
        let note = note.filter(|says| !says.is_empty());
        let used = latest.cpu.as_ref().map(|cpu| whole(cpu.usage));
        tiles.push(
            tile("cpu", "CPU", used)
                .children(note.map(|says| note_line("cpu", says)))
                .child(percents("cpu", line, used, height)),
        );
    }
    let line = history.line(Series::Memory);
    if latest.memory.is_some() || !line.is_empty() {
        let memory = latest.memory.as_ref();
        let used = memory.map(|memory| percent(memory.used, memory.total));
        tiles.push(
            tile("memory", i18n::text("home-memory"), used)
                .children(memory.map(|memory| note_line("memory", bytes_of(memory.used, memory.total))))
                .child(percents("memory", line, used, height)),
        );
    }
    match latest.gpus.as_deref() {
        None => tiles.push(tile("gpu", "GPU", None).child(why("gpu", "settings-monitor-gpus-unreadable"))),
        Some([]) => tiles.push(tile("gpu", "GPU", None).child(why("gpu", "settings-monitor-no-gpu"))),
        Some(gpus) => tiles.extend(gpus.iter().enumerate().map(|(i, gpu)| {
            let line = history.line(Series::Gpu(&gpu.id));
            gpu_tile(&format!("gpu-{i}"), gpu, line, height)
        })),
    }
    let io = [history.line(Series::Read), history.line(Series::Written)];
    if latest.disks.is_some() || latest.disk_io.is_some() || io.iter().any(|line| !line.is_empty()) {
        let now = (latest.disk_io.as_ref()).map(|io| [io.read_bytes_per_sec, io.write_bytes_per_sec]);
        let disks = latest.disks.iter().flatten().enumerate();
        tiles.push(speeds(
            "disk",
            "settings-monitor-disk",
            ["settings-monitor-read", "settings-monitor-written"],
            disks.map(|(i, disk)| disk_row(i, disk)).collect(),
            now,
            io,
            height,
        ));
    }
    let net = [history.line(Series::Received), history.line(Series::Sent)];
    if latest.net.is_some() || net.iter().any(|line| !line.is_empty()) {
        let now = (latest.net.as_ref()).map(|net| [net.rx_bytes_per_sec, net.tx_bytes_per_sec]);
        tiles.push(speeds(
            "network",
            "settings-monitor-network",
            ["settings-monitor-received", "settings-monitor-sent"],
            Vec::new(),
            now,
            net,
            height,
        ));
    }
    tiles
}

/// A tile: its title, cut short where there is no room for it, and how much is in use now at its right.
fn tile(key: &str, title: impl Into<SharedString>, used: Option<u32>) -> Div {
    let value = used.map(|used| div().text_color(tone_text(memory_tone(used))).child(format!("{used}%")));
    titled(key, title.into(), value)
}

/// A tile with `value` at the right of its title.
fn titled(key: &str, title: SharedString, value: Option<Div>) -> Div {
    let (frame, title_key, value_key) = (
        format!("monitor-{key}"),
        format!("monitor-{key}-title"),
        format!("monitor-{key}-value"),
    );
    tile_surface().debug_selector(move || frame).p_4().gap(px(6.)).child(
        div()
            .flex()
            .items_baseline()
            .justify_between()
            .gap_3()
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(FOREGROUND())
            .child(
                div()
                    .debug_selector(move || title_key)
                    .min_w_0()
                    .truncate()
                    .child(title),
            )
            .children(value.map(|value| value.debug_selector(move || value_key).flex_none().tabular_nums())),
    )
}

fn note_line(key: &str, says: String) -> Div {
    let key = format!("monitor-{key}-note");
    div()
        .debug_selector(move || key)
        .truncate()
        .tabular_nums()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(says)
}

/// Why there is nothing to show: the text `id`.
fn why(key: &str, id: &str) -> Div {
    let key = format!("monitor-{key}-why");
    div()
        .debug_selector(move || key)
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(SharedString::from(i18n::text(id)))
}

/// A GPU: how much of it and of its memory is in use, and its clock, or why that cannot be read.
fn gpu_tile(key: &str, gpu: &MonitorGpu, line: Vec<Piece>, height: f32) -> Div {
    let memory = (gpu.memory_used.zip(gpu.memory_total)).map(|(used, total)| bytes_of(used, total));
    let clock = gpu.clock_mhz.map(|now| {
        let mhz = |clock: f64| i18n::grouped(clock.round().max(0.) as u64);
        match gpu.clock_max_mhz {
            Some(most) => format!("{} / {} MHz", mhz(now), mhz(most)),
            None => format!("{} MHz", mhz(now)),
        }
    });
    let facts: Vec<String> = memory.into_iter().chain(clock).collect();
    let used = gpu.usage.map(whole);
    let unreadable = gpu.unreadable.filter(|_| used.is_none()).map(|reason| match reason {
        GpuUnreadable::Driver => "settings-monitor-gpu-driver",
        GpuUnreadable::Permission => "settings-monitor-gpu-permission",
        GpuUnreadable::Unsupported => "settings-monitor-gpu-unsupported",
    });
    tile(key, gpu_name(gpu), used)
        .when(!facts.is_empty(), |b| b.child(note_line(key, i18n::dotted(facts))))
        .children(unreadable.map(|id| why(key, id)))
        .when(unreadable.is_none(), |b| b.child(percents(key, line, used, height)))
}

/// A file system: where it is, how much of it is in use, and that as a bar.
fn disk_row(i: usize, disk: &MonitorDisk) -> Div {
    let used = percent(disk.used, disk.total);
    div()
        .debug_selector(move || format!("monitor-disk-{i}"))
        .flex()
        .flex_col()
        .gap_1()
        .pb_1()
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap_3()
                .tw_text_xs()
                .child(div().min_w_0().truncate().child(disk.mount.clone()))
                .child(
                    div()
                        .flex_none()
                        .tabular_nums()
                        .text_color(MUTED_FG())
                        .child(disk_amount(disk)),
                ),
        )
        .child(meter(used, memory_bar(memory_tone(used))))
}

/// A tile of two speeds: what is `over` them, what they are `now`, the texts `says` each, and their lines, as high as the
/// highest of both, which is at the right of its title.
fn speeds(
    key: &str,
    title: &str,
    says: [&str; 2],
    over: Vec<Div>,
    now: Option<[f64; 2]>,
    lines: [Vec<Piece>; 2],
    height: f32,
) -> Div {
    let speed = |bytes: f64| i18n::text_with("settings-monitor-speed", [("amount", amount(bytes).into())]);
    let colors = [rgb(CHART_BLUE), rgb(SECOND)];
    let highest = (lines.iter().flatten().flatten()).fold(0f64, |highest, (_, value)| highest.max(*value));
    let speeds_key = format!("monitor-{key}-speeds");
    let now = now.map(|now| {
        div()
            .debug_selector(move || speeds_key)
            .flex()
            .flex_wrap()
            .gap_x_3()
            .tabular_nums()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .children(says.into_iter().zip(now).zip(colors).map(|((says, now), color)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().flex_none().size(px(8.)).rounded_full().bg(color))
                    .child(i18n::text_with(says, [("speed", speed(now).into())]))
            }))
    });
    let scale = (highest > 0.).then(|| {
        div()
            .tw_text_xs()
            .font_weight(FontWeight::NORMAL)
            .text_color(MUTED_FG())
            .child(i18n::text_with(
                "settings-monitor-highest",
                [("speed", speed(highest).into())],
            ))
    });
    let lines = lines.into_iter().zip(colors).collect();
    titled(key, i18n::text(title).into(), scale)
        .children(over)
        .children(now)
        .child(graph(key, lines, highest, height))
}

/// The line of a share, whole at its top, in the color of how much is `used` now.
fn percents(key: &str, line: Vec<Piece>, used: Option<u32>, height: f32) -> Div {
    let color = memory_bar(memory_tone(used.unwrap_or(0)));
    graph(key, vec![(line, color)], 100., height)
}

/// Lines from 0 at the bottom to `top`, each in its color, over the last five minutes. Drawn as a value comes, and not on
/// each frame.
fn graph(key: &str, lines: Vec<(Vec<Piece>, Rgba)>, top: f64, height: f32) -> Div {
    let key = format!("monitor-{key}-graph");
    div()
        .debug_selector(move || key)
        .flex_none()
        .mt_auto()
        .w_full()
        .h(px(height))
        .border_b_1()
        .border_color(border())
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    for (line, color) in &lines {
                        paint(line, *color, top, bounds, window);
                    }
                },
            )
            .size_full(),
        )
}

fn paint(line: &[Piece], color: Rgba, top: f64, bounds: Bounds<Pixels>, window: &mut Window) {
    let at = |&(along, value): &(f32, f64)| {
        let share = if top > 0. {
            (value / top).clamp(0., 1.) as f32
        } else {
            0.
        };
        // As wide as the line is, it stays inside.
        let rises = (bounds.size.height - px(LINE)) * share;
        point(
            bounds.left() + bounds.size.width * along,
            bounds.bottom() - px(LINE / 2.) - rises,
        )
    };
    for piece in line {
        let [first, rest @ ..] = piece.as_slice() else {
            continue;
        };
        // One value alone is a dot.
        if rest.is_empty() {
            let dot = Bounds::centered_at(at(first), size(px(LINE), px(LINE)));
            window.paint_quad(fill(dot, color));
            continue;
        }
        let mut path = PathBuilder::stroke(px(LINE));
        path.move_to(at(first));
        for value in rest {
            path.line_to(at(value));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

/// Of [`Root`], as it is made.
pub(in crate::ui) fn view(cx: &mut Context<Root>) -> Entity<MonitorView> {
    let root = cx.weak_entity();
    cx.new(|_| MonitorView::new(root))
}

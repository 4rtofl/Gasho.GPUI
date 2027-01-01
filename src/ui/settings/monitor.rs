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
    disk_amount, ends, gpu_name, percent, whole,
};
use gasho_gpui::usage::memory_tone;
use gpui::{
    AnyElement, AnyView, App, Bounds, Context, Div, Empty, Entity, FontWeight, PathBuilder, Pixels, Render, Rgba, Role,
    SharedString, Stateful, StyleRefinement, Task, WeakEntity, Window, canvas, deferred, div, fill, point, prelude::*,
    px, size,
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
/// What could not be sent to gasho-hub, as where too much waits to be, is tried again after so long.
const RETRY: Duration = Duration::from_secs(1);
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
    /// Has gasho-hub told again what could not be: the one time there is to, whatever changes until then.
    retry: Option<Task<()>>,
    coming: Coming,
    /// Waits for none to come for [`QUIET`], while the one shown is watched or is to be.
    quiet: Option<Task<()>>,
    /// Whether the window is seen.
    seen: bool,
}

/// Whether the values of the working server shown come.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Coming {
    /// None came yet since it is watched.
    Awaited,
    Fresh,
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
            retry: None,
            coming: Coming::Awaited,
            quiet: None,
            seen: true,
        }
    }

    /// Forgets all that came, and the working server picked: another registration has others.
    pub(super) fn reset(&mut self) {
        self.show(None);
        self.histories.clear();
        self.disconnected();
    }

    /// gasho-hub takes nothing to be watched, and there is nothing left to tell it.
    fn disconnected(&mut self) {
        self.watch.forget();
        self.retry = None;
        self.start_over();
    }

    /// No value has come yet of the working server shown, and none is waited for.
    fn start_over(&mut self) {
        self.coming = Coming::Awaited;
        self.quiet = None;
    }

    fn show(&mut self, machine: Option<String>) {
        if self.machine != machine {
            self.machine = machine;
            self.start_over();
        }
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
            self.show(first.map(|m| m.id.clone()));
        }
    }

    /// A value of `machine`, or that none comes any more: whether that is the one shown.
    fn take(&mut self, machine: &str, sample: Option<&MonitorSample>, cx: &mut Context<Self>) -> bool {
        if let Some(sample) = sample {
            (self.histories.entry(machine.to_owned()).or_default()).push(sample.clone());
        }
        let shown = self.machine.as_deref() == Some(machine);
        if shown && self.watch.watches(machine) {
            if sample.is_some() {
                self.coming = Coming::Fresh;
                self.wait(cx);
            } else {
                self.coming = Coming::Stopped;
                self.quiet = None;
            }
        }
        shown
    }

    /// Has it say that the values stopped where none comes from now on.
    fn wait(&mut self, cx: &mut Context<Self>) {
        self.quiet = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(QUIET).await;
            this.update(cx, |this, cx| {
                this.coming = Coming::Stopped;
                cx.notify();
            })
            .ok();
        }));
    }

    /// Has gasho-hub told after [`RETRY`] what is to be watched by then, which [`Root::sync_monitor`] says.
    fn tell_later(&mut self, cx: &mut Context<Self>) {
        self.retry = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RETRY).await;
            let root = this.update(cx, |this, _| {
                this.retry = None;
                this.root.clone()
            });
            if let Ok(root) = root {
                root.update(cx, |root, cx| root.sync_monitor(cx)).ok();
            }
        }));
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
                Coming::Fresh => return (i18n::text("settings-monitor-every"), true),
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
    /// window is seen, in front and connected. Run before each drawing, as what is not drawn changes, and again where
    /// that could not be sent.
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
                view.start_over();
                cx.notify();
            }
            if view.watch.knows(watched.as_deref()) {
                view.retry = None;
            } else if view.retry.is_none() {
                view.tell_later(cx);
            }
            if watched.is_some() && view.coming == Coming::Awaited && view.quiet.is_none() {
                view.wait(cx);
            }
        });
    }

    /// The connection was lost, or is another: gasho-hub takes nothing to be watched.
    pub(in crate::ui) fn monitor_connection(&mut self, cx: &mut Context<Self>) {
        self.monitor.update(cx, |view, _| view.disconnected());
        self.sync_monitor(cx);
    }

    /// The window has come to be seen, or is no longer.
    pub(in crate::ui) fn monitor_seen(&mut self, seen: bool, cx: &mut Context<Self>) {
        self.monitor.update(cx, |view, _| view.seen = seen);
        self.sync_monitor(cx);
    }

    /// Takes a value come from gasho-hub: whether `message` is one. Only what shows it is drawn again, and that only
    /// where it is of the working server shown.
    pub(in crate::ui) fn monitor_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        let HubToClient::MachineMonitor { machine, sample } = message else {
            return false;
        };
        let shown = self.monitor_shown(cx);
        self.monitor.update(cx, |view, cx| {
            if view.take(machine, sample.as_deref(), cx) && shown {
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
            view.show(Some(machine));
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
        machine.map(|machine| machine_field(machines, machine, settings, cx)),
        notes([state(says.into())]),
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

/// Whether the values come, and why they do not.
fn state(says: SharedString) -> Div {
    div().tw_text_xs().text_color(MUTED_FG()).child(
        div()
            .id("monitor-state")
            .role(Role::Status)
            .aria_label(says.clone())
            .child(says),
    )
}

/// The field that picks one of `machines`, with the name of `machine`, the one shown. Tab brings it into view.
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
    let stop = settings.stops.stop_in(MACHINE, &settings.scroll, cx);
    stop.drawn(div().id("monitor-machine-place"))
        .w(px(220.))
        .child(select(MACHINE, stop.focus.clone(), options, selected, Some(pick)))
        .into_any_element()
}

/// What came of a working server, a tile each: what gasho-daemon could not read of it is said to be so, over the line of
/// what it read before.
fn tiles(history: &History, height: f32) -> Vec<Stateful<Div>> {
    let Some(latest) = history.latest() else {
        return Vec::new();
    };
    let cpu = latest.cpu.as_ref().map(|cpu| {
        let cores = (cpu.cores.as_ref().filter(|cores| !cores.is_empty()))
            .map(|cores| i18n::text_with("settings-monitor-cores", [("count", cores.len().into())]));
        let load = (cpu.load1).map(|load| {
            let load = i18n::decimal(&format!("{load:.2}"));
            i18n::text_with("settings-monitor-load", [("load", load.into())])
        });
        (whole(cpu.usage), i18n::dotted(cores.into_iter().chain(load)))
    });
    let memory = (latest.memory.as_ref())
        .map(|memory| (percent(memory.used, memory.total), bytes_of(memory.used, memory.total)));
    let mut tiles = vec![
        share("cpu", "CPU".into(), cpu, history.line(Series::Cpu), height),
        share(
            "memory",
            i18n::text("home-memory").into(),
            memory,
            history.line(Series::Memory),
            height,
        ),
    ];
    match latest.gpus.as_deref() {
        None => tiles.push(no_gpu("settings-monitor-gpus-unreadable")),
        Some([]) => tiles.push(no_gpu("settings-monitor-no-gpu")),
        Some(gpus) => tiles.extend(gpus.iter().enumerate().map(|(i, gpu)| {
            let line = history.line(Series::Gpu(&gpu.id));
            gpu_tile(&format!("gpu-{i}"), gpu, line, height)
        })),
    }
    tiles.push(speeds(
        Speeds {
            key: "disk",
            title: "settings-monitor-disk",
            each: ["settings-monitor-read", "settings-monitor-written"],
            now: (latest.disk_io.as_ref()).map(|io| [io.read_bytes_per_sec, io.write_bytes_per_sec]),
            unreadable: ("disk-speed", "settings-monitor-disk-speed-unreadable"),
            lines: [history.line(Series::Read), history.line(Series::Written)],
        },
        latest
            .disks
            .iter()
            .flatten()
            .enumerate()
            .map(|(i, disk)| disk_row(i, disk))
            .collect(),
        (latest.disks.is_none()).then(|| i18n::text("settings-monitor-disk-space-unreadable").into_owned()),
        height,
    ));
    tiles.push(speeds(
        Speeds {
            key: "network",
            title: "settings-monitor-network",
            each: ["settings-monitor-received", "settings-monitor-sent"],
            now: (latest.net.as_ref()).map(|net| [net.rx_bytes_per_sec, net.tx_bytes_per_sec]),
            unreadable: ("network", "settings-monitor-unreadable"),
            lines: [history.line(Series::Received), history.line(Series::Sent)],
        },
        Vec::new(),
        None,
        height,
    ));
    tiles
}

/// `tile`, of which a screen reader is told `says`: of a text drawn it is told nothing. What is a part of its own in it
/// (a graph, a file system) says what it is itself.
fn aloud(key: &str, tile: Div, says: impl IntoIterator<Item = String>) -> Stateful<Div> {
    tile.id(SharedString::from(format!("monitor-{key}")))
        .role(Role::Group)
        .aria_label(i18n::listed(says.into_iter().filter(|part| !part.is_empty())))
}

/// A tile of a share: how much is in use `now`, with what is noted of it, or that it cannot be read, and its line.
fn share(key: &str, title: SharedString, now: Option<(u32, String)>, line: Vec<Piece>, height: f32) -> Stateful<Div> {
    let (used, note) = now.unzip();
    let why = used.is_none().then_some("settings-monitor-unreadable");
    share_or_why(key, title, used, note.unwrap_or_default(), why, line, height)
}

/// As [`share`], with the text `unreadable` where there is no share, over what is noted all the same.
fn share_or_why(
    key: &str,
    title: SharedString,
    used: Option<u32>,
    note: String,
    unreadable: Option<&str>,
    line: Vec<Piece>,
    height: f32,
) -> Stateful<Div> {
    let value = used.map(|used| format!("{used}%"));
    let unreadable = unreadable.map(|id| i18n::text(id).into_owned());
    let says: Vec<String> = [
        Some(title.to_string()),
        value.clone(),
        Some(note.clone()),
        unreadable.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let value = (used.zip(value)).map(|(used, value)| div().text_color(tone_text(memory_tone(used))).child(value));
    let graph = ends(&line).map(|ends| {
        let range = range(ends, |share| format!("{}%", whole(share)));
        let color = memory_bar(memory_tone(used.unwrap_or(0)));
        graph(key, &title, range, vec![(line, color)], 100., height)
    });
    let tile = titled(key, title, value)
        .when(!note.is_empty(), |b| b.child(note_line(key, note)))
        .children(unreadable.map(|says| why(key, says)))
        .children(graph);
    aloud(key, tile, says)
}

/// The tile in the place of the GPUs, which says the text `id`.
fn no_gpu(id: &str) -> Stateful<Div> {
    share_or_why("gpu", "GPU".into(), None, String::new(), Some(id), Vec::new(), 0.)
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

/// Why there is nothing to show.
fn why(key: &str, says: String) -> Div {
    let key = format!("monitor-{key}-why");
    div()
        .debug_selector(move || key)
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(says)
}

/// A GPU: how much of it and of its memory is in use, and its clock, or why that cannot be read.
fn gpu_tile(key: &str, gpu: &MonitorGpu, line: Vec<Piece>, height: f32) -> Stateful<Div> {
    let memory = (gpu.memory_used.zip(gpu.memory_total)).map(|(used, total)| bytes_of(used, total));
    let clock = gpu.clock_mhz.map(|now| {
        let mhz = |clock: f64| i18n::grouped(clock.round().max(0.) as u64);
        match gpu.clock_max_mhz {
            Some(most) => format!("{} / {} MHz", mhz(now), mhz(most)),
            None => format!("{} MHz", mhz(now)),
        }
    });
    let used = gpu.usage.map(whole);
    let unreadable = used.is_none().then_some(match gpu.unreadable {
        Some(GpuUnreadable::Driver) => "settings-monitor-gpu-driver",
        Some(GpuUnreadable::Permission) => "settings-monitor-gpu-permission",
        Some(GpuUnreadable::Unsupported) => "settings-monitor-gpu-unsupported",
        // Not told why, as where nvidia-smi was only too late for this value.
        None => "settings-monitor-unreadable",
    });
    let note = i18n::dotted(memory.into_iter().chain(clock));
    share_or_why(key, gpu_name(gpu).into(), used, note, unreadable, line, height)
}

/// A file system: where it is, how much of it is in use, and that as a bar.
fn disk_row(i: usize, disk: &MonitorDisk) -> Stateful<Div> {
    let (used, amount) = (percent(disk.used, disk.total), disk_amount(disk));
    div()
        .id(("monitor-disk", i))
        .debug_selector(move || format!("monitor-disk-{i}"))
        .role(Role::Meter)
        .aria_label(i18n::listed([&disk.mount, &amount]))
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(100.)
        .aria_numeric_value(used.into())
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
                .child(div().flex_none().tabular_nums().text_color(MUTED_FG()).child(amount)),
        )
        .child(meter(used, memory_bar(memory_tone(used))))
}

/// Two speeds, for a tile of them.
struct Speeds {
    key: &'static str,
    /// The texts of their title and of each.
    title: &'static str,
    each: [&'static str; 2],
    now: Option<[f64; 2]>,
    /// What says that they cannot be read: what it is found by, and its text.
    unreadable: (&'static str, &'static str),
    lines: [Vec<Piece>; 2],
}

/// A tile of two speeds: the file systems over them in that of the disks, or that they cannot be read (`no_disks`), what
/// they are now, and their lines, as high as the highest of both, which is at the right of its title.
fn speeds(speeds: Speeds, disks: Vec<Stateful<Div>>, no_disks: Option<String>, height: f32) -> Stateful<Div> {
    let Speeds {
        key,
        title,
        each,
        now,
        unreadable,
        lines,
    } = speeds;
    let title: SharedString = i18n::text(title).into();
    let speed = |bytes: f64| i18n::text_with("settings-monitor-speed", [("amount", amount(bytes).into())]);
    let says = |i: usize, speed: String| i18n::text_with(each[i], [("speed", speed.into())]);
    let colors = [rgb(CHART_BLUE), rgb(SECOND)];
    let now = now.map(|now| [says(0, speed(now[0])), says(1, speed(now[1]))]);
    let no_speeds = now.is_none().then(|| i18n::text(unreadable.1).into_owned());
    let told: Vec<String> = [title.to_string()]
        .into_iter()
        .chain(no_disks.clone())
        .chain(now.iter().flatten().cloned())
        .chain(no_speeds.clone())
        .collect();
    let now = now.map(|now| {
        div()
            .debug_selector(move || format!("monitor-{key}-speeds"))
            .flex()
            .flex_wrap()
            .gap_x_3()
            .tabular_nums()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .children(now.into_iter().zip(colors).map(|(says, color)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().flex_none().size(px(8.)).rounded_full().bg(color))
                    .child(says)
            }))
    });
    let ranges: Vec<String> = (lines.iter().enumerate())
        .filter_map(|(i, line)| Some(says(i, range(ends(line)?, speed))))
        .collect();
    let highest = (lines.iter().filter_map(|line| ends(line))).fold(0f64, |highest, (_, high)| highest.max(high));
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
    let graph = (!ranges.is_empty()).then(|| {
        let lines = lines.into_iter().zip(colors).collect();
        graph(key, &title, i18n::listed(ranges), lines, highest, height)
    });
    let tile = titled(key, title, scale)
        .children(no_disks.map(|says| why("disk-space", says)))
        .children(disks)
        .children(now)
        .children(no_speeds.map(|says| why(unreadable.0, says)))
        .children(graph);
    aloud(key, tile, told)
}

/// "3% から 45%", each written by `amount`, or the one amount where both are the same.
fn range((low, high): (f64, f64), amount: impl Fn(f64) -> String) -> String {
    let (low, high) = (amount(low), amount(high));
    if low == high {
        return high;
    }
    i18n::text_with("settings-monitor-range", [("low", low.into()), ("high", high.into())])
}

/// Lines from 0 at the bottom to `top`, each in its color, over the last five minutes: of `title`, and from what to what
/// they go (`ranges`), which a screen reader is told. Drawn as a value comes, and not on each frame.
fn graph(
    key: &str,
    title: &str,
    ranges: String,
    lines: Vec<(Vec<Piece>, Rgba)>,
    top: f64,
    height: f32,
) -> Stateful<Div> {
    let key = SharedString::from(format!("monitor-{key}-graph"));
    let over = i18n::text_with("settings-monitor-graph", [("values", ranges.into())]);
    div()
        .id(key.clone())
        .debug_selector(move || key.to_string())
        .role(Role::Image)
        .aria_label(i18n::listed([title, &over]))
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

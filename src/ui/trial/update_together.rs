// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「すべて更新」 of the 端末 screen in Gasho Canary (update-together, 4rtofl/Gasho.Epic#1979): the Gasho server, the
//! working servers, the Senjus and this app are updated at once ([`gasho_gpui::trial::update_together`]), and until
//! they are done a panel over the whole window tells how far each is and takes every click and key. A card's own
//! update goes the same way, with one line in the panel. Gasho's 端末 screen asks the functions here where it would
//! update one after another.

use std::collections::HashMap;
use std::time::Duration;

use gasho_gpui::bulk_update::{self, UpdateTarget};
use gasho_gpui::devices_cards::{CardNote, Mark, Summary, Tone};
use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult, SenjuInfo, not_connected};
use gasho_gpui::trial::update_together::{self as together, AppStand, End, Kind, Run, Stand, Target};
use gpui::{
    AnyElement, Context, Div, Entity, FocusHandle, FontWeight, Hsla, InteractiveElement, KeyDownEvent, MouseButton,
    SharedString, Task, Window, deferred, div, prelude::*, px, relative, rgba,
};
use web_time::Instant;

use super::super::anim::HoverColorsExt;
use super::super::devices::cards::CardItem;
use super::super::devices::{UpdateAsk, listed, note, row};
use super::super::dialogs::{Dialog, MenuAction, pressable_button, primary, secondary};
use super::super::icons::icon;
use super::super::parts::UPDATE_LOCK_PRIORITY;
use super::super::screens;
use super::super::theme::{
    AMBER_400, BACKGROUND, EMERALD_400, FOREGROUND, MONO, MUTED_FG, RADIUS_2XL, RADIUS_XL, RED_400, SURFACE, TwText,
    border, rgb, spinning,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Link, Live, Root, Screen, ScrollFocus, tooltip};

/// How often a run is looked at while no message of the Gasho server comes.
const TICK: Duration = Duration::from_millis(250);
/// How long the panel says that all were updated before it closes by itself.
const DONE_SHOWN: Duration = Duration::from_millis(1400);
/// The panel's width at most.
const PANEL_WIDTH: f32 = 480.;
/// What the panel lays over the window.
const VEIL: u32 = 0x000000b8;

/// What the dialog asks before several are updated at once, or a Senju alone.
pub struct TogetherAsk {
    pub targets: Vec<Target>,
}

/// What the 端末 screen keeps of updating at once.
#[derive(Default)]
pub(in crate::ui) struct Together {
    /// The run under way, or ended and not closed yet: the panel is over the window while there is one.
    active: Option<Active>,
    /// What the last run itself gave up on, each with why: their cards say it until the next run.
    failures: HashMap<Kind, String>,
    /// The version of this app that can be put in now, as last drawn.
    app: Option<String>,
    /// This app's download was started by a run: checked, it waits for the run rather than opening again by itself.
    hold_app: bool,
    /// The panel closed: the keys go back to the window.
    refocus: bool,
}

struct Active {
    run: Run,
    phase: Phase,
    /// Has the keys while no button of the panel has them.
    focus: FocusHandle,
    /// 「あとで」 or 「閉じる」.
    dismiss: ScrollFocus,
    /// 「開き直す」.
    reopen: ScrollFocus,
    app_started: bool,
    /// Whether it was looked at, once, if something written keeps this app from opening again by itself.
    decided: bool,
    done_at: Option<Instant>,
    _ticker: Task<()>,
}

/// What the panel says of the run as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Running,
    /// All were updated, and this app was none of them: the panel closes by itself.
    Done,
    /// This app is ready, and something written would be lost: the person says whether to open it again.
    Ready,
    Failed {
        count: usize,
        app_ready: bool,
    },
    /// This app is opening again.
    Leaving,
}

/// A button of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    Dismiss,
    Reopen,
}

impl Active {
    /// The buttons the panel shows now, in their order, each with its focus.
    fn buttons(&self) -> Vec<(Press, &ScrollFocus)> {
        match self.phase {
            Phase::Ready => vec![(Press::Dismiss, &self.dismiss), (Press::Reopen, &self.reopen)],
            Phase::Failed { app_ready: true, .. } => {
                vec![(Press::Dismiss, &self.dismiss), (Press::Reopen, &self.reopen)]
            }
            Phase::Failed { app_ready: false, .. } => vec![(Press::Dismiss, &self.dismiss)],
            Phase::Running | Phase::Done | Phase::Leaving => vec![],
        }
    }

    fn has_keys(&self, window: &Window) -> bool {
        self.focus.is_focused(window) || (self.buttons().iter()).any(|(_, focus)| focus.handle.is_focused(window))
    }
}

impl Together {
    /// The connection was lost: the run goes on, and follows the rest once this app is connected again.
    pub(in crate::ui) fn connection_lost(&mut self) {
        if let Some(active) = &mut self.active {
            active.run.connection_lost();
        }
    }
}

/// All that can be updated now.
fn all_targets(live: &Live, together: &Together) -> Vec<Target> {
    let this = env!("CARGO_PKG_VERSION");
    let mut targets = together::targets(&live.machines, together.app.as_deref().map(|to| (this, to)));
    // The Senjus are told of only while the trial feature senju is enabled.
    if screens::shown_senju(live).is_none() || !matches!(live.link, Link::Online) {
        targets.retain(|target| !matches!(target.kind, Kind::Senju(_)));
    }
    targets
}

/// What the dialog asks of `target` alone: a Senju's update is asked here; the others' as before.
fn single_ask(target: Target) -> UpdateAsk {
    let one = |machine: Option<String>, target: Target| {
        UpdateAsk::One(UpdateTarget {
            machine,
            name: target.name,
            version: target.to,
            back: false,
        })
    };
    match target.kind.clone() {
        Kind::Hub => one(None, target),
        Kind::Daemon(id) => one(Some(id), target),
        #[cfg(not(any(target_family = "wasm", target_os = "android")))]
        Kind::App => UpdateAsk::App(target.to),
        // In a page and on Android, this app is not updated by itself, and so is not among them.
        #[cfg(any(target_family = "wasm", target_os = "android"))]
        Kind::App => UpdateAsk::Together(TogetherAsk { targets: vec![target] }),
        Kind::Senju(_) => UpdateAsk::Together(TogetherAsk { targets: vec![target] }),
    }
}

/// 「すべて更新」 asks of all that can be updated at once. Whether it was asked here.
pub(in crate::ui) fn ask_update_together(root: &mut Root, window: &Window, cx: &mut Context<Root>) -> bool {
    let Screen::Connected(live) = &root.screen else {
        return true;
    };
    if root.together.active.is_some() {
        return true;
    }
    let mut targets = all_targets(live, &root.together);
    let ask = match targets.len() {
        0 => return true,
        1 => single_ask(targets.remove(0)),
        _ => UpdateAsk::Together(TogetherAsk { targets }),
    };
    root.confirm_device_action(ask, window, cx);
    true
}

/// What the dialog asks as an item of a card's 「…」 is picked: a Senju's update is asked here.
pub(in crate::ui) fn update_ask(root: &Root, target: UpdateTarget) -> UpdateAsk {
    // As the cards tell them apart (`card_items`): a working server by its id, else a Senju. Not by the list of
    // those 「すべて更新」 updates, which leaves out a Senju that went back from that version: its card offers the
    // update again, and that is a `senju.update` too.
    let senju = match (&root.screen, &target.machine) {
        (Screen::Connected(live), Some(id)) if !target.back && !live.machines.list.iter().any(|m| m.id == *id) => {
            (screens::shown_senju(live)
                .into_iter()
                .flatten()
                .find(|senju| senju.id == *id))
            .map(|senju| Target {
                kind: Kind::Senju(id.clone()),
                name: senju.name.clone(),
                from: senju.version.clone(),
                to: target.version.clone(),
            })
        }
        _ => None,
    };
    match senju {
        Some(senju) => single_ask(senju),
        None => UpdateAsk::One(target),
    }
}

/// 「更新する」 of the dialog: all it asked of start at once, under the panel. Whether they were started here; going
/// back to a version, and an update asked while this app is not connected, go as before.
pub(in crate::ui) fn run_update_together(root: &mut Root, cx: &mut Context<Root>) -> bool {
    let Screen::Connected(live) = &root.screen else {
        return false;
    };
    let Some(Dialog::DeviceUpdate(d)) = live.dialog(cx) else {
        return false;
    };
    if d.busy.is_some() {
        return false;
    }
    let targets = match &d.ask {
        UpdateAsk::One(target) if !target.back => {
            let (kind, from) = match &target.machine {
                Some(id) => (
                    Kind::Daemon(id.clone()),
                    (live.machines.list.iter().find(|m| m.id == *id)).and_then(|m| m.daemon_version.clone()),
                ),
                None => (Kind::Hub, live.machines.server.as_ref().map(|s| s.version.clone())),
            };
            vec![Target {
                kind,
                name: target.name.clone(),
                from,
                to: target.version.clone(),
            }]
        }
        UpdateAsk::App(version) => vec![Target {
            kind: Kind::App,
            name: together::APP_NAME.into(),
            from: Some(env!("CARGO_PKG_VERSION").into()),
            to: version.clone(),
        }],
        UpdateAsk::Together(ask) => ask.targets.clone(),
        UpdateAsk::One(_) | UpdateAsk::All(_) => return false,
    };
    // A command cannot be sent now: said in the dialog, as before.
    let connected = matches!(live.link, Link::Online) && live.ws.is_some();
    if !connected && targets.iter().any(|target| target.kind != Kind::App) {
        return false;
    }
    if root.together.active.is_some() {
        return true;
    }
    start(root, targets, cx);
    true
}

/// Starts a run of `targets`: nothing else is open under the panel.
fn start(root: &mut Root, targets: Vec<Target>, cx: &mut Context<Root>) {
    let Screen::Connected(live) = &root.screen else {
        return;
    };
    live.drop_dialog(cx);
    let run = Run::new(targets, &live.machines, Instant::now());
    root.menu = None;
    root.drop_palette(cx);
    let ticker = cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            let going = this.update(cx, |this, cx| {
                update_together_step(this, cx);
                this.together.active.is_some()
            });
            if !going.unwrap_or(false) {
                return;
            }
        }
    });
    let together = &mut root.together;
    together.failures.clear();
    together.active = Some(Active {
        run,
        phase: Phase::Running,
        focus: cx.focus_handle(),
        dismiss: ScrollFocus::stop(cx),
        reopen: ScrollFocus::stop(cx),
        app_started: false,
        decided: false,
        done_at: None,
        _ticker: ticker,
    });
    update_together_step(root, cx);
}

/// Sends the command that updates `target`.
fn send(root: &mut Root, target: &Target) -> Result<String, String> {
    let request_id = root.request_id();
    let Screen::Connected(live) = &root.screen else {
        return Err(not_connected().into_owned());
    };
    let version = target.to.clone();
    let message = match &target.kind {
        Kind::Hub => ClientToHub::HubUpdate {
            request_id: request_id.clone(),
            version,
        },
        Kind::Daemon(machine) => ClientToHub::DaemonUpdate {
            request_id: request_id.clone(),
            machine: machine.clone(),
            version,
        },
        Kind::Senju(device) => ClientToHub::SenjuUpdate {
            request_id: request_id.clone(),
            device: device.clone(),
            version,
        },
        // Downloaded by this app itself.
        Kind::App => return Err(String::new()),
    };
    live.send(&message).map_err(|error| error.to_string())?;
    Ok(request_id)
}

/// Goes on with the run: sends every command not sent yet and starts this app's download, looks at what the Gasho
/// server tells of each and at this app's own update, and, once nothing is under way, opens this app again, asks
/// first, tells what was not updated, or closes the panel.
pub(in crate::ui) fn update_together_step(root: &mut Root, cx: &mut Context<Root>) {
    let (online, to_send) = match (&root.screen, &root.together.active) {
        (Screen::Connected(live), Some(active)) => (matches!(live.link, Link::Online), active.run.to_send()),
        _ => return,
    };
    let now = Instant::now();
    for target in to_send {
        let sent = if online {
            send(root, &target)
        } else {
            Err(not_connected().into_owned())
        };
        let Some(active) = &mut root.together.active else {
            return;
        };
        match sent {
            Ok(request_id) => active.run.sent(&target.kind, request_id, now),
            Err(error) => active.run.send_failed(&target.kind, &error),
        }
    }
    let starts_app = (root.together.active.as_mut())
        .is_some_and(|active| active.run.has_app() && !std::mem::replace(&mut active.app_started, true));
    if starts_app {
        // The version the dialog named, and no other: should another be offered by now, it is not downloaded in its
        // place, and the person is asked about it anew.
        let asked = (root.together.active.as_ref())
            .and_then(|active| active.run.targets().into_iter().find(|target| target.kind == Kind::App))
            .map(|app| app.to);
        let offered = root.app_update_offered();
        if let (Some(found), true) = (&offered, offered != asked) {
            let why = i18n::text_with("together-app-changed", [("version", found.as_str().into())]);
            if let Some(active) = &mut root.together.active {
                active.run.send_failed(&Kind::App, &why);
            }
        } else {
            root.together.hold_app = true;
            root.start_update(cx);
            if root.app_stand().is_none() {
                root.together.hold_app = false;
                if let Some(active) = &mut root.together.active {
                    active.run.send_failed(&Kind::App, "");
                }
            }
        }
    }
    let app = root.app_stand();
    let written = root.written_and_not_kept(cx);
    let (Screen::Connected(live), Some(active)) = (&root.screen, &mut root.together.active) else {
        return;
    };
    active.run.observe(&live.machines, online, app.as_ref(), now);
    let (mut close, mut leave) = (false, false);
    active.phase = match active.run.end() {
        _ if app == Some(AppStand::Leaving) => Phase::Leaving,
        None => Phase::Running,
        Some(End::Done) => {
            let since = *active.done_at.get_or_insert(now);
            close = now.saturating_duration_since(since) >= DONE_SHOWN;
            Phase::Done
        }
        Some(End::Failed { count, app_ready }) => Phase::Failed { count, app_ready },
        Some(End::AppReady) if active.decided => active.phase,
        Some(End::AppReady) => {
            active.decided = true;
            if written {
                Phase::Ready
            } else {
                leave = true;
                Phase::Leaving
            }
        }
    };
    if matches!(app, Some(AppStand::Failed(_))) {
        root.together.hold_app = false;
    }
    if leave {
        root.reopen_for_update(cx);
    }
    if close {
        close_panel(root);
    }
    cx.notify();
}

/// Closes the panel: what the run itself gave up on is kept for the cards.
fn close_panel(root: &mut Root) {
    let together = &mut root.together;
    if let Some(active) = together.active.take() {
        together.failures = active.run.gave_up().into_iter().collect();
        together.refocus = true;
    }
}

/// The answer to a command. Whether it was one of the run's.
pub(in crate::ui) fn update_together_result(
    root: &mut Root,
    request_id: &str,
    result: &CommandResult,
    cx: &mut Context<Root>,
) -> bool {
    let Some(active) = &mut root.together.active else {
        return false;
    };
    if (active.run.answered(request_id, result.ok, result.error.as_deref())).is_none() {
        return false;
    }
    update_together_step(root, cx);
    true
}

/// Whether the dialog asks of this app among others: the version it names stays the one offered meanwhile.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
pub(in crate::ui) fn update_together_asks_app(ask: &TogetherAsk) -> bool {
    ask.targets.iter().any(|target| target.kind == Kind::App)
}

/// Whether this app, downloaded and checked just now, waits for a run rather than opening again by itself.
// In a page and on Android, the app is not updated by itself: nothing asks.
#[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
pub(in crate::ui) fn update_together_holds_app(root: &mut Root) -> bool {
    std::mem::take(&mut root.together.hold_app)
}

/// Why the last run gave up on the Gasho server (`machine`: none) or a working server, for its card.
pub(in crate::ui) fn update_together_failure(together: &Together, machine: Option<&str>) -> Option<String> {
    let kind = machine.map_or(Kind::Hub, |id| Kind::Daemon(id.to_owned()));
    together.failures.get(&kind).cloned()
}

/// The sentence at the top and the number of 「すべて更新（N）」, with the Senjus and this app in them. `manual`: some
/// are updated by a command on their machine.
pub(in crate::ui) fn update_together_summary(
    live: &Live,
    together: &Together,
    summary: Summary,
    _count: usize,
    manual: bool,
) -> (Summary, usize) {
    let targets = all_targets(live, together);
    (together::summary(summary, &targets, manual), targets.len())
}

/// Whether a Senju can be updated: 端末's badge in the sidebar.
pub(in crate::ui) fn senju_update_out(live: &Live) -> bool {
    screens::shown_senju(live).is_some() && !together::senju_targets(&live.machines).is_empty()
}

/// A Senju's update in its card's 「…」, where it and the Gasho server take one.
pub(in crate::ui) fn senju_update_items(live: &Live, id: &str, running: bool) -> Vec<CardItem> {
    let latest = live.machines.latest.as_ref();
    let senju = screens::shown_senju(live).and_then(|list| list.iter().find(|s| s.id == id));
    let Some((senju, to)) = senju.and_then(|s| Some((s, together::senju_update_to(s, latest)?))) else {
        return vec![];
    };
    vec![CardItem {
        label: i18n::text_with("together-senju-update", [("version", to.as_str().into())]),
        action: (!running).then(|| {
            MenuAction::DeviceUpdate(UpdateTarget {
                machine: Some(id.to_owned()),
                name: senju.name.clone(),
                version: to,
                back: false,
            })
        }),
        danger: false,
    }]
}

/// The mark of a Senju's card: the version it can be updated to, or that it is updating.
pub(in crate::ui) fn senju_update_mark(live: &Live, senju: &SenjuInfo) -> Option<Mark> {
    if senju.update.as_ref().is_some_and(|u| u.progress.is_some()) {
        return Some(Mark::Busy);
    }
    together::senju_update_to(senju, live.machines.latest.as_ref()).map(Mark::To)
}

/// What a Senju's card says of its update: why it was not updated, or why it cannot be from Gasho.
pub(in crate::ui) fn senju_update_notes(live: &Live, together: &Together, senju: &SenjuInfo) -> Vec<CardNote> {
    let said = |tone, text: String| CardNote {
        tone,
        text,
        detail: None,
        command: None,
    };
    if let Some(why) = together.failures.get(&Kind::Senju(senju.id.clone())) {
        return vec![said(Tone::Error, why.clone())];
    }
    let Some(update) = senju.update.as_ref() else {
        return vec![];
    };
    // Of a version it does not run: what it told of an update that went through says nothing more.
    let not_running = |version: &str| senju.version.as_deref() != Some(version);
    if let Some(failed) = update.failed.as_ref().filter(|f| not_running(&f.version)) {
        return vec![said(Tone::Error, together::failed_text(failed))];
    }
    if let Some(rolled_back) = update.rolled_back.as_ref().filter(|r| not_running(&r.from)) {
        return vec![said(Tone::Warn, together::rolled_back_text(rolled_back))];
    }
    let newer = (live.machines.latest.as_ref())
        .and_then(|latest| latest.senju.as_deref())
        .is_some_and(|to| {
            (senju.version.as_deref()).is_none_or(|v| bulk_update::version_key(to) > bulk_update::version_key(v))
        });
    if newer && !update.can_update {
        let why = (update.reason.clone()).unwrap_or_else(|| i18n::text("together-senju-cannot").into_owned());
        return vec![said(Tone::Muted, why)];
    }
    vec![]
}

/// What the dialog of one update says last: that Gasho cannot be used until it is done. Going back goes as before.
pub(in crate::ui) fn update_lock_line(back: bool) -> Option<String> {
    (!back).then(|| i18n::text("together-ask-lock").into_owned())
}

/// What the dialog asks before several are updated at once, or a Senju alone, and its button.
pub(in crate::ui) fn together_text(ask: &TogetherAsk) -> (String, SharedString) {
    let count = ask.targets.len();
    let to = together::highest_to(&ask.targets);
    let title = match ask.targets.as_slice() {
        [target] => i18n::text_with(
            "together-ask-senju",
            [
                ("name", target.name.as_str().into()),
                ("version", target.to.as_str().into()),
            ],
        ),
        targets if targets.iter().all(|target| target.to == to) => {
            i18n::text_with("together-ask-all-to", [("count", count.into()), ("version", to.into())])
        }
        _ => i18n::text_with("together-ask-all", [("count", count.into())]),
    };
    (title, i18n::text("together-ask-run").into_owned().into())
}

/// What the dialog says under its title.
pub(in crate::ui) fn together_body(live: &Live, ask: &TogetherAsk, cx: &Context<Root>) -> Div {
    let lines = |lines: Vec<String>| {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(lines.into_iter().enumerate().map(|(i, line)| {
                div()
                    .debug_selector(move || format!("update-together-line-{i}"))
                    .child(line)
            }))
    };
    if let [target] = ask.targets.as_slice() {
        let to = target.to.as_str();
        return lines(vec![
            i18n::text_with("together-ask-senju-does", [("version", to.into())]),
            i18n::text("together-ask-senju-meanwhile").into_owned(),
            i18n::text("together-ask-lock").into_owned(),
        ]);
    }
    let list = div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .children(ask.targets.iter().enumerate().map(|(i, target)| {
            let versions = note(versions(target))
                .id(("update-all-versions", i))
                .debug_selector(move || format!("update-all-versions-{i}"))
                .flex_none()
                .font_family(MONO);
            let versions = match changes_url(target) {
                Some(url) => versions
                    .cursor_pointer()
                    .tooltip(tooltip::text(i18n::text("together-ask-changes").into_owned()))
                    .hover_now(|s| s.underline().text_color(FOREGROUND()))
                    .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                    .into_any_element(),
                None => versions.into_any_element(),
            };
            // What waits on a working server.
            let (inputs, requests) = match &target.kind {
                Kind::Daemon(id) => (live.machines.list.iter().find(|m| m.id == *id))
                    .map(bulk_update::pending_work)
                    .unwrap_or_default(),
                _ => (0, 0),
            };
            let inputs = (inputs > 0).then(|| {
                div()
                    .debug_selector(move || format!("update-all-inputs-{i}"))
                    .child(i18n::text_with("together-ask-inputs", [("count", inputs.into())]))
            });
            let requests = (requests > 0).then(|| {
                div()
                    .debug_selector(move || format!("update-all-requests-{i}"))
                    .child(i18n::text_with("together-ask-requests", [("count", requests.into())]))
            });
            div()
                .flex()
                .flex_col()
                .gap_1()
                .px(px(14.))
                .py(px(10.))
                .when(i > 0, |b| b.border_t_1().border_color(border()))
                .child(
                    row()
                        .min_w_0()
                        .gap(px(10.))
                        .child(
                            div()
                                .debug_selector(move || format!("update-all-icon-{i}"))
                                .flex_none()
                                .child(icon(glyph(&target.kind), 16., MUTED_FG())),
                        )
                        .child(
                            div()
                                .debug_selector(move || format!("update-all-name-{i}"))
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(FOREGROUND())
                                .child(target.name.clone()),
                        )
                        .child(versions),
                )
                .children([inputs, requests].into_iter().flatten().map(|waits| waits.tw_text_xs()))
        }));
    let mut says = vec![
        i18n::text("together-ask-together").into_owned(),
        i18n::text("together-ask-back").into_owned(),
    ];
    if ask.targets.iter().any(|target| target.kind == Kind::App) {
        says.push(i18n::text("together-ask-app-last").into_owned());
    }
    listed().child(list).child(lines(says))
}

/// The versions a target goes from and to: 「1.133.1 → 1.134.0」.
fn versions(target: &Target) -> String {
    match &target.from {
        Some(from) => format!("{from} → {}", target.to),
        None => target.to.clone(),
    }
}

/// Where the changes of a target's update are told, on GitHub.
fn changes_url(target: &Target) -> Option<String> {
    let from = target.from.as_deref()?;
    match &target.kind {
        Kind::Hub => Some(bulk_update::changes_url(true, from, &target.to)),
        Kind::Daemon(_) => Some(bulk_update::changes_url(false, from, &target.to)),
        Kind::App => Some(bulk_update::app_changes_url(from, &target.to)),
        Kind::Senju(_) => None,
    }
}

/// The icon of what a target is.
fn glyph(kind: &Kind) -> &'static str {
    match kind {
        Kind::Hub => "server",
        Kind::Daemon(_) => "monitor",
        Kind::Senju(_) => "monitor-smartphone",
        Kind::App => "app-window",
    }
}

/// Whether the panel is over the window.
pub(in crate::ui) fn update_lock_shown(root: &Root) -> bool {
    root.together.active.is_some()
}

/// Whether the panel has the keys: the window does not take them back for itself.
pub(in crate::ui) fn update_lock_focused(root: &Root, window: &Window) -> bool {
    (root.together.active.as_ref()).is_some_and(|active| active.has_keys(window))
}

/// Before the screen is drawn: which version of this app 「すべて更新」 can put in, and the keys in the panel while it
/// is over the window, back in the window once it has closed.
pub(in crate::ui) fn sync_update_lock(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) {
    root.together.app = root.app_update_offered();
    let together = &mut root.together;
    match &together.active {
        Some(active) => {
            if !active.has_keys(window) {
                window.focus(&active.focus, cx);
            }
        }
        None => {
            if std::mem::take(&mut together.refocus) {
                window.focus(&root.focus, cx);
            }
        }
    }
}

/// The keys while the panel is over the window, taken before anything else: none reaches the screen under it. Tab
/// goes among the panel's buttons, and Enter and Space press the one with the focus. Esc does not close it.
pub(in crate::ui) fn lock_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    shell.capture_key_down(window.listener_for(root, Root::key_under_update_lock))
}

impl Root {
    fn key_under_update_lock(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(active) = &self.together.active else {
            return;
        };
        cx.stop_propagation();
        let buttons = active.buttons();
        let at = (buttons.iter()).position(|(_, focus)| focus.handle.is_focused(window));
        let keys = &event.keystroke;
        match keys.key.as_str() {
            "tab" if !buttons.is_empty() => {
                let count = buttons.len();
                let next = match (at, keys.modifiers.shift) {
                    (Some(at), false) => (at + 1) % count,
                    (Some(at), true) => (at + count - 1) % count,
                    (None, false) => 0,
                    (None, true) => count - 1,
                };
                let handle = buttons[next].1.handle.clone();
                window.focus(&handle, cx);
                cx.notify();
            }
            "enter" | "space" if !event.is_held && !keys.modifiers.modified() => {
                let press = at.map(|at| buttons[at].0);
                if let Some(press) = press {
                    self.press_update_lock(press, cx);
                }
            }
            _ => {}
        }
    }

    /// A button of the panel: 「あとで」 and 「閉じる」 close it, 「開き直す」 opens the new version of this app.
    fn press_update_lock(&mut self, press: Press, cx: &mut Context<Self>) {
        let shown = (self.together.active.as_ref())
            .is_some_and(|active| active.buttons().iter().any(|(button, _)| *button == press));
        if !shown {
            return;
        }
        match press {
            Press::Dismiss => close_panel(self),
            Press::Reopen => {
                self.reopen_for_update(cx);
                update_together_step(self, cx);
            }
        }
        cx.notify();
    }
}

/// The panel over the whole window while a run is under way or ended and not closed: its title, how many are done,
/// and a line for each target with its versions, its step and how far it is. It takes every click under it.
pub(in crate::ui) fn update_lock_panel(root: &Root, cx: &Context<Root>) -> Option<AnyElement> {
    let active = root.together.active.as_ref()?;
    let run = &active.run;
    let targets = run.targets();
    let (finished, total) = run.finished();
    // The version the panel names: the highest they go to, and this app's.
    let highest = together::highest_to(&targets).to_owned();
    let app_to =
        (targets.iter().find(|target| target.kind == Kind::App)).map_or_else(String::new, |app| app.to.clone());
    let (title, sub) = match active.phase {
        Phase::Running => {
            let title = match targets.as_slice() {
                [one] => {
                    // With no space after a name that does not end in Latin letters.
                    let id = if together::follows_closely(&one.name) {
                        "together-lock-title-one-close"
                    } else {
                        "together-lock-title-one"
                    };
                    i18n::text_with(id, [("name", one.name.as_str().into())])
                }
                _ => i18n::text_with("together-lock-title", [("count", total.into())]),
            };
            (title, Some(i18n::text("together-lock-sub").into_owned()))
        }
        Phase::Done => (
            i18n::text_with("together-lock-done", [("version", highest.as_str().into())]),
            None,
        ),
        Phase::Leaving => (
            i18n::text_with("together-lock-leaving", [("version", app_to.as_str().into())]),
            None,
        ),
        Phase::Ready => {
            let sub = if root.unsaved_files(cx) {
                "together-lock-ready-sub-files"
            } else {
                "together-lock-ready-sub"
            };
            (
                i18n::text_with("together-lock-ready", [("version", app_to.as_str().into())]),
                Some(i18n::text(sub).into_owned()),
            )
        }
        Phase::Failed { count, .. } => (
            i18n::text_with("together-lock-failed", [("version", highest.as_str().into())]),
            Some(i18n::text_with("together-lock-failed-sub", [("count", count.into())])),
        ),
    };
    let counted = (total > 1 && active.phase == Phase::Running).then(|| {
        div()
            .debug_selector(|| "update-lock-count".into())
            .flex_none()
            .font_family(MONO)
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(format!("{finished}/{total}"))
    });
    // Before the title, as the prototype has it: whether it goes on, went well, or left something behind.
    let title_mark = match active.phase {
        Phase::Running | Phase::Leaving => spinning(
            "update-lock-title-busy",
            "loader-circle",
            16.,
            MUTED_FG(),
            1.,
            &root.parts.update_lock_motion,
        ),
        Phase::Done | Phase::Ready => icon("check", 16., rgb(EMERALD_400)).into_any_element(),
        Phase::Failed { .. } => icon("triangle-alert", 16., rgb(AMBER_400)).into_any_element(),
    };
    let head = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            row()
                .gap_3()
                .child(
                    div()
                        .debug_selector(|| "update-lock-title-mark".into())
                        .flex_none()
                        .child(title_mark),
                )
                .child(
                    div()
                        .debug_selector(|| "update-lock-title".into())
                        .flex_1()
                        .min_w_0()
                        .tw_text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .children(counted),
        )
        .children(sub.map(|sub| {
            div()
                .debug_selector(|| "update-lock-sub".into())
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(sub)
        }));
    let ended = run.end().is_some();
    let list = div()
        .id("update-lock-list")
        .min_h_0()
        .scroll_down()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .children(run.rows().enumerate().map(|(i, (target, stand))| {
            let (step, done, failed) = match stand {
                Stand::Running { label, done } => (label.clone(), Some(*done), false),
                Stand::Ready => {
                    let to = target.to.as_str();
                    let step = if active.phase == Phase::Leaving {
                        i18n::text_with("together-step-leaving", [("version", to.into())])
                    } else if ended {
                        i18n::text_with("together-step-ready", [("version", to.into())])
                    } else {
                        i18n::text("together-step-waiting").into_owned()
                    };
                    (step, None, false)
                }
                Stand::Done => (i18n::text("together-step-done").into_owned(), None, false),
                Stand::Failed(why) => (why.clone(), None, true),
            };
            let mark = match (done, failed) {
                (Some(_), _) => spinning(
                    SharedString::from(format!("update-lock-busy-{i}")),
                    "loader-circle",
                    16.,
                    MUTED_FG(),
                    1.,
                    &root.parts.update_lock_motion,
                ),
                (None, false) => icon("check", 16., rgb(EMERALD_400)).into_any_element(),
                (None, true) => icon("x", 16., rgb(RED_400)).into_any_element(),
            };
            // How far it is: a little from the start, so that the line shows it has begun.
            let (far, color): (f32, Hsla) = match (done, failed) {
                (Some(done), _) => (done.clamp(0.04, 1.) as f32, FOREGROUND().into()),
                (None, false) => (1., rgb(EMERALD_400).into()),
                (None, true) => (1., rgb(RED_400).into()),
            };
            let tone: Hsla = if failed { rgb(RED_400).into() } else { MUTED_FG().into() };
            div()
                .debug_selector(move || format!("update-lock-row-{i}"))
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(14.))
                .py(px(10.))
                .when(i > 0, |b| b.border_t_1().border_color(border()))
                .child(
                    row()
                        .min_w_0()
                        .gap(px(10.))
                        .child(div().flex_none().child(icon(glyph(&target.kind), 16., MUTED_FG())))
                        .child(
                            div()
                                .debug_selector(move || format!("update-lock-name-{i}"))
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(FOREGROUND())
                                .child(target.name.clone()),
                        )
                        .child(
                            note(versions(target))
                                .debug_selector(move || format!("update-lock-versions-{i}"))
                                .flex_none()
                                .font_family(MONO),
                        )
                        .child(
                            div()
                                .debug_selector(move || format!("update-lock-mark-{i}"))
                                .flex_none()
                                .size(px(16.))
                                .child(mark),
                        ),
                )
                .child(
                    div().h(px(3.)).w_full().rounded_full().bg(border()).child(
                        div()
                            .debug_selector(move || format!("update-lock-bar-{i}"))
                            .h_full()
                            .rounded_full()
                            .bg(color)
                            .w(relative(far)),
                    ),
                )
                .child(
                    div()
                        .debug_selector(move || format!("update-lock-step-{i}"))
                        .tw_text_xs()
                        .text_color(tone)
                        .child(step),
                )
        }));
    let buttons = active.buttons();
    let buttons = (!buttons.is_empty()).then(|| {
        div()
            .flex()
            .justify_end()
            .gap_2()
            .children(buttons.into_iter().map(|(press, focus)| {
                let (id, label) = match (press, active.phase) {
                    (Press::Reopen, _) => ("update-lock-reopen", "together-lock-reopen"),
                    (Press::Dismiss, Phase::Ready) => ("update-lock-later", "together-lock-later"),
                    (Press::Dismiss, _) => ("update-lock-close", "together-lock-close"),
                };
                let label = i18n::text(label).into_owned();
                let button = match press {
                    Press::Reopen => primary(id, label, true),
                    Press::Dismiss => secondary(id, label, true),
                };
                pressable_button(
                    button.debug_selector(move || id.into()),
                    Some(focus),
                    true,
                    cx,
                    move |this, _, cx| this.press_update_lock(press, cx),
                )
                .into_any_element()
            }))
    });
    let panel = div()
        .debug_selector(|| "update-lock-panel".into())
        .w(px(PANEL_WIDTH))
        .max_w_full()
        .max_h_full()
        .flex()
        .flex_col()
        .gap_4()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .p_5()
        .text_color(FOREGROUND())
        .tw_text_sm()
        .child(head)
        .child(list)
        .children(buttons);
    let veil = div()
        .id("update-lock")
        .debug_selector(|| "update-lock".into())
        .track_focus(&active.focus)
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .bg(rgba(VEIL))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .child(panel);
    Some(deferred(veil).with_priority(UPDATE_LOCK_PRIORITY).into_any_element())
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// What the panel says, for the tests: its phase, and each target's name with where it stands.
    pub(in crate::ui) fn update_lock_for_test(&self) -> Option<(&'static str, Vec<(String, Stand)>)> {
        let active = self.together.active.as_ref()?;
        let phase = match active.phase {
            Phase::Running => "running",
            Phase::Done => "done",
            Phase::Ready => "ready",
            Phase::Failed { .. } => "failed",
            Phase::Leaving => "leaving",
        };
        let rows = (active.run.rows())
            .map(|(target, stand)| (target.name.clone(), stand.clone()))
            .collect();
        Some((phase, rows))
    }
}

/// In a page and on Android, the app is not updated by itself (`no_updates.rs`): none of it is offered, and none is under
/// way.
#[cfg(any(target_family = "wasm", target_os = "android"))]
mod no_app_update {
    use gasho_gpui::trial::update_together::AppStand;
    use gpui::{App, Context};

    use crate::ui::Root;

    impl Root {
        pub(in crate::ui) fn app_update_offered(&self) -> Option<String> {
            None
        }

        pub(in crate::ui) fn app_stand(&self) -> Option<AppStand> {
            None
        }

        pub(in crate::ui) fn reopen_for_update(&mut self, _: &mut Context<Self>) {}

        pub(in crate::ui) fn written_and_not_kept(&self, _: &App) -> bool {
            false
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;

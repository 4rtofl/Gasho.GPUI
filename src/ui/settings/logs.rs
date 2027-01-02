// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 設定 › ログ (the trial feature log-view, 4rtofl/Gasho.Epic#2233, Gasho Canary's alone): the run log of a gasho-daemon,
//! of gasho-hub or of a gasho-senju, the newest line first, read a page at a time as what was read comes to its end
//! ([`gasho_gpui::trial::logs`]). What is asked for and what comes are not written in the app's own run log.
//!
//! As 「モニタ」 is ([`super::monitor`]), what shows it is a view of its own, drawn over the place the dialog of the
//! settings leaves it: a page that comes has it alone drawn again, and of its lines those in view alone.

use std::borrow::Cow;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::calendar::civil_from_days;
use gasho_gpui::i18n::{self, dates};
use gasho_gpui::schedule::Clock;
use gasho_gpui::state::{ClientToHub, HubToClient};
use gasho_gpui::trial::logs::{
    At, Failure, Filters, LogLevel, MOST_WORDS, Reading, Source, Standing, command, days, exported, programs, sources,
    written,
};
use gasho_gpui::trial::machines::Part;
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, AnyView, App, Context, Div, Empty, Entity, Focusable, Hsla, KeyDownEvent, ListAlignment, ListOffset,
    ListState, MouseButton, MouseDownEvent, Pixels, Render, Role, SharedString, Stateful, StyleRefinement, Task,
    WeakEntity, Window, deferred, div, list, point, prelude::*, px,
};

use super::super::anim::{HoverColors, HoverColorsExt};
use super::super::conversation_pick::{Copied, Kind, Mark, Path, TextPicks};
use super::super::focus_ring::FocusRingExt;
use super::super::fonts::{LineColors, mono_text};
use super::super::icons::icon;
use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::parts::{Spot, drawn_at};
use super::super::scrollbar::{ListScroll, list_scrollbars};
use super::super::search_bar::{BarShape, shaped_search_bar};
use super::super::select::{OnPick, SelectOption, select};
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::{
    AMBER_400, FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, RADIUS_2XL, RADIUS_LG, RED_400, TwText, alpha, border,
    border_hover, rgb,
};
use super::super::{Link, Live, Root, Screen, reading, tooltip, trial};
use super::{Category, PRIORITY, Settings, titled};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// The controls, by what the keys come to them by.
const SOURCE: &str = "logs-source";
const LEVEL: &str = "logs-level";
const SINCE: &str = "logs-since";
const UNTIL: &str = "logs-until";
const LINES: &str = "logs-lines";

/// A page is waited for so long: gasho-hub gives up on the one it asks after 15 seconds.
const PATIENCE: Duration = Duration::from_secs(20);
/// What could not be sent, as where too much waits to be, is tried again after so long.
const RETRY: Duration = Duration::from_secs(1);
/// Words are looked for once none was typed for so long.
const TYPED: Duration = Duration::from_millis(400);
/// What picks the lines is in two rows where there is this much room for it.
const TWO_ROWS: f32 = 640.;
/// How far past its edges the list is laid out: older lines are asked for that much before the last one is in view.
const AHEAD: Pixels = px(200.);
/// How far ↑ and ↓ scroll the lines.
const STEP: Pixels = px(54.);
/// How high a line of the log is drawn, and the room over it and under it.
const LINE: f32 = 18.;
const ROOM: f32 = 2.;

/// The levels to pick from, each with those that matter more, by their texts.
const LEVELS: [(Option<LogLevel>, &str); 4] = [
    (None, "settings-logs-level-all"),
    (Some(LogLevel::Info), "settings-logs-level-info"),
    (Some(LogLevel::Warn), "settings-logs-level-warn"),
    (Some(LogLevel::Error), "settings-logs-level-error"),
];

pub(in crate::ui) struct LogsView {
    root: WeakEntity<Root>,
    /// Where the dialog of the settings has room for it.
    spot: Spot,
    /// The one picked whose log is shown, or the one shown until one is.
    part: Option<Part>,
    /// Whether that can be read, as it was last seen.
    standing: Option<Standing>,
    /// On the connection there is now, gasho-hub has not told yet who is there: what is known of them is of the one
    /// before, and they may be older by now.
    untold: bool,
    filters: Filters,
    search: Entity<TextInput>,
    reading: Reading,
    /// The lines read, and after them what is said of the rest.
    list: ListState,
    /// How wide the list was as those not laid out yet were last given about their height; none once it has others.
    guessed: Rc<Cell<Option<Pixels>>>,
    picks: TextPicks,
    /// What was picked as both its ends were last drawn, by the pick's turn: a line scrolled away is not drawn.
    picked: Option<(u64, String)>,
    /// Gives up on the page asked for.
    patience: Option<Task<()>>,
    retry: Option<Task<()>>,
    typing: Option<Task<()>>,
    /// How many times it was read from its newest line: what is done with the lines meanwhile is of that one alone.
    turn: u64,
    /// What came of the lines written out, or why they were not.
    said: Option<Result<SharedString, SharedString>>,
    /// The clock of the one who looks.
    clock: Clock,
}

impl LogsView {
    fn new(root: WeakEntity<Root>, search: Entity<TextInput>) -> Self {
        Self {
            root,
            spot: Spot::default(),
            part: None,
            standing: None,
            untold: false,
            filters: Filters::default(),
            search,
            reading: Reading::default(),
            list: ListState::new(1, ListAlignment::Top, AHEAD),
            guessed: Rc::default(),
            picks: TextPicks::default(),
            picked: None,
            patience: None,
            retry: None,
            typing: None,
            turn: 0,
            said: None,
            clock: super::super::scheduled::clock,
        }
    }

    /// Forgets all that was read and picked: another registration has others.
    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.start_over();
        self.part = None;
        self.standing = None;
        self.typing = None;
        self.filters = Filters::default();
        self.search.update(cx, |search, cx| search.set_text("", cx));
    }

    /// The log is read from its newest line again, and no page asked for before is waited for.
    fn start_over(&mut self) {
        self.reading = Reading::default();
        self.turn += 1;
        self.list.reset(1);
        self.guessed.set(None);
        self.picks.clear();
        self.picked = None;
        self.said = None;
        self.cut_off();
    }

    /// No page is waited for any more: the one that was is to be asked for again.
    fn cut_off(&mut self) {
        self.reading.cut_off();
        self.patience = None;
        self.retry = None;
    }

    fn show(&mut self, part: Option<Part>) {
        if self.part != part {
            self.part = part;
            self.standing = None;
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

    /// One of `sources` is shown: until another is picked, the first that can be read as it is opened.
    fn settle_on(&mut self, sources: &[Source]) {
        let there = |part: &Part| sources.iter().any(|source| source.part == *part);
        if !sources.is_empty() && !self.part.as_ref().is_some_and(there) {
            let first = (sources.iter())
                .find(|source| source.standing == Standing::Ready)
                .or_else(|| sources.first());
            self.show(first.map(|source| source.part.clone()));
        }
    }

    /// Whether a page is to be asked for now, of the one shown of `sources`.
    fn wants(&mut self, sources: &[Source], cx: &mut Context<Self>) -> bool {
        self.settle_on(sources);
        let standing = (sources.iter())
            .find(|source| Some(&source.part) == self.part.as_ref())
            .map(|source| source.standing);
        if standing != self.standing {
            self.standing = standing;
            cx.notify();
        }
        if standing != Some(Standing::Ready) {
            self.cut_off();
            return false;
        }
        *self.reading.at() == At::Wanted && self.retry.is_none()
    }

    /// The page wanted is asked for by `id`.
    fn asked(&mut self, id: String, cx: &mut Context<Self>) {
        self.reading.asked(id.clone());
        self.patience = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PATIENCE).await;
            this.update(cx, |this, cx| {
                if this.reading.give_up(&id) {
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    /// Has the page wanted asked for after [`RETRY`], if one still is.
    fn ask_later(&mut self, cx: &mut Context<Self>) {
        self.retry = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RETRY).await;
            let root = this.update(cx, |this, _| {
                this.retry = None;
                this.root.clone()
            });
            if let Ok(root) = root {
                root.update(cx, |root, cx| root.sync_logs(cx)).ok();
            }
        }));
    }

    /// Whether gasho-hub is connected, and told who is there.
    fn reaches(&self, live: &Live) -> bool {
        matches!(live.link, Link::Online) && !self.untold
    }

    /// Those whose logs there are.
    fn sources(&self, live: &Live) -> Vec<Source> {
        sources(&live.machines, self.reaches(live), live.direct)
    }

    /// What is said after the lines, and the text of the button that goes on from there.
    fn says(&self, live: &Live) -> (Cow<'static, str>, Option<&'static str>) {
        const AGAIN: Option<&str> = Some("common-retry");
        let offline = || i18n::text("settings-logs-offline");
        let outdated = || match &self.part {
            Some(part) => {
                let programs = i18n::listed(programs(part, live.direct));
                i18n::text_with("settings-logs-outdated", [("programs", programs.into())]).into()
            }
            None => i18n::text("settings-logs-unreadable"),
        };
        match self.standing {
            Some(Standing::Offline) => return (offline(), None),
            Some(Standing::Outdated) => return (outdated(), None),
            None if !self.reaches(live) => return (offline(), None),
            _ => {}
        }
        match self.reading.at() {
            At::Wanted | At::Asked(_) | At::More => (i18n::text("common-loading"), None),
            At::Searched => (i18n::text("settings-logs-searched"), Some("settings-logs-search-on")),
            At::End => {
                let id = match (self.reading.lines().is_empty(), self.filters.any()) {
                    (false, _) => "settings-logs-end",
                    (true, true) => "settings-logs-none",
                    (true, false) => "settings-logs-empty",
                };
                (i18n::text(id), None)
            }
            At::Failed(Failure::Offline) => (offline(), AGAIN),
            At::Failed(Failure::Outdated) => (outdated(), AGAIN),
            At::Failed(Failure::Off) => (i18n::text("settings-logs-off"), AGAIN),
            At::Failed(Failure::Unreadable) => (i18n::text("settings-logs-unreadable"), AGAIN),
            At::Failed(Failure::NoAnswer) => (i18n::text("settings-logs-no-answer"), AGAIN),
        }
    }

    /// The command that prints the log where the app can not read it: gasho-hub's own, while that is not connected, but
    /// not of one known to be too old to have it.
    fn by_command(&self, live: &Live) -> Option<String> {
        let part = (self.part.as_ref()).filter(|part| matches!(part, Part::Hub) && !self.reaches(live));
        let has = (live.machines.server.as_ref()).is_none_or(|server| server.can_read_logs);
        part.filter(|_| has).map(command)
    }

    /// What is picked of the lines, those scrolled away since too.
    fn picked_text(&self) -> Option<String> {
        let turn = self.picks.turn();
        let kept = || {
            (self.picked.as_ref())
                .filter(|(of, _)| *of == turn)
                .map(|(_, text)| text.clone())
        };
        self.picks.text().or_else(kept)
    }
}

impl Root {
    /// Whether 「ログ」 is the category shown in the settings open.
    fn logs_shown(&self, cx: &App) -> bool {
        self.settings_modal_open() && self.settings_page(cx).category() == Some(Category::Logs)
    }

    /// Asks for the page that is wanted, where the one shown can be asked; and forgets what was read once it is not
    /// shown. Run before each drawing, and at once as what is not drawn changes, as that may have changed, and as the
    /// settings are closed or show another category: by the next drawing it may be back.
    pub(in crate::ui) fn sync_logs(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if !self.logs_shown(cx) {
            self.logs.update(cx, |view, _| {
                if !matches!(view.reading.at(), At::Wanted) || !view.reading.lines().is_empty() {
                    view.start_over();
                }
                view.retry = None;
            });
            return;
        }
        let sources = self.logs.read(cx).sources(live);
        if !self.logs.update(cx, |view, cx| view.wants(&sources, cx)) {
            return;
        }
        let id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        self.logs.update(cx, |view, cx| {
            let Some(part) = &view.part else {
                return;
            };
            let get = (view.filters).ask(part, id.clone(), view.reading.cursor(), view.clock);
            if live.send(&ClientToHub::LogGet(get)).is_ok() {
                view.asked(id, cx);
            } else {
                view.ask_later(cx);
            }
        });
    }

    /// Takes a page come from gasho-hub: whether `message` is one. Only what shows it is drawn again, and only for the
    /// page waited for. Who is there, which gasho-hub tells first on a connection, is taken after this, and what is wanted
    /// of them is asked for as the window is drawn with it.
    pub(in crate::ui) fn logs_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        let page = match message {
            HubToClient::LogPage(page) => page,
            HubToClient::Snapshot { .. } => {
                self.logs.update(cx, |view, _| view.untold = false);
                return false;
            }
            _ => return false,
        };
        if self.logs_shown(cx) {
            self.logs.update(cx, |view, cx| {
                let before = view.reading.lines().len();
                if let Some(came) = view.reading.take(page) {
                    view.patience = None;
                    // What is after the lines is laid out anew, for it to ask for more as it comes near.
                    view.list.splice(before..before + 1, came + 1);
                    view.guessed.set(None);
                    cx.notify();
                }
            });
        }
        self.sync_logs(cx);
        true
    }

    /// The connection was lost, or is another: what was asked for on the one before is not answered, and nothing is asked
    /// for until gasho-hub tells who is there.
    pub(in crate::ui) fn logs_connection(&mut self, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, _| {
            view.untold = true;
            view.cut_off();
        });
        self.sync_logs(cx);
    }

    /// What it is drawn from in [`Root`] may have changed.
    pub(in crate::ui) fn logs_changed(&self, cx: &mut Context<Self>) {
        if self.logs_shown(cx) {
            App::notify(cx, self.logs.entity_id());
        }
    }

    /// 「ログ」 opened at the log of `part`.
    pub(in crate::ui) fn open_logs(&mut self, part: Part, cx: &mut Context<Self>) {
        self.read_log_of(part, cx);
        self.pick_settings_category(Category::Logs, cx);
    }

    fn read_log_of(&mut self, part: Part, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            view.show(Some(part));
            cx.notify();
        });
        self.sync_logs(cx);
    }

    /// Changes what is shown of the log, which is read from its newest line again.
    fn filter_logs(&mut self, change: impl FnOnce(&mut Filters), cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            let before = view.filters.clone();
            change(&mut view.filters);
            if view.filters != before {
                view.start_over();
                cx.notify();
            }
        });
        self.sync_logs(cx);
    }

    /// Looks for the words typed.
    fn look_in_logs(&mut self, cx: &mut Context<Self>) {
        let view = self.logs.update(cx, |view, _| {
            view.typing = None;
            view.search.clone()
        });
        let search = view.read(cx);
        // What an input method has not put in yet is not looked for.
        if !search.is_composing() {
            let words = search.text().to_owned();
            self.filter_logs(|filters| filters.set_words(&words), cx);
        }
    }

    fn clear_logs_search(&mut self, cx: &mut Context<Self>) {
        let search = self.logs.read(cx).search.clone();
        search.update(cx, |search, cx| search.set_text("", cx));
        self.look_in_logs(cx);
    }

    fn read_logs_again(&mut self, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            view.start_over();
            cx.notify();
        });
        self.sync_logs(cx);
    }

    /// Goes on to older lines, or tries again what failed.
    fn read_more_logs(&mut self, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            if view.reading.go_on() {
                cx.notify();
            }
        });
        self.sync_logs(cx);
    }

    /// Copies the lines read, as the command prints them: neither a page nor Android has the app write a file.
    #[cfg(any(target_family = "wasm", target_os = "android"))]
    fn export_logs(&mut self, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            let text = exported(view.reading.lines(), view.clock);
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            view.said = Some(Ok(i18n::text("conversation-copied").into()));
            cx.notify();
        });
    }

    /// Asks where to write the lines read, as the command prints them, and writes them there, whatever is shown by then.
    /// What came of it is said where they still are what is shown.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    fn export_logs(&mut self, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            let Some(part) = &view.part else {
                return;
            };
            let text = exported(view.reading.lines(), view.clock);
            let name = gasho_gpui::trial::logs::file_name(part, now_ms() as i64, view.clock);
            let picked = cx.prompt_for_new_path(&super::super::default_download_dir(), Some(&name));
            let turn = view.turn;
            cx.spawn(async move |this, cx| {
                let error = |id: &str, e: String| -> Result<SharedString, SharedString> {
                    Err(i18n::text_with(id, [("error", e.into())]).into())
                };
                let said = match picked.await {
                    Ok(Ok(Some(to))) => {
                        let path = to.clone();
                        let saved = cx
                            .background_executor()
                            .spawn(async move { std::fs::write(path, text) })
                            .await;
                        match saved {
                            Ok(()) => {
                                let file = [("file", to.display().to_string().into())];
                                Ok(i18n::text_with("settings-logs-saved", file).into())
                            }
                            Err(e) => error("settings-logs-not-saved", e.to_string()),
                        }
                    }
                    Ok(Ok(None)) | Err(_) => return,
                    Ok(Err(e)) => error("app-save-where-failed", e.to_string()),
                };
                this.update(cx, |this, cx| {
                    if this.turn == turn {
                        this.said = Some(said);
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        });
    }

    /// A press in the lines starts picking their text.
    fn press_logs(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.logs.update(cx, |view, cx| {
            (view.picks).press(event.position, event.modifiers.shift, event.click_count);
            cx.notify();
        });
    }

    /// Scrolls the lines by `key`: whether it is a key that does.
    fn scroll_logs(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        self.logs.update(cx, |view, cx| {
            let page = view.list.viewport_bounds().size.height * 0.9;
            match key {
                "up" => view.list.scroll_by(-STEP),
                "down" => view.list.scroll_by(STEP),
                "pageup" => view.list.scroll_by(-page),
                "pagedown" => view.list.scroll_by(page),
                "home" => view.list.scroll_to(ListOffset::default()),
                "end" => view.list.scroll_to_end(),
                _ => return false,
            }
            cx.notify();
            true
        })
    }
}

/// What is picked of the lines, for Ctrl+C: none where the field that looks for words has the keys, or another is over
/// them.
pub(in crate::ui) fn picked_text(root: &Root, window: &Window, cx: &App) -> Option<String> {
    if !root.logs_shown(cx) || root.dialog_open(cx) || root.palette_open(cx) {
        return None;
    }
    let view = root.logs.read(cx);
    let typing = view.search.focus_handle(cx).is_focused(window);
    view.picked_text().filter(|_| !typing)
}

/// The field that looks for words, while 「ログ」 is shown.
pub(in crate::ui) fn field<'a>(root: &'a Root, cx: &'a App) -> Option<&'a Entity<TextInput>> {
    root.logs_shown(cx).then(|| &root.logs.read(cx).search)
}

/// Esc in the field, as in 「設定を探す」: it clears what was typed, then leaves the field. Whether the field had the keys.
pub(super) fn leave_field(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    let search = root.logs.read(cx).search.clone();
    if !search.focus_handle(cx).is_focused(window) {
        return false;
    }
    if search.read(cx).text().is_empty() {
        window.focus(&root.focus, cx);
    } else {
        root.clear_logs_search(cx);
    }
    true
}

/// What 「ログ」 holds, over the dialog of the settings, as [`super::monitor::layer`]; none while it is not shown.
pub(in crate::ui) fn layer(root: &Root, cx: &App) -> Option<AnyElement> {
    root.logs_shown(cx).then(|| {
        let (spot, view) = (root.logs.read(cx).spot.clone(), root.logs.clone());
        let drawn = drawn_at(move || {
            let place = spot.get()?;
            let view = AnyView::from(view).cached(StyleRefinement::default().size_full());
            Some((view.into_any_element(), place.bounds, place.mask))
        });
        deferred(drawn).with_priority(PRIORITY).into_any_element()
    })
}

impl Render for LogsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        if let Some(text) = self.picks.text() {
            self.picked = Some((self.picks.turn(), text));
        }
        self.picks.forget_drawn();
        let logs = cx.entity();
        let view = &*self;
        self.root
            .update(cx, |root, cx| draw(root, view, &logs, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

fn draw(root: &Root, view: &LogsView, logs: &Entity<LogsView>, cx: &Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let settings = root.settings_page(cx);
    let room = view.spot.get().map_or(0., |place| f32::from(place.bounds.size.width));
    // As a page of the settings in the dialog is, which has no round corners where it fills the window.
    let (pad, radius) = if trial::settings_narrow(&root.sidebar) {
        (0., 0.)
    } else {
        (8., RADIUS_2XL)
    };
    let inset = px(pad + 16.);
    let (rows, root) = (logs.clone(), view.root.clone());
    let lines = list(view.list.clone(), move |i, _, cx| row(&rows, &root, i, inset, cx)).size_full();
    let stop = settings.stops.stop(LINES, cx);
    let keys = cx.listener(|root, event: &KeyDownEvent, _, cx| {
        if !event.keystroke.modifiers.modified() && root.scroll_logs(&event.keystroke.key, cx) {
            cx.stop_propagation();
        }
    });
    let lines = stop
        .drawn(div().id(LINES))
        .debug_selector(|| LINES.into())
        .role(Role::List)
        .aria_label(SharedString::from(i18n::text("settings-logs")))
        .track_focus(&stop.focus)
        .on_key_down(keys)
        .on_mouse_down(MouseButton::Left, cx.listener(Root::press_logs))
        // What is around it does not scroll with it.
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .border_t_1()
        .border_color(border())
        .child(
            list_scrollbars(
                "logs-scrollbar",
                div().size_full().child(lines),
                Scrolled {
                    list: view.list.clone(),
                    guessed: view.guessed.clone(),
                },
            )
            .inside_corners(0., radius, 1.),
        )
        .child(view.picks.over_conversation())
        .focus_ring(Some(&stop.focus))
        .inset();
    div()
        .size_full()
        .flex()
        .flex_col()
        .text_color(FOREGROUND())
        .tw_text_sm()
        .child(head(view, live, room, settings, cx).px(inset))
        .child(lines)
        .into_any_element()
}

/// What picks the log and its lines, and what is done with them, over the lines.
fn head(view: &LogsView, live: &Live, room: f32, settings: &Settings, cx: &Context<Root>) -> Div {
    let row = || div().flex().items_center().gap_2();
    let title = titled("logs", None, i18n::text("settings-logs").into(), None, settings, cx).flex_1();
    let again = tool(
        "logs-refresh",
        "refresh-cw",
        "settings-logs-refresh",
        true,
        settings,
        cx,
        |root, cx| {
            root.read_logs_again(cx);
        },
    );
    let (glyph, name) = if cfg!(any(target_family = "wasm", target_os = "android")) {
        ("copy", "common-copy")
    } else {
        ("download", "settings-logs-export")
    };
    let export = tool(
        "logs-export",
        glyph,
        name,
        !view.reading.lines().is_empty(),
        settings,
        cx,
        Root::export_logs,
    );
    let source = source_field(view, live, settings, cx);
    let level = field_of(
        LEVEL,
        "settings-logs-level",
        LEVELS.iter().map(|(_, id)| i18n::text(id).into()).collect(),
        LEVELS.iter().position(|(level, _)| *level == view.filters.level),
        settings,
        cx,
        |root, i, cx| root.filter_logs(|filters| filters.level = LEVELS[i].0, cx),
    );
    let [since, until] = day_fields(view, settings, cx);
    let search = div()
        .id("logs-search-place")
        .debug_selector(|| "logs-search-place".into())
        .role(Role::SearchInput)
        .aria_label(SharedString::from(i18n::text("settings-logs-search")))
        .flex_1()
        .min_w_0()
        .child(shaped_search_bar(
            "logs-search",
            &view.search,
            BarShape::LANGUAGES,
            cx.listener(|root, _, window, cx| {
                root.clear_logs_search(cx);
                window.focus(&root.logs.read(cx).search.focus_handle(cx), cx);
            }),
        ));
    let held = div().flex().flex_col().gap_3().pt_3().pb_3();
    let held = if room >= TWO_ROWS {
        held.child(
            row()
                .child(title)
                .children(source.map(|field| field.w(px(260.))))
                .child(again)
                .child(export),
        )
        .child(
            row()
                .child(search)
                .child(level.w(px(140.)))
                .child(since.w(px(140.)))
                .child(until.w(px(140.))),
        )
    } else {
        held.child(row().child(title).child(again).child(export))
            .children(source)
            .child(row().child(search).child(level.w(px(140.))))
            .child(row().child(since.flex_1().min_w_0()).child(until.flex_1().min_w_0()))
    };
    let skipped = view.reading.skipped();
    let skipped = (skipped > 0).then(|| {
        let count = [("count", skipped.into())];
        note("logs-skipped", i18n::text_with("settings-logs-skipped", count).into())
    });
    let said = view.said.as_ref().map(|said| match said {
        Ok(said) => note("logs-said", said.clone()),
        Err(why) => note("logs-said", why.clone()).text_color(rgb(RED_400)),
    });
    held.children(skipped).children(said)
}

/// What is said in the small text, to a screen reader too.
fn note(id: &'static str, says: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(|| id.into())
        .role(Role::Status)
        .aria_label(says.clone())
        .min_w_0()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(says)
}

/// A square button with an icon alone, which does `press`; `name` is the text that names it.
fn tool(
    id: &'static str,
    glyph: &'static str,
    name: &'static str,
    usable: bool,
    settings: &Settings,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> AnyElement {
    let name = SharedString::from(i18n::text(name));
    let rest: Hsla = alpha(HIGHLIGHT(), 0).into();
    let button = div()
        .id(id)
        .debug_selector(|| id.into())
        .role(Role::Button)
        .aria_label(name.clone())
        .size(px(36.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .when_else(usable, |b| b.cursor_pointer(), |b| b.opacity(0.5))
        .tooltip(tooltip::text(name))
        .child(icon(glyph, 16., MUTED_FG()))
        .hover_colors(HoverColors::default().bg(rest, if usable { HIGHLIGHT().into() } else { rest }));
    pressable(
        button,
        &settings.stops.get(id, cx),
        BUTTON_KEYS,
        usable.then(|| act(cx, move |root, _, cx| press(root, cx))),
    )
}

/// A field that picks one of `options` by `pick`, which a screen reader is told the text `name` of.
fn field_of(
    id: &'static str,
    name: &'static str,
    options: Vec<SharedString>,
    selected: Option<usize>,
    settings: &Settings,
    cx: &Context<Root>,
    pick: impl Fn(&mut Root, usize, &mut Context<Root>) + 'static,
) -> Stateful<Div> {
    let value = selected.and_then(|i| options.get(i)).cloned().unwrap_or_default();
    let options = options.into_iter().map(SelectOption::new).collect();
    let pick = cx.listener(move |root, &i: &usize, _, cx| pick(root, i, cx));
    let pick: OnPick = Rc::new(move |i, window, cx| pick(&i, window, cx));
    let stop = settings.stops.stop(id, cx);
    stop.drawn(div().id(SharedString::from(format!("{id}-place"))))
        .role(Role::ComboBox)
        .aria_label(SharedString::from(i18n::text(name)))
        .aria_value(value)
        .child(select(id, stop.focus.clone(), options, selected, Some(pick)))
}

/// The field that picks whose log is shown; none while none is known.
fn source_field(view: &LogsView, live: &Live, settings: &Settings, cx: &Context<Root>) -> Option<Stateful<Div>> {
    let sources = view.sources(live);
    if sources.is_empty() {
        return None;
    }
    let selected = (sources.iter()).position(|source| Some(&source.part) == view.part.as_ref());
    let names = sources.iter().map(|source| source.name.clone().into()).collect();
    let parts: Vec<Part> = sources.into_iter().map(|source| source.part).collect();
    Some(field_of(
        SOURCE,
        "settings-logs-source",
        names,
        selected,
        settings,
        cx,
        move |root, i, cx| {
            if let Some(part) = parts.get(i) {
                root.read_log_of(part.clone(), cx);
            }
        },
    ))
}

/// The fields that pick the day the lines are from, and the day they are to, each in it.
fn day_fields(view: &LogsView, settings: &Settings, cx: &Context<Root>) -> [Stateful<Div>; 2] {
    let days: Rc<[i64]> = days(now_ms() as i64, view.clock).into();
    let options = |all: &str, each: &str| -> Vec<SharedString> {
        let each = days.iter().enumerate().map(|(before, &day)| {
            let day = match before {
                0 => i18n::text("time-today").into_owned(),
                1 => i18n::text("time-yesterday").into_owned(),
                _ => {
                    let (_, month, day) = civil_from_days(day);
                    dates::month_day(month, day)
                }
            };
            i18n::text_with(each, [("day", day.into())]).into()
        });
        std::iter::once(i18n::text(all).into()).chain(each).collect()
    };
    let at = |picked: Option<i64>| picked.map_or(Some(0), |day| Some(days.iter().position(|d| *d == day)? + 1));
    fn day(days: &[i64], i: usize) -> Option<i64> {
        days.get(i.checked_sub(1)?).copied()
    }
    let (from, to) = (days.clone(), days.clone());
    [
        field_of(
            SINCE,
            "settings-logs-since",
            options("settings-logs-since-all", "settings-logs-since-day"),
            at(view.filters.since()),
            settings,
            cx,
            move |root, i, cx| root.filter_logs(|filters| filters.set_since(day(&from, i)), cx),
        ),
        field_of(
            UNTIL,
            "settings-logs-until",
            options("settings-logs-until-all", "settings-logs-until-day"),
            at(view.filters.until()),
            settings,
            cx,
            move |root, i, cx| root.filter_logs(|filters| filters.set_until(day(&to, i)), cx),
        ),
    ]
}

struct Scrolled {
    list: ListState,
    guessed: Rc<Cell<Option<Pixels>>>,
}

impl ListScroll for Scrolled {
    /// Asked for once the list is laid out. It knows how high those lines are that it has laid out in the width it has,
    /// and takes the others to have no height: they are given that of a line that is not wrapped.
    fn height(&self) -> f32 {
        let shown = self.list.viewport_bounds().size;
        if self.guessed.replace(Some(shown.width)) != Some(shown.width) {
            // It changes the list itself, of which this is another hold.
            let _ = self.list.clone().with_uniform_item_height(px(LINE + 2. * ROOM));
        }
        f32::from(self.list.max_offset_for_scrollbar().y + shown.height)
    }

    fn scrolled(&self) -> f32 {
        -f32::from(self.list.scroll_px_offset_for_scrollbar().y)
    }

    fn scroll_to(&self, to: f32) {
        self.list.set_offset_from_scrollbar(point(px(0.), px(-to)));
    }
}

/// The line `i` of those read, or what is after them, which asks for older ones as it comes near.
fn row(logs: &Entity<LogsView>, root: &WeakEntity<Root>, i: usize, inset: Pixels, cx: &mut App) -> AnyElement {
    let view = logs.read(cx);
    if i < view.reading.lines().len() {
        return line(view, i, inset);
    }
    if *view.reading.at() == At::More {
        let root = root.clone();
        cx.defer(move |cx| {
            root.update(cx, |root, cx| root.read_more_logs(cx)).ok();
        });
    }
    root.update(cx, |root, cx| foot(root, inset, cx))
        .unwrap_or_else(|_| Empty.into_any_element())
}

/// A line as the command prints it, its level in the color of one that matters.
fn line(view: &LogsView, i: usize, inset: Pixels) -> AnyElement {
    let line = &view.reading.lines()[i];
    let (text, level) = written(line, view.clock);
    let text = SharedString::from(text);
    let key = SharedString::from(format!("logs-line-{i}"));
    let drawn = mono_text(text.clone());
    let drawn = match line.level {
        LogLevel::Error => drawn.colored(at_level(level, rgb(RED_400).into())),
        LogLevel::Warn => drawn.colored(at_level(level, rgb(AMBER_400).into())),
        LogLevel::Info | LogLevel::Debug => drawn,
    };
    let mark = Mark::new(
        key.clone(),
        text.clone(),
        Path::new(key.clone(), Kind::Block),
        Copied::Drawn,
    );
    div()
        .id(key.clone())
        .debug_selector(move || key.to_string())
        .role(Role::ListItem)
        .aria_label(text)
        .w_full()
        .px(inset)
        .py(px(ROOM))
        .when(i == 0, |b| b.pt_2())
        .font_family(MONO)
        .text_size(px(12.))
        .line_height(px(LINE))
        .child(reading::left_to_right(view.picks.piece(drawn, mark)))
        .into_any_element()
}

/// The part `level` of the first line of a text in `color`.
fn at_level(level: Range<usize>, color: Hsla) -> LineColors {
    Rc::new(move |line| {
        if line == 0 {
            vec![(level.clone(), color)]
        } else {
            Vec::new()
        }
    })
}

/// What is said after the lines, and what goes on from there.
fn foot(root: &Root, inset: Pixels, cx: &Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let view = root.logs.read(cx);
    let (says, on) = view.says(live);
    let on = on.map(|label| {
        let label = SharedString::from(i18n::text(label));
        let rest: Hsla = alpha(HIGHLIGHT(), 0).into();
        pressable(
            div()
                .id("logs-on")
                .debug_selector(|| "logs-on".into())
                .role(Role::Button)
                .aria_label(label.clone())
                .flex_none()
                .h(px(32.))
                .px_3()
                .flex()
                .items_center()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border_hover())
                .cursor_pointer()
                .tw_text_xs()
                .text_color(FOREGROUND())
                .child(label)
                .hover_colors(HoverColors::default().bg(rest, HIGHLIGHT())),
            &root.settings_page(cx).stops.get("logs-on", cx),
            BUTTON_KEYS,
            Some(act(cx, |root, _, cx| root.read_more_logs(cx))),
        )
    });
    let machine = i18n::text("setup-relay");
    let command = (view.by_command(live))
        .map(|command| trial::at_terminal(&machine, &[&command]).debug_selector(|| "logs-command".into()));
    div()
        .w_full()
        .px(inset)
        .py_3()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(note("logs-state", says.into()))
                .children(on),
        )
        .children(command)
        .into_any_element()
}

/// Of [`Root`], as it is made.
pub(in crate::ui) fn view(cx: &mut Context<Root>) -> Entity<LogsView> {
    let search = cx.new(|cx| {
        TextInput::new(false, "", Placeholder::Text("settings-logs-search"), cx)
            .search()
            .pass_tab()
            .max_chars(MOST_WORDS)
    });
    cx.subscribe(&search, |root, _, event, cx| match event {
        InputEvent::Edited => {
            let typing = cx.spawn(async move |root, cx| {
                cx.background_executor().timer(TYPED).await;
                root.update(cx, |root, cx| root.look_in_logs(cx)).ok();
            });
            root.logs.update(cx, |view, _| view.typing = Some(typing));
        }
        InputEvent::Submit => root.look_in_logs(cx),
        _ => {}
    })
    .detach();
    let root = cx.weak_entity();
    cx.new(|_| LogsView::new(root, search))
}

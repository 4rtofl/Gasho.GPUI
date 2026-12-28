// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home screen as gasho-web's `views/home.tsx` draws it: a bento grid of tiles. The sessions by state and the
//! instructions sent lately as number tiles, the sessions as the largest tile, the notifications beside it, the tokens
//! used (the last 24 hours, by kind, and a year of days as a heatmap), then the latest operations, the working servers
//! and their memory. As many columns as the home's width holds, from two to five.

use crate::ui::theme::{NEUTRAL_50, NEUTRAL_100, NEUTRAL_700, Tint};
use crate::ui::theme::{RED_400, Shade, overlay, rgb, shadow};
use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use egpui::notification_stack::{NotificationItem, NotificationKind, StackLayout};
use egpui::{NotificationFocus, NotificationStack};
use gasho_gpui::bulk_update::daemon_update_to;
use gasho_gpui::config;
use gasho_gpui::dashboard::{
    self, MemoryLevel, OperationRow, SCREEN_OPERATIONS_ICON, StatusSummary, TokenTrend, Trend, compact, home_order,
    memory_meter, operation_icon, operation_text, recent_operations, sent_trend, session_label, share, summary_of,
    token_day_of, token_trend_of, usage_total,
};
use gasho_gpui::i18n::{self, Language};
use gasho_gpui::local_time;
use gasho_gpui::motion::Tween;
use gasho_gpui::notify;
use gasho_gpui::plugin::TileSize as Size;
use gasho_gpui::reply_turns::{cvp_model_label, cvp_tip, model_cvp, session_cvp};
use gasho_gpui::state::{
    GashoNotification, MachineHookEvent, MachineInfo, MachineList, Machines, SessionInfo, TokenDay,
};
use gasho_gpui::usage::relative_time;
use gasho_gpui::worktree::basename;
use gpui::{
    AnyElement, App, Context, CursorStyle, FocusHandle, Font, FontWeight, Hsla, Keystroke, MouseButton, MouseDownEvent,
    Pixels, Point, Rgba, SharedString, TextRun, Window, div, prelude::*, px, relative,
};
use web_time::{SystemTime, UNIX_EPOCH};

use super::anim::{self, GroupHoverExt, HoverColorsExt, Slots, TransitionExt, Transitioned, mix_oklab};
use super::badge;
use super::focus_ring::{self, FocusRingExt};
use super::heatmap::activity_heatmap;
use super::icons::icon;
use super::info_tip::{InfoTip, info_tip_at};
use super::pages;
use super::screens::{self, SenjuOps};
use super::scrollbar::ScrollbarsExt;
use super::sortable::{Mode, Sorter};
use super::stat_card::{self, CHART_AMBER, CHART_BLUE, CHART_RED, CardTrend, StatCard, stat_card, tile_surface};
use super::tab_stops;
use super::theme::{
    AMBER, AMBER_300, AMBER_400, BACKGROUND, EMERALD, FOREGROUND, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_400, PRIMARY,
    PRIMARY_FG, RADIUS_2XL, RADIUS_LG, RADIUS_XL, RING, SURFACE, TwShadow, TwText, VIOLET, VIOLET_200, alpha,
    with_ring,
};
use super::theme::{CYAN, CYAN_200, NEUTRAL_200, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800};
use super::tooltip;
use super::{LaunchPlacement, Live, Root, Route, Screen, ScrollFocus, launcher, window_controls};

/// The meters of the number tiles: the state's share of the sessions, in the colors of its dot elsewhere.
const METER_AMBER: Shade = CHART_AMBER;
const METER_EMERALD: Shade = Shade::new(0x10b981, 0x059669);
/// A meter's fill as its share changes (`transition-[width] duration-500`, `stat-card.tsx`, `memory-meters.tsx`).
const METER: Tween = Tween::TRANSITION.lasting(500);
const GAP: f32 = 16.;
/// The home's content is at most this wide (`max-w-7xl`), with [`pages::padding`] round it.
const MAX_WIDTH: f32 = 1280.;
/// Sessions shown before "すべて表示".
const SESSIONS_SHOWN: usize = 9;
const OPERATIONS_SHOWN: usize = 6;
/// The most an open row of screen operations lists before it scrolls (`max-h-72`).
const SCREEN_CALLS_HEIGHT: f32 = 288.;

/// The kinds of tokens, by the ids of their names, in the order and colors of gasho-web's validated palette.
const TOKEN_KINDS: [(&str, u32); 4] = [
    ("home-tokens-input", 0x3987e5),
    ("home-tokens-output", 0xd95926),
    ("home-tokens-cache-write", 0x199e70),
    ("home-tokens-cache-read", 0xc98500),
];

pub(super) const TILE_IDS: [&str; 12] = [
    "busy",
    "waiting",
    "idle",
    "sent",
    "sessions",
    "notifications",
    "tokens",
    "token-breakdown",
    HEATMAP,
    "operations",
    "machines",
    "memory",
];

pub(super) const HEATMAP: &str = "token-heatmap";
/// What the heatmap shows, rather than what kind of chart it is.
const HEATMAP_TITLE: &str = "home-heatmap";
const BREAKDOWN_TITLE: &str = "home-breakdown";
/// The widest the bubble of a tile's 「i」 is.
const TIP_WIDTH: f32 = 250.;

/// The tiles that take the focus themselves, before the handle they are moved by: the number tiles with a trend, and
/// the heatmap.
const FOCUSED_TILES: [&str; 3] = ["sent", "tokens", HEATMAP];

/// The states of the sessions a number tile each counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Busy,
    Waiting,
    Idle,
}

impl State {
    /// Its tile, out of `online` sessions: the number of those waiting asks for attention.
    fn card(self, count: &dashboard::StateCount, online: usize) -> StatCard {
        let (id, label, icon, meter) = match self {
            Self::Busy => ("busy", "home-busy", "zap", METER_AMBER),
            Self::Waiting => ("waiting", "home-waiting", "hand", METER_AMBER),
            Self::Idle => ("idle", "home-idle", "moon", METER_EMERALD),
        };
        StatCard {
            id,
            label: i18n::text(label).into(),
            icon,
            value: count.count as u64,
            format: stat_card::tenths,
            value_color: (self == Self::Waiting && count.count > 0).then_some(AMBER_400),
            period: count.names.clone().into(),
            meter: Some((online, meter)),
            trend: None,
        }
    }
}

pub(super) struct TileOrder {
    /// The tiles there are, in their first order: [`TILE_IDS`], with those of plugins among them.
    pub(super) defaults: Vec<&'static str>,
    /// The order saved, in which one that is no tile now keeps its place.
    pub(super) saved: Vec<String>,
    pub(super) ids: Vec<&'static str>,
    pub(super) focus: HashMap<&'static str, ScrollFocus>,
    /// Of the tiles of [`FOCUSED_TILES`].
    cards: HashMap<&'static str, ScrollFocus>,
    reset: ScrollFocus,
    follow: Cell<Option<&'static str>>,
    /// The tiles dragged by their handles (gasho-web's `useSortable` in "grid" mode).
    sort: Sorter<()>,
    /// Here, as the home's one part of `Root`.
    totals: RefCell<Totals>,
    /// The buttons in the header and the tiles that Tab reaches (gasho-web's `<button>`s), as last drawn.
    buttons: RefCell<Buttons>,
    /// 「すべて表示（N）」 was pressed in the sessions' tile: every card is shown, until 「少なく表示」.
    all_sessions: bool,
    /// The rows of screen operations opened in the operations' tile, by [`screen_row_key`].
    screen_open: HashSet<String>,
}

/// The buttons of the home Tab reaches, as drawn: each keeps its focus by its key while it is drawn frame after frame.
#[derive(Default)]
struct Buttons {
    /// Of those drawn last, by their keys.
    focus: HashMap<String, ScrollFocus>,
    /// Of those drawn before, kept for those drawn again.
    before: HashMap<String, ScrollFocus>,
    /// In the order Tab reaches them, by the tile they are in ([`HEADER`] for those above the tiles).
    order: HashMap<&'static str, Vec<ScrollFocus>>,
}

/// Where the buttons above the tiles are kept in [`Buttons::order`].
const HEADER: &str = "";

impl Buttons {
    /// Starts drawing them again: what is not drawn again is forgotten.
    fn redraw(&mut self) {
        self.before = std::mem::take(&mut self.focus);
        self.order.clear();
    }

    /// The focus of the button `key` in `tile`, which Tab reaches after the ones drawn before it in `tile`.
    fn button(&mut self, tile: &'static str, key: String, cx: &App) -> ScrollFocus {
        let focus = self
            .before
            .remove(&key)
            .or_else(|| self.focus.get(&key).cloned())
            .unwrap_or_else(|| ScrollFocus::new(cx.focus_handle()));
        self.focus.insert(key, focus.clone());
        self.order.entry(tile).or_default().push(focus.clone());
        focus
    }

    fn of(&self, tile: &'static str) -> &[ScrollFocus] {
        self.order.get(tile).map_or(&[], Vec::as_slice)
    }
}

/// A button Tab reaches (gasho-web's `<button>`): it takes the focus, shows Chromium's ring while the keyboard brought
/// it there, and is pressed by Enter and Space as by a click.
fn focusable_button<E, F>(b: E, focus: &ScrollFocus, press: F, cx: &Context<Root>) -> impl IntoElement + use<E, F>
where
    E: StatefulInteractiveElement + Styled + IntoElement + 'static,
    F: Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
{
    let press = Rc::new(press);
    let key_press = press.clone();
    b.track_focus(&focus.handle)
        .track_scroll(&focus.layout)
        .on_click(cx.listener(move |this, _, window, cx| press(this, window, cx)))
        .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
            if !event.keystroke.modifiers.modified() && matches!(event.keystroke.key.as_str(), "enter" | "space") {
                key_press(this, window, cx);
                cx.stop_propagation();
            }
        }))
        .focus_ring(Some(&focus.handle))
        .button_outline()
}

impl TileOrder {
    pub(super) fn new(saved: &[String], cx: &App) -> Self {
        let focus = || ScrollFocus::new(cx.focus_handle());
        let saved = super::trial::saved_tiles(saved);
        Self {
            defaults: TILE_IDS.to_vec(),
            ids: arrange_tiles(&TILE_IDS, &saved),
            saved,
            focus: TILE_IDS.iter().map(|&id| (id, focus())).collect(),
            cards: FOCUSED_TILES.iter().map(|&id| (id, focus())).collect(),
            reset: focus(),
            follow: Cell::new(None),
            sort: Sorter::new(Mode::Grid),
            totals: RefCell::default(),
            buttons: RefCell::default(),
            all_sessions: false,
            screen_open: HashSet::new(),
        }
    }

    /// Whether one of the home's controls has the focus: its button putting the tiles back, a tile or its handle.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.reset.handle.is_focused(window)
            || self
                .focus
                .values()
                .chain(self.cards.values())
                .chain(self.buttons.borrow().focus.values())
                .any(|focus| focus.handle.is_focused(window))
    }
}

const HOUR: f64 = 3_600_000.;

/// What the tiles count, worked out again only once what it is counted from has changed or the time has come for it
/// to read otherwise.
#[derive(Default)]
struct Totals {
    sessions: Sessions,
    /// By the version of the list and the hour.
    tokens: Option<(u64, f64, Rc<TokenTrend>)>,
    /// The times of the instructions sent, their trend and when it may first read otherwise.
    sent: Option<(Vec<f64>, f64, Rc<Trend>)>,
}

/// The sessions shown of a version of the list of working servers, as where each is in it, and how many are in each
/// state.
#[derive(Default)]
struct Sessions {
    version: u64,
    /// The language the summary is in: none until it is first made.
    language: Option<&'static Language>,
    places: Rc<Vec<(usize, usize)>>,
    summary: Rc<StatusSummary>,
}

impl Totals {
    fn sessions<'a>(
        &mut self,
        machines: &'a MachineList,
    ) -> (
        impl ExactSizeIterator<Item = (&'a MachineInfo, &'a SessionInfo)> + Clone + use<'a>,
        Rc<StatusSummary>,
    ) {
        let at = move |&(m, s): &(usize, usize)| (&machines[m], &machines[m].sessions[s]);
        let cached = &mut self.sessions;
        let language = Some(i18n::in_use());
        if cached.version != machines.version() || cached.language != language {
            cached.version = machines.version();
            cached.language = language;
            cached.places = Rc::new(home_order(machines));
            cached.summary = Rc::new(summary_of(cached.places.iter().map(at)));
        }
        let places = cached.places.clone();
        ((0..places.len()).map(move |i| at(&places[i])), cached.summary.clone())
    }

    /// [`token_trend_of`] of `rows`, the sessions shown of the list's `version`.
    fn tokens<'a>(
        &mut self,
        version: u64,
        rows: impl Iterator<Item = (&'a MachineInfo, &'a SessionInfo)>,
        now: f64,
    ) -> Rc<TokenTrend> {
        let hour = (now / HOUR).floor();
        if let Some((known, at, trend)) = &self.tokens
            && *known == version
            && *at == hour
        {
            return trend.clone();
        }
        let trend = Rc::new(token_trend_of(rows, now));
        self.tokens = Some((version, hour, trend.clone()));
        trend
    }

    /// [`sent_trend`] of the instructions sent.
    fn sent(&mut self, machines: &Machines, now: f64) -> Rc<Trend> {
        // An older gasho-hub tells no times: they are read from the operations, each time they are drawn as before.
        let Some(sent) = machines.sent.as_deref() else {
            return Rc::new(sent_trend(&machines.operations, None, now));
        };
        if let Some((known, changes, trend)) = &self.sent
            && known[..] == *sent
            && now < *changes
        {
            return trend.clone();
        }
        let trend = Rc::new(sent_trend(&machines.operations, Some(sent), now));
        self.sent = Some((sent.to_vec(), sent_trend_changes(sent, now), trend.clone()));
        trend
    }
}

/// When [`sent_trend`] of the times `sent` may first read otherwise after `now`: as a time is reached, passes into the
/// 2-hour step before or into the 24 hours before the last 24, or leaves them. The 24 hours before become known as the
/// oldest time leaves them, so that is no moment of its own.
fn sent_trend_changes(sent: &[f64], now: f64) -> f64 {
    const STEP: f64 = 2. * HOUR;
    let start = now - 24. * HOUR;
    let mut changes = f64::INFINITY;
    for &at in sent {
        let into = at - start;
        let change = if at >= now {
            at
        } else if into >= 0. {
            at + 24. * HOUR - (into / STEP).floor() * STEP
        } else if into >= -24. * HOUR {
            at + 48. * HOUR
        } else {
            continue;
        };
        changes = changes.min(change);
    }
    changes
}

pub(super) fn arrange_tiles<'a>(defaults: &[&'a str], saved: &[String]) -> Vec<&'a str> {
    let mut order = Vec::with_capacity(defaults.len());
    for id in saved {
        if let Some(&id) = defaults.iter().find(|&&known| known == id)
            && !order.contains(&id)
        {
            order.push(id);
        }
    }
    // A new tile follows its default predecessor even if that predecessor has been moved.
    for (index, &id) in defaults.iter().enumerate() {
        if !order.contains(&id) {
            let to = index.checked_sub(1).map_or(0, |previous| {
                order.iter().position(|&id| id == defaults[previous]).unwrap() + 1
            });
            order.insert(to, id);
        }
    }
    order
}

/// The hour of the day of `at`, `offset` seconds east of UTC (`getHours`).
fn local_hour(at: f64, offset: i64) -> i64 {
    ((at / 60_000.).floor() as i64 + offset.div_euclid(60)).rem_euclid(24 * 60) / 60
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0., |d| d.as_millis() as f64)
}

/// The home's content width when the right of the window is `main` wide, in a window `narrow` or not.
pub fn content_width(main: f32, narrow: bool) -> f32 {
    main.min(MAX_WIDTH) - 2. * pages::padding(narrow)
}

/// The columns of the grid: as many as hold 210 each with the gaps between them, two at the least.
fn columns(width: f32) -> u16 {
    match width {
        w if w < 662. => 2,
        w if w < 888. => 3,
        w if w < 1114. => 4,
        _ => 5,
    }
}

/// The columns a tile takes, by its size.
fn span(size: Size, columns: u16) -> u16 {
    match (size, columns) {
        (Size::Stat, _) => 1,
        (Size::Small, 2) => 2,
        (Size::Small, _) => 1,
        (Size::Medium, _) => 2,
        (Size::Large, 2 | 3) => 2,
        (Size::Large, c) => c - 1,
    }
}

/// `text` with each run of white space, line breaks too, as one space (`white-space: normal`).
fn collapse_spaces(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn render_home(
    live: &Live,
    root: &Root,
    main_width: f32,
    window: &mut Window,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machines = &live.machines.list;
    let now = now();
    let narrow = root.sidebar.narrow;
    let width = content_width(main_width, narrow);
    let columns = columns(width);
    let column_width = (width - GAP * (columns - 1) as f32) / columns as f32;
    let tile_width = |size: Size| {
        let n = span(size, columns) as f32;
        column_width * n + GAP * (n - 1.)
    };
    let tile_inner = |size: Size| tile_width(size) - 32.;
    let totals = &mut *root.home_tiles.totals.borrow_mut();
    let (rows, summary) = totals.sessions(machines);
    let sent = totals.sent(&live.machines, now);
    let tokens = totals.tokens(machines.version(), rows.clone(), now);
    let unread = unread_notifications(live);
    let launch = live.launcher_at(LaunchPlacement::Home);
    let buttons = &root.home_tiles.buttons;
    buttons.borrow_mut().redraw();

    let header = window_controls::vacant()
        .debug_selector(|| "home-header".into())
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .tw_text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::text("home-title")),
                )
                .child(
                    div()
                        .tw_text_sm()
                        .text_color(MUTED_FG())
                        // Not known, and its line kept.
                        .when(live.list_unknown(), |b| b.invisible())
                        .child(i18n::dotted([
                            i18n::text_with("home-server-count", [("count", i18n::plain(machines.len()))]),
                            i18n::text_with("home-session-count", [("count", i18n::plain(rows.len()))]),
                        ])),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .when(root.home_tiles.ids != root.home_tiles.defaults, |b| {
                    b.child(focusable_button(
                        div()
                            .id("home-reset-order")
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .rounded(px(RADIUS_LG))
                            .px(px(10.))
                            .py(px(6.))
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .cursor_pointer()
                            .hover_group("home-reset-order")
                            .hover_now(|b| b.text_color(FOREGROUND()))
                            .child(
                                icon("rotate-ccw", 16., MUTED_FG())
                                    .group_hover_now("home-reset-order", |s| s.text_color(FOREGROUND())),
                            )
                            .child(i18n::text("home-reset-order"))
                            .tooltip(tooltip::text(i18n::text("home-reset-order-tip"))),
                        &root.home_tiles.reset,
                        |this, window, cx| this.reset_home_tiles(window, cx),
                        cx,
                    ))
                })
                .when(launch.is_none(), |b| {
                    let focus = buttons.borrow_mut().button(HEADER, "launch".into(), cx);
                    b.child(focusable_button(
                        div()
                            .id("home-launch")
                            .debug_selector(|| "home-launch".into())
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px_3()
                            .py(px(6.))
                            .rounded(px(RADIUS_LG))
                            .bg(PRIMARY())
                            .text_color(PRIMARY_FG())
                            .tw_text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .child(icon("plus", 16., PRIMARY_FG()))
                            .child(i18n::text("home-new-session")),
                        &focus,
                        |this, _, cx| this.new_session(LaunchPlacement::Home, cx),
                        cx,
                    ))
                }),
        );

    let wide = super::touch::room(window).width >= px(stat_card::NARROW);
    let reduced = anim::motion_reduced(cx);
    let stat =
        |state: State, count: &dashboard::StateCount| stat_card(state.card(count, summary.online), wide, reduced);
    let offset = local_time::offset_seconds((now / 1000.) as i64);
    let keyed = root.keyed_tiles(window, cx);
    let card_trend = |id: &'static str, steps: Vec<u64>, labels: Vec<String>, previous: Option<u64>| CardTrend {
        steps,
        labels,
        previous,
        previous_label: i18n::text("home-day-before").into(),
        focus: root.home_tiles.cards[id].clone(),
        keyed: keyed.contains(&id),
    };
    // Each 2 hours of the last 24, to the minute; of the tokens', from the hour 23 hours before this one.
    let sent_from = now - 24. * HOUR;
    let sent_labels = (0..sent.steps.len())
        .map(|i| {
            let at = |i: usize| local_time::clock_time(sent_from + i as f64 * 2. * HOUR, offset);
            i18n::text_with("home-time-range", [("from", at(i).into()), ("to", at(i + 1).into())])
        })
        .collect();
    let tokens_from = (now / HOUR).floor() * HOUR - 23. * HOUR;
    let token_labels = (0..tokens.steps.len())
        .map(|i| {
            let at = |i: usize| local_hour(tokens_from + i as f64 * 2. * HOUR, offset);
            i18n::text_with(
                "home-hour-range",
                [("from", i18n::plain(at(i))), ("to", i18n::plain(at(i + 1)))],
            )
        })
        .collect();
    // Each tile's size, whether it is as high as its content rather than its row (gasho-web's `fit`), its id and itself.
    let mut tiles: Vec<(Size, bool, &'static str, AnyElement)> = vec![
        (Size::Stat, false, "busy", stat(State::Busy, &summary.busy)),
        (Size::Stat, false, "waiting", stat(State::Waiting, &summary.waiting)),
        (Size::Stat, false, "idle", stat(State::Idle, &summary.idle)),
        (
            Size::Stat,
            false,
            "sent",
            stat_card(
                StatCard {
                    id: "sent",
                    label: i18n::text("home-sent").into(),
                    icon: "send",
                    value: sent.total,
                    format: stat_card::tenths,
                    value_color: None,
                    period: i18n::text("home-last-day").into(),
                    meter: None,
                    trend: Some(card_trend("sent", sent.steps.clone(), sent_labels, sent.previous)),
                },
                wide,
                reduced,
            ),
        ),
    ];
    tiles.push((
        Size::Large,
        false,
        "sessions",
        tile(Some(("layers", "home-sessions")))
            .child(render_sessions(
                rows,
                now,
                tile_inner(Size::Large),
                live,
                &root.parts.root_motion,
                root.home_tiles.all_sessions,
                gasho_gpui::trial::PROMPT_TOOLS,
                gasho_gpui::trial::CVP_MODEL_LABEL,
                gasho_gpui::trial::SENJU.then_some(&live.senju),
                buttons,
                cx,
            ))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        true,
        "notifications",
        // The cards have padding of their own: the tile's is less, so that their titles have room (`px-2 pb-2`).
        tile(None)
            .px_2()
            .pb_2()
            .child(render_notifications(
                &unread,
                &root.notifications,
                now,
                tile_width(Size::Small) - 16.,
                window,
                cx,
            ))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        false,
        "tokens",
        stat_card(
            StatCard {
                id: "tokens",
                label: i18n::text("home-tokens").into(),
                icon: "cpu",
                value: tokens.total,
                format: stat_card::tokens,
                value_color: None,
                period: dashboard::tokens_period(machines).into(),
                meter: None,
                trend: Some(card_trend(
                    "tokens",
                    tokens.steps.clone(),
                    token_labels,
                    tokens.previous,
                )),
            },
            wide,
            reduced,
        ),
    ));
    // What the numbers of the tile `id` are, beside its title while it has any.
    let tip = |id: &'static str, title: &str, says: Cow<'static, str>| {
        let focus = buttons.borrow_mut().button(id, format!("info-tip-{id}"), cx);
        info_tip_at(id, &i18n::text(title), says, Some(&focus), cx).max_width(TIP_WIDTH)
    };
    let breakdown_tip = (tokens.total > 0).then(|| {
        tip(
            "token-breakdown",
            BREAKDOWN_TITLE,
            i18n::text("home-tokens-cache-read-note"),
        )
    });
    let used = (live.machines.token_days.iter())
        .flat_map(|machines| machines.values())
        .any(|days| days.iter().any(|day| day.1 > 0));
    let heatmap_tip = used.then(|| tip(HEATMAP, HEATMAP_TITLE, dashboard::heatmap_note(&live.machines.list)));
    tiles.push((
        Size::Medium,
        false,
        "token-breakdown",
        tipped_tile(("cpu", BREAKDOWN_TITLE), breakdown_tip)
            .child(render_breakdown(&tokens, tile_inner(Size::Medium)))
            .into_any_element(),
    ));
    tiles.push((
        Size::Large,
        false,
        HEATMAP,
        tipped_tile(("calendar-days", HEATMAP_TITLE), heatmap_tip)
            .debug_selector(|| format!("home-titled-{}", i18n::text(HEATMAP_TITLE)))
            .child(render_heatmap(live, now, |days, end| {
                activity_heatmap(days, end, root.home_tiles.cards[HEATMAP].clone(), reduced)
            }))
            .into_any_element(),
    ));
    tiles.push((
        Size::Medium,
        false,
        "operations",
        tile(Some(("circle-dot", "home-operations")))
            .child(render_operations(live, &root.home_tiles.screen_open, now, buttons, cx))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        false,
        "machines",
        tile(Some(("server", "home-machines")))
            .child(render_machines(live, now))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        false,
        "memory",
        tile(Some(("memory-stick", "home-memory")))
            .child(render_memory(live))
            .into_any_element(),
    ));
    let of_plugins = super::trial::plugin_tiles(live, &root.home_tiles, cx);
    tiles.extend((of_plugins.into_iter()).map(|(size, id, tile)| (size, false, id, tile)));

    // While a tile is dragged, in the order it would be dropped in (gasho-web's `preview`).
    let sort = &root.home_tiles.sort;
    sort.scroll_in(&root.home_scroll);
    let shown = match sort.order(&()) {
        Some(order) => arrange_tiles(&root.home_tiles.defaults, order),
        None => root.home_tiles.ids.clone(),
    };
    tiles.sort_by_key(|(_, _, id, _)| shown.iter().position(|other| other == id));
    let generation = {
        let mut hasher = DefaultHasher::new();
        shown.hash(&mut hasher);
        hasher.finish()
    };
    let grid = div()
        .when_some(root.home_tiles.follow.take(), |grid, id| {
            let focus = root.home_tiles.focus[id].clone();
            let scroll = root.home_scroll.clone();
            grid.on_children_prepainted(move |_, window, _| {
                let (focus, scroll) = (focus.clone(), scroll.clone());
                window.on_next_frame(move |window, cx| {
                    if focus.handle.is_focused(window) {
                        let before = scroll.offset();
                        focus.focus(None, &scroll, window, cx);
                        if scroll.offset() != before {
                            window.refresh();
                        }
                    }
                });
            })
        })
        .grid()
        .grid_cols(columns)
        .gap(px(GAP))
        .children(tiles.into_iter().map(|(size, fit, id, content)| {
            let focus = &root.home_tiles.focus[id];
            let lifted = sort.lifted(&(), id);
            let shown = lifted || focus_ring::focus_visible(&focus.handle, window, cx);
            let grip = div()
                .id("move")
                .track_focus(&focus.handle)
                .track_scroll(&focus.layout)
                .h(px(20.))
                .w(px(40.))
                .pt(px(2.))
                .flex()
                .justify_center()
                .rounded_b(px(RADIUS_LG))
                .cursor(CursorStyle::OpenHand)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        this.press_home_tile(id, event.position);
                        cx.notify();
                    }),
                )
                .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                    this.home_tile_key(id, &event.keystroke, cx);
                }))
                .tooltip(tooltip::text(i18n::text("home-tile-move")))
                // `dark:hover:bg-white/[0.06] dark:hover:text-neutral-200`, over `transition-[color,background-color]`.
                .hover_along(|grip, along| {
                    let color = mix_oklab(NEUTRAL_500().into(), NEUTRAL_200().into(), along);
                    grip.bg(mix_oklab(overlay(0).into(), overlay(0x0f).into(), along))
                        .child(icon("grip-horizontal", 16., color))
                })
                // `dark:focus-visible:ring-white/40`.
                .focus_ring(Some(&focus.handle))
                .ring_color(overlay(0x66));
            // gasho-web's BentoItem: the tile, which moves while dragged, with its handle at the middle of its top
            // edge, shown while the pointer is over the tile (`group-hover/tile:opacity-100`) and while it is dragged.
            let body = div()
                .id(SharedString::from(format!("home-tile-{id}")))
                .debug_selector(move || format!("home-tile-{id}"))
                .relative()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_2XL))
                // `shadow-2xl ring-1 shadow-black/50 dark:ring-white/20`.
                .when(lifted, |b| {
                    b.shadow(with_ring(
                        TwShadow::Xl2.colored(shadow(alpha(0x000000, 0x80))),
                        1.,
                        overlay(0x33),
                    ))
                })
                .hover_along(move |body, along| {
                    body.child(content).child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .opacity(if shown { 1. } else { along })
                            .child(grip),
                    )
                });
            div()
                .id(id)
                .debug_selector(move || format!("home-slot-{id}"))
                .relative()
                // GPUI shapes truncated text during measurement, so give each tile its track width upfront.
                .w(px(tile_width(size)))
                .flex()
                .flex_col()
                .min_w_0()
                .col_span(span(size, columns))
                .when(columns > 2 && super::trial::tall_home_tile(live, id), |b| b.row_span(2))
                // The notifications' tile shares a row with the sessions' tile, which grows with the sessions
                // (`self-start`).
                .when(fit, |b| b.self_start())
                // Where it will be dropped, which stays as the tile moves (`border-dashed dark:border-white/20`).
                .when(lifted, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "home-tile-place".into())
                            .absolute()
                            .inset_0()
                            .rounded(px(RADIUS_2XL))
                            .border_1()
                            .border_dashed()
                            .border_color(overlay(0x33)),
                    )
                })
                .child(sort.item((), id, generation, body))
        }));
    div()
        .id("home")
        .debug_selector(|| "home".into())
        .size_full()
        .scroll_down()
        .track_scroll(&root.home_scroll)
        .child(
            window_controls::page()
                .debug_selector(|| "home-content".into())
                .w_full()
                .max_w(px(MAX_WIDTH))
                .mx_auto()
                .p(px(pages::padding(narrow)))
                .flex()
                .flex_col()
                .gap_4()
                .child(header)
                .children(launch.map(|launch| {
                    launcher::render_home(
                        live,
                        launch,
                        &root.inputs,
                        Some(&root.dialog_focus),
                        &root.parts.root_motion,
                        root.sidebar.window_width,
                        cx,
                    )
                    .into_any_element()
                }))
                // Kept under a dialog, with its own fields: drawn as it was, reached by nothing.
                .children(live.home_kept.as_ref().filter(|_| launch.is_none()).map(|kept| {
                    let inputs = root.kept_home_inputs();
                    let width = root.sidebar.window_width;
                    launcher::render_home(live, kept, &inputs, None, &root.parts.root_motion, width, cx)
                        .into_any_element()
                }))
                .child(grid),
        )
        .scrollbars()
        .handle(&root.home_scroll)
}

/// A tile under its icon and its title, by the text's id, if it has them.
pub(super) fn tile(title: Option<(&'static str, &'static str)>) -> gpui::Div {
    match title {
        Some(title) => tipped_tile(title, None),
        None => tile_surface().p_4(),
    }
}

/// A tile under its icon and its title, by the text's id, beside which the 「i」 `tip` says more of it.
fn tipped_tile((name, title): (&'static str, &'static str), tip: Option<InfoTip>) -> gpui::Div {
    tile_surface()
        .p_4()
        .child(tile_title(Some(name), i18n::text(title)).children(tip))
}

/// A tile's title, after its icon `name`, if it has one.
pub(super) fn tile_title(name: Option<&'static str>, title: impl Into<SharedString>) -> gpui::Div {
    let title: SharedString = title.into();
    div()
        .mb_3()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_100())
        .children(name.map(|name| icon(name, 16., NEUTRAL_500())))
        .child(title)
}

/// The fill of a meter, `share` of its track, which moves as the share changes.
pub(super) fn meter_fill(id: SharedString, share: f32, color: impl Tint) -> Transitioned<gpui::Div> {
    div()
        .debug_selector(|| id.to_string())
        .h_full()
        .rounded_full()
        .bg(color.tint())
        .with_transition(id, share, METER, |fill, share| fill.w(relative(share)))
}

/// A state as a session card shows it, laid out `over` [`Root`]'s layer: gasho-web's `StatusBadge`, or "オフライン" while
/// the working server is not connected.
fn status_badge(machines: &Machines, machine: &MachineInfo, s: &SessionInfo, over: &Slots) -> AnyElement {
    if !machine.connected {
        return div()
            .flex_none()
            .whitespace_nowrap()
            .child(i18n::text("common-offline"))
            .into_any_element();
    }
    let ping = SharedString::from(format!("home-ping-{}-{}", machine.id, s.session_id));
    badge::status_badge(ping, s, machines.stopped_by_error(machine, s), over)
}

fn chip(label: impl Into<SharedString>, ground: Rgba, color: impl Tint) -> impl IntoElement {
    div()
        .flex_none()
        .whitespace_nowrap()
        .px(px(6.))
        .py(px(2.))
        .rounded(px(6.))
        .bg(ground)
        .text_color(color.tint())
        .child(label.into())
}

fn effort_name(effort: &str) -> Option<&'static str> {
    Some(match effort {
        "low" => "Low",
        "medium" => "Medium",
        "high" => "High",
        "xhigh" => "xHigh",
        "max" => "Max",
        _ => return None,
    })
}

/// What the tile `id` says with nothing to show: that the list could not be read, where that is why, else the text
/// `none`.
fn nothing(live: &Live, id: &'static str, none: &'static str) -> gpui::Div {
    let unknown = live.list_unknown();
    div()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .when(unknown, |b| b.debug_selector(move || format!("home-{id}-unread")))
        .child(i18n::text(if unknown { "app-list-unread" } else { none }))
}

#[allow(clippy::too_many_arguments)]
fn render_sessions<'a>(
    rows: impl ExactSizeIterator<Item = (&'a MachineInfo, &'a SessionInfo)>,
    now: f64,
    width: f32,
    live: &Live,
    over: &Slots,
    all: bool,
    fast: bool,
    cvp: bool,
    grants: Option<&SenjuOps>,
    buttons: &RefCell<Buttons>,
    cx: &Context<Root>,
) -> AnyElement {
    let count = rows.len();
    if count == 0 {
        return div()
            .flex_grow(1.)
            .min_h(px(160.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_dashed()
            .border_color(overlay(0x1a))
            .child(nothing(
                live,
                "sessions",
                if live.machines.received {
                    "home-sessions-none"
                } else {
                    "home-sessions-loading"
                },
            ))
            .child(focusable_button(
                div()
                    .id("home-launch-empty")
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px_3()
                    .py(px(6.))
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(overlay(0x1a))
                    .tw_text_sm()
                    .cursor_pointer()
                    .hover_now(|b| b.border_color(overlay(0x38)))
                    .child(icon("rocket", 16., FOREGROUND()))
                    .child(i18n::text("home-start-session")),
                &buttons.borrow_mut().button("sessions", "launch-empty".into(), cx),
                |this, _, cx| this.new_session(LaunchPlacement::Home, cx),
                cx,
            ))
            .into_any_element();
    }
    let per_row = match width {
        w if w >= 896. => 3,
        w if w >= 512. => 2,
        _ => 1,
    };
    let card_width = (width - 12. * f32::from(per_row - 1)) / f32::from(per_row);
    div()
        .flex()
        .flex_col()
        .child(div().grid().grid_cols(per_row).gap_3().children(
            rows.take(if all { count } else { SESSIONS_SHOWN }).map(|(m, s)| {
                let focus = buttons
                    .borrow_mut()
                    .button("sessions", format!("card-{}-{}", m.id, s.session_id), cx);
                let strip = grants.and_then(|ops| screens::grants_strip(ops, m, s, cx));
                session_card(
                    &live.machines,
                    m,
                    s,
                    now,
                    card_width,
                    over,
                    fast,
                    cvp,
                    strip,
                    &focus,
                    cx,
                )
            }),
        ))
        // `mt-3 text-xs text-muted-foreground hover:text-foreground`.
        .when(count > SESSIONS_SHOWN, |b| {
            let focus = buttons.borrow_mut().button("sessions", "all".into(), cx);
            b.child(
                div().flex().child(focusable_button(
                    div()
                        .id("home-sessions-all")
                        .mt_3()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .cursor_pointer()
                        .hover_now(|b| b.text_color(FOREGROUND()))
                        .child(if all {
                            i18n::text("home-show-less").into()
                        } else {
                            i18n::text_with("home-show-all", [("count", i18n::plain(count))])
                        }),
                    &focus,
                    |this, _, cx| {
                        this.home_tiles.all_sessions = !this.home_tiles.all_sessions;
                        cx.notify();
                    },
                    cx,
                )),
            )
        })
        .into_any_element()
}

/// A session's card, with the Fast chip while the session uses it and `fast` (the trial feature prompt-tools) is
/// enabled, and 「CVP」 after its model (an Opus, a Sonnet or a Mythos) while it runs in the Cyber Verification
/// Program and `cvp` (the trial feature cvp-model-label) is enabled. With `strip` (the session's grants of Senjus'
/// screens, the trial feature senju), the card is a box with the
/// button that opens the session in it and the strip under it, whose buttons cannot be in that button (gasho-web's
/// `SessionCard`).
#[allow(clippy::too_many_arguments)]
fn session_card(
    machines: &Machines,
    machine: &MachineInfo,
    s: &SessionInfo,
    now: f64,
    width: f32,
    over: &Slots,
    fast: bool,
    cvp: bool,
    strip: Option<AnyElement>,
    focus: &ScrollFocus,
    cx: &Context<Root>,
) -> AnyElement {
    let repo = s
        .github
        .as_ref()
        .map_or_else(|| basename(&s.cwd).to_owned(), |g| format!("{}/{}", g.owner, g.name));
    let branch = s.git_branch.clone().filter(|b| !(b == "HEAD" && s.github.is_none()));
    let place = [Some(repo), branch, Some(machine.name.clone())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    let tokens = s.tokens.as_ref().map(usage_total).filter(|t| *t > 0);
    let (machine_id, session_id) = (machine.id.clone(), s.session_id.clone());
    let muted = MUTED_ON_GRAY();
    // `rounded-xl ring-1`, the same whatever the state, which its badge alone says (4rtofl/Gasho.Epic#1753): of the
    // card, or of the box round it and its strip.
    let face = |b: gpui::Stateful<gpui::Div>| {
        b.rounded(px(RADIUS_XL))
            .border_1()
            .bg(overlay(0x08))
            .border_color(overlay(0x0f))
            .hover_now(|b| b.bg(overlay(0x0d)).border_color(overlay(0x1f)))
    };
    let selector = s.session_id.clone();
    let card = div()
        .id(SharedString::from(format!("card-{}-{}", machine.id, s.session_id)))
        .debug_selector(move || format!("home-card-{selector}"))
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(RADIUS_XL))
        // GPUI shapes truncated text during measurement, so give it the track width from the first pass.
        .map(|b| {
            if strip.is_some() {
                b.w_full().flex_1().hover_now(|b| b)
            } else {
                face(b.w(px(width)))
            }
        })
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .tw_text_xs()
                .text_color(muted)
                .child(status_badge(machines, machine, s, over))
                .child(
                    div().flex_none().child(
                        s.last_activity_at
                            .map_or_else(|| "-".to_owned(), |at| relative_time(at, now)),
                    ),
                ),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .child(session_label(s)),
                )
                .child(div().w_full().truncate().tw_text_xs().text_color(muted).child(place)),
        )
        .child(
            div()
                .mt_auto()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .text_size(px(11.))
                .text_color(muted)
                .when_some(s.model.clone(), |b, model| {
                    let model = model.trim_end_matches(" (default)").to_owned();
                    match model_cvp(&model, session_cvp(s, cvp)) {
                        // The words of its tier, or where it was known from, by the pointer.
                        Some(cvp) => b.child(
                            div()
                                .id("card-model")
                                .flex_none()
                                .tooltip(tooltip::text(cvp_tip(cvp)))
                                .child(chip(cvp_model_label(model, Some(cvp)), overlay(0x0f), MUTED_ON_GRAY())),
                        ),
                        None => b.child(chip(model, overlay(0x0f), MUTED_ON_GRAY())),
                    }
                })
                .when_some(s.effort.as_deref().and_then(effort_name), |b, effort| {
                    b.child(chip(effort, overlay(0x0f), MUTED_ON_GRAY()))
                })
                .when(s.ultracode, |b| {
                    b.child(chip("Ultracode", alpha(VIOLET, 0x26), VIOLET_200))
                })
                .when(fast && s.fast, |b| b.child(chip("Fast", alpha(CYAN, 0x26), CYAN_200)))
                .when(s.pending_inputs > 0, |b| {
                    b.child(chip(
                        i18n::text_with("home-queued", [("count", i18n::plain(s.pending_inputs))]),
                        alpha(AMBER, 0x1a),
                        AMBER_300,
                    ))
                })
                .when_some(tokens, |b, t| {
                    b.child(
                        div()
                            .id("card-tokens")
                            .ml_auto()
                            .tabular_nums()
                            .tooltip(tooltip::text(dashboard::session_tokens_title(s)))
                            .child(i18n::text_with("home-session-tokens", [("total", compact(t).into())])),
                    )
                })
                .when_some(s.cost_usd, |b, cost| {
                    b.child(
                        div()
                            .when(tokens.is_none(), |b| b.ml_auto())
                            .tabular_nums()
                            .child(i18n::text_with(
                                "home-cost",
                                [("cost", i18n::decimal(&format!("{cost:.2}")).into())],
                            )),
                    )
                }),
        );
    let button = focusable_button(
        card,
        focus,
        move |this, _, cx| this.open_session(&machine_id, &session_id, cx),
        cx,
    );
    match strip {
        None => button.into_any_element(),
        Some(strip) => face(
            div()
                .id(SharedString::from(format!("card-box-{}-{}", machine.id, s.session_id)))
                .w(px(width))
                .min_w_0()
                .flex()
                .flex_col(),
        )
        .child(button)
        .child(strip)
        .into_any_element(),
    }
}

/// What the home's notifications keep between frames.
pub struct Notifications {
    /// The element that holds egpui's stack: the keys are in the stack while it contains the focus.
    focus: FocusHandle,
    /// The stops of the stack Tab goes through, which it fills as it is drawn: Tab and Shift+Tab come into the stack
    /// at its first and last.
    stops: NotificationFocus,
}

impl Notifications {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            stops: NotificationFocus::new(),
        }
    }

    /// Whether the keys are in the stack: one of its buttons or cards has the focus.
    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }
}

/// The unread notifications the home shows, newest first: those of a working server no longer registered too, as
/// gasho-web shows them.
pub fn unread_notifications(live: &Live) -> Vec<&GashoNotification> {
    live.machines.home_notifications().filter(|n| !n.read).collect()
}

/// Whether the home is on screen: a session the page is of that is not found yet shows it too.
pub(super) fn home_shown(live: &Live) -> bool {
    match &live.route {
        Route::Home => true,
        Route::Session { .. } => live.detail.is_none(),
        _ => false,
    }
}

impl Root {
    /// The tiles of [`FOCUSED_TILES`] that a key gave the focus to (`:focus-visible`, as their handles find it): a
    /// number tile's frame is the focus's ring then (`focus-visible:ring-2`). Not egpui's: Gasho moves the focus to
    /// them itself.
    fn keyed_tiles(&self, window: &Window, cx: &App) -> Vec<&'static str> {
        FOCUSED_TILES
            .into_iter()
            .filter(|id| focus_ring::focus_visible(&self.home_tiles.cards[id].handle, window, cx))
            .collect()
    }

    pub(super) fn tab_home_tiles(&mut self, key: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let m = key.modifiers;
        if m.control
            || m.alt
            || m.platform
            || m.function
            || !matches!(&self.screen, Screen::Connected(live) if home_shown(live))
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || self.sidebar.drawer
        {
            return false;
        }
        if super::trial::tab_in_home_tile(self, m.shift, window, cx) {
            return true;
        }
        if self
            .visible_fields(cx)
            .iter()
            .any(|&i| self.focus(i, cx).is_focused(window))
            || self
                .additional_fields()
                .any(|field| gpui::Focusable::focus_handle(field.read(cx), cx).is_focused(window))
        {
            return false;
        }

        let buttons = self.home_tiles.buttons.borrow();
        let stops: Vec<ScrollFocus> = (self.home_tiles.ids != self.home_tiles.defaults)
            .then_some(&self.home_tiles.reset)
            .into_iter()
            .chain(buttons.of(HEADER))
            .chain(self.home_tiles.ids.iter().flat_map(|id| {
                // In gasho-web's page, a tile's buttons, then the tile's own focus, then its handle.
                buttons
                    .of(id)
                    .iter()
                    .chain(self.home_tiles.cards.get(id))
                    .chain([&self.home_tiles.focus[id]])
            }))
            .cloned()
            .collect();
        drop(buttons);
        let edge = if m.shift {
            stops[stops.len() - 1].clone()
        } else {
            stops[0].clone()
        };
        // The sidebar's items come before the home's own, where they are tiles the keys come to: Tab goes from the last
        // of them on to the home, and past the home's last tile, or back from its first control, round to them.
        let items = super::trial::item_tile_stops(self, cx);
        let on_item = items.iter().position(|focus| focus.is_focused(window));
        if let Some(at) = on_item {
            let next = if m.shift { at.checked_sub(1) } else { Some(at + 1) };
            if let Some(focus) = next.and_then(|i| items.get(i)) {
                window.focus(focus, cx);
                return true;
            }
        }
        let round = match on_item {
            Some(_) => None,
            None if m.shift => items.last(),
            None => items.first(),
        };
        if self.notifications.focus.contains_focused(window, cx) {
            // egpui's buttons and cards are stops of the window: Tab goes among them by its order, and leaves them for
            // the tiles.
            tab_stops::step(m.shift, window, cx);
            if !self.notifications.focus.contains_focused(window, cx) {
                match round.filter(|_| m.shift) {
                    Some(item) => window.focus(item, cx),
                    None => self.tab_to_home_stop(&edge, m.shift, window, cx),
                }
            }
            focus_ring::moved_by_key(window, cx);
            return true;
        }
        let mut left_tiles = false;
        if let Some(at) = stops.iter().position(|focus| focus.handle.is_focused(window)) {
            let next = if m.shift { at.checked_sub(1) } else { Some(at + 1) };
            if let Some(focus) = next.and_then(|i| stops.get(i)) {
                self.tab_to_home_stop(focus, m.shift, window, cx);
                return true;
            }
            window.focus(&self.focus, cx);
            left_tiles = true;
        }
        if let Some(item) = round.filter(|_| !m.shift) {
            window.focus(item, cx);
            return true;
        }

        // The notifications come before the tiles: Tab comes into them first, at the first of their stops, and Shift+Tab
        // from the first tile at the last.
        let stops = &self.notifications.stops;
        let entered = if !m.shift {
            stops.focus_first(window, cx)
        } else {
            left_tiles && stops.focus_last(window, cx)
        };
        if !entered {
            match round.filter(|_| left_tiles) {
                Some(item) => window.focus(item, cx),
                None => self.tab_to_home_stop(&edge, m.shift, window, cx),
            }
        }
        true
    }

    /// Tab came to `stop`, or before it, to what is in the tile it is the handle of.
    fn tab_to_home_stop(&self, stop: &ScrollFocus, back: bool, window: &mut Window, cx: &mut App) {
        if back || !super::trial::enter_home_tile(self, &stop.handle, window, cx) {
            stop.focus(None, &self.home_scroll, window, cx);
        }
    }

    pub(super) fn home_tile_key(&mut self, id: &'static str, key: &Keystroke, cx: &mut Context<Self>) {
        if key.modifiers.modified()
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || self.sidebar.drawer
        {
            return;
        }
        let Some(index) = self.home_tiles.ids.iter().position(|&tile| tile == id) else {
            return;
        };
        let to = match key.key.as_str() {
            "left" | "up" => index.checked_sub(1),
            "right" | "down" => Some(index + 1),
            "home" => Some(0),
            "end" => Some(self.home_tiles.ids.len() - 1),
            _ => return,
        };
        if let Some(to) = to
            && self.move_home_tile(id, to, cx)
        {
            self.home_tiles.follow.set(Some(id));
        }
        cx.stop_propagation();
    }

    /// The mouse pressed the handle of the tile `id` at `at`: the tile is dragged once the pointer moves.
    fn press_home_tile(&mut self, id: &'static str, at: Point<Pixels>) {
        let order = self.home_tiles.ids.iter().map(|&tile| tile.to_owned()).collect();
        self.home_tiles.sort.press((), id, order, 0, at);
    }

    /// The pointer moved to `at`, the button held.
    pub(super) fn drag_home_tile(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        if self.home_tiles.sort.pointer(at) {
            cx.notify();
        }
    }

    /// The button was let go: the tiles are kept in the order they were dragged into.
    pub(super) fn release_home_tile(&mut self, cx: &mut Context<Self>) {
        if let Some(dropped) = self.home_tiles.sort.release() {
            let ids: Vec<String> = self.home_tiles.ids.iter().map(|&tile| tile.to_owned()).collect();
            if let Some(next) = dropped.next(&ids) {
                self.set_home_tile_order(arrange_tiles(&self.home_tiles.defaults, &next), cx);
            }
            cx.notify();
        }
        self.home_tiles.sort.clicked();
    }

    /// Esc while a tile is dragged: the order goes back. Whether one was, as Esc then does nothing else.
    pub(super) fn cancel_home_tile_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.home_tiles.sort.cancel();
        if cancelled {
            cx.notify();
        }
        cancelled
    }

    /// Before the home is drawn: the tile dragged follows the pointer again.
    pub(super) fn home_sorting_frame(&mut self, window: &mut Window, cx: &App) {
        if self.home_tiles.sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        self.home_tiles.sort.drawing();
    }

    fn move_home_tile(&mut self, id: &str, to: usize, cx: &mut Context<Self>) -> bool {
        let mut order = self.home_tiles.ids.clone();
        let from = order.iter().position(|&tile| tile == id).unwrap();
        if from == to || to >= order.len() {
            return false;
        }
        let tile = order.remove(from);
        order.insert(to, tile);
        self.set_home_tile_order(order, cx)
    }

    fn reset_home_tiles(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // What is no tile now is forgotten too.
        let saved = std::mem::take(&mut self.home_tiles.saved);
        if !self.set_home_tile_order(self.home_tiles.defaults.clone(), cx) {
            self.home_tiles.saved = saved;
        } else if self.home_tiles.reset.handle.is_focused(window) {
            window.focus(&self.focus, cx);
        }
    }

    fn set_home_tile_order(&mut self, order: Vec<&'static str>, cx: &mut Context<Self>) -> bool {
        if self.task.is_some() {
            return false;
        }
        let kept = &self.home_tiles;
        let tiles = super::trial::tiles_to_save(&order, &kept.defaults, &kept.saved);
        let save = || -> Result<(), String> {
            let path = self.path.as_ref().map_err(Clone::clone)?;
            let mut saved = config::load(path)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| i18n::text("settings-file-missing").into_owned())?;
            saved.home_tile_order.clone_from(&tiles);
            config::save(path, &saved).map_err(|e| e.to_string())
        };
        let result = save();
        cx.notify();
        if let Err(e) = result {
            self.notice = Some(i18n::text_with("home-order-not-saved", [("error", e.into())]).into());
            return false;
        }
        self.home_tiles.ids = order;
        self.home_tiles.saved = tiles;
        true
    }
}

/// What the home's notifications do to the app, which egpui's stack tells it of.
impl Root {
    /// A notification selected opens its session, and is read.
    fn open_unread_notification(&mut self, id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some((machine, session)) = unread_notifications(live)
            .into_iter()
            .find(|n| n.id == id)
            .map(|n| (n.machine.clone(), n.session_id.clone()))
        else {
            return;
        };
        self.open_notification(id, &machine, &session, cx);
    }

    /// 「すべて既読」.
    fn read_all_notifications(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let ids = unread_notifications(live).iter().map(|n| n.id.clone()).collect();
        self.mark_read(ids, cx);
    }

    /// Esc in the notifications gives the keys back to the window, while the home is shown and nothing else has them.
    /// Whether the key was taken.
    pub(super) fn leave_notifications(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        if !home_shown(live)
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || !self.notifications.focus.contains_focused(window, cx)
        {
            return false;
        }
        window.focus(&self.focus, cx);
        true
    }
}

/// The notifications' tile: egpui's stack of the unread ones, which draws them stacked or spread, moves them and takes
/// the pointer's drag and the keys; what is read, opened and read all is the app's.
fn render_notifications(
    unread: &[&GashoNotification],
    state: &Notifications,
    now: f64,
    width: f32,
    window: &Window,
    cx: &Context<Root>,
) -> AnyElement {
    /// What egpui draws round the heading, with the bell, and round each button.
    const BELL: f32 = 8. + 14. + 8.;
    const BUTTON: f32 = 10.;
    // Not gasho-web's `gap-3`: egpui's buttons add 5px on each side of their words, 4px and the ring's border.
    const ACTIONS_GAP: f32 = 2.;
    /// What a card has beside its title and its time: its border and padding, the icon, the × and the gaps.
    const CARD: f32 = 2. + 24. + 24. + 8. + 18. + 8.;
    // Gasho, in Japanese alone, is laid out as it was.
    let languages = gasho_gpui::trial::LANGUAGES.len() > 1;
    let items = unread
        .iter()
        .map(|n| {
            let kind = match n.kind.as_str() {
                // gasho-web's NotificationStack: CheckCircle2 in white, AlertCircle in amber-400, Info in neutral-200.
                "done" => NotificationKind::Success,
                "permission" | "error" => NotificationKind::Warning,
                _ => NotificationKind::Info,
            };
            // As the browser lays out a paragraph (`white-space: normal`): its line breaks and runs of spaces are one
            // space, so that two lines are cut of the whole.
            let body = n.body.as_deref().map(collapse_spaces).unwrap_or_default();
            let time = relative_time(n.at, now);
            // egpui cuts the title, never the time: a long time (“för 17 minuter sedan”) goes before the body instead.
            if languages && width - CARD - text_width(&time, 10., FontWeight::NORMAL, window) < 56. {
                let parts = [time, body].into_iter().filter(|part| !part.is_empty());
                let body = parts.collect::<Vec<_>>().join(&i18n::text("common-dot"));
                return NotificationItem::new(n.id.clone(), notify::title_of(n), body).kind(kind);
            }
            NotificationItem::new(n.id.clone(), notify::title_of(n), body)
                .kind(kind)
                .time(time)
        })
        .collect();
    let [heading, spread, stacked, read_all, none] = [
        "home-notifications",
        "home-notifications-spread",
        "home-notifications-stack",
        "home-notifications-read",
        "home-notifications-none",
    ]
    .map(|id| SharedString::from(i18n::text(id)));
    let (before, after) = i18n::around("home-notifications-count", "count", []);
    let button = |text: &str| BUTTON + text_width(text, 11., FontWeight::NORMAL, window);
    let count = unread.len();
    // The buttons egpui draws for as many.
    let mut buttons = 0.;
    if count >= 1 {
        buttons += button(&read_all);
    }
    if count >= 2 {
        buttons += button(&spread).max(button(&stacked));
    }
    let gap = if count >= 2 { ACTIONS_GAP } else { 0. };
    let too_wide = |heading: &str| {
        languages && BELL + text_width(heading, 12., FontWeight::MEDIUM, window) + buttons + gap > width + 8.
    };
    // egpui would lay the buttons out past the tile's padding: the bell and the number say as much as the heading, and
    // where that is too wide as well, the number goes without its brackets.
    let (heading, before, after) = if !too_wide(&format!("{heading}{before}{count}{after}")) {
        (heading, before, after)
    } else if !too_wide(&format!("{}{count}{after}", before.trim_start())) {
        (SharedString::default(), before.trim_start().to_owned(), after)
    } else {
        (SharedString::default(), String::new(), String::new())
    };
    let brackets = (SharedString::from(before), SharedString::from(after));
    let root = cx.entity().downgrade();
    let (dismissed, selected, all) = (root.clone(), root.clone(), root);
    let stack = NotificationStack::new("home-notifications")
        .notifications(items)
        .stops(&state.stops)
        .simulate(false)
        // lucide-react 1.72's shapes, as gasho-web draws them (Gasho's own `icons.rs`); egpui's are EasyUI's 1.31.
        .kind_icon(|kind, size, color| {
            let name = match kind {
                NotificationKind::Success => "circle-check",
                NotificationKind::Warning => "circle-alert",
                _ => "info",
            };
            icon(name, f32::from(size), color).into_any_element()
        })
        .on_dismiss(move |id, _, cx| {
            dismissed
                .update(cx, |this, cx| {
                    this.mark_read(vec![id.to_string()], cx);
                })
                .ok();
        })
        .on_select(move |id, _, cx| {
            selected
                .update(cx, |this, cx| this.open_unread_notification(id, cx))
                .ok();
        })
        .on_dismiss_all(move |_, cx| {
            all.update(cx, |this, cx| this.read_all_notifications(cx)).ok();
        })
        .labels(move |l| {
            l.heading = heading.clone();
            l.count_brackets = brackets.clone();
            l.expand = spread.clone();
            l.stack = stacked.clone();
            l.read_all = read_all.clone();
            l.empty = none.clone();
        })
        .metrics(|m| {
            m.max_width = None;
            m.list_min_height = 0.;
            m.stack_layout = StackLayout::FirstCard;
            m.spread_gap = Some(8.);
            m.drag_elastic = 0.35;
            m.drag_distance = 3.;
            m.drag_throw = true;
            m.padding = 12.;
            m.icon_gap = 10.;
            m.description_line_height = Some(1.375);
            m.description_lines = Some(2);
            m.title_ellipsis = true;
            m.title_fills = false;
            m.focus_as_border = true;
            m.actions_gap = ACTIONS_GAP;
            m.toggle_from = 2;
        })
        .colors(|c| {
            c.card_background = SURFACE().into();
            c.card_border = NEUTRAL_800().into();
            c.card_border_hover = NEUTRAL_700().into();
            c.title = FOREGROUND().into();
            c.time = NEUTRAL_500().into();
            c.description = NEUTRAL_400().into();
            c.success_icon = overlay(0xff).into();
            c.info_icon = NEUTRAL_200().into();
            c.warning_icon = rgb(AMBER_400).into();
            c.dismiss = NEUTRAL_600().into();
            c.dismiss_hover = NEUTRAL_50().into();
            c.heading = NEUTRAL_400().into();
            c.heading_icon = NEUTRAL_600().into();
            c.action = NEUTRAL_500().into();
            c.action_hover = NEUTRAL_400().into();
            c.empty = NEUTRAL_500().into();
            c.focus_ring = RING().into();
        })
        .selectors(|s| {
            s.root = Some("home-notifications".into());
            s.card = Some("notification-".into());
            s.dismiss = Some("notification-read-".into());
            s.read_all = Some("notifications-read-all".into());
            s.toggle = Some("notifications-toggle".into());
        });
    focus_ring::watch_pointer(div())
        .track_focus(&state.focus)
        // Let the enclosing tile receive the drop when a tile is dragged over the cards.
        .when(!cx.has_active_drag(), |b| b.block_mouse_except_scroll())
        // For what a notification says, which inherits it: egpui's `description_lines` cuts it without 「…」.
        .text_ellipsis()
        .child(stack)
        .into_any_element()
}

/// The width of `text` on one line in the font of the UI.
fn text_width(text: &str, size: f32, weight: FontWeight, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: Font {
            weight,
            ..gpui::font(super::fonts::sans())
        },
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .layout_line(text, px(size), &[run], None)
        .width
        .into()
}

/// The last day's tokens by kind (a bar of the whole, then each kind) and by session (bars from a common baseline).
fn render_breakdown(tokens: &dashboard::TokenTrend, width: f32) -> AnyElement {
    if tokens.total == 0 {
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("home-breakdown-none"))
            .into_any_element();
    }
    let kinds = [
        tokens.by_kind.input,
        tokens.by_kind.output,
        tokens.by_kind.cache_write,
        tokens.by_kind.cache_read,
    ];
    let whole = div()
        .relative()
        .flex()
        .h(px(8.))
        .gap(px(2.))
        .rounded_full()
        .overflow_hidden()
        .children(
            kinds
                .iter()
                .zip(TOKEN_KINDS)
                .filter(|(n, _)| **n > 0)
                .map(|(n, (_, color))| {
                    div()
                        .flex_grow(1.)
                        .flex_basis(px(*n as f32 / tokens.total as f32 * width))
                        .bg(rgb(color))
                }),
        )
        // gpui cuts to a rectangle only: the tile's ground over the corners `rounded-full` cuts.
        .child(egpui::focus::outline(px(4.), 4., 0., BACKGROUND().into()));
    let legend = div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .tw_text_xs()
        .children(kinds.iter().zip(TOKEN_KINDS).map(|(n, (name, color))| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().size(px(8.)).flex_none().rounded_full().bg(rgb(color)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(MUTED_FG())
                        .child(i18n::text(name)),
                )
                .child(div().tabular_nums().text_color(FOREGROUND()).child(compact(*n)))
                .child(
                    div()
                        .w(px(64.))
                        .flex()
                        .justify_end()
                        .tabular_nums()
                        .text_color(MUTED_FG())
                        .child(share(*n, tokens.total)),
                )
        }));
    let max = tokens.by_session.first().map_or(0, |t| t.total);
    let sessions = div().flex().flex_col().gap_2().children(tokens.top(5).iter().map(|t| {
        let fill = if max > 0 {
            (t.total as f32 / max as f32).max(0.02)
        } else {
            0.
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .tw_text_xs()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(MUTED_FG())
                            .child(t.label.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .tabular_nums()
                            .text_color(FOREGROUND())
                            .child(compact(t.total)),
                    ),
            )
            .child(
                div().h(px(8.)).rounded_r(px(4.)).bg(overlay(0x0a)).child(
                    div()
                        .h_full()
                        .w(gpui::relative(fill))
                        .rounded_r(px(4.))
                        .bg(rgb(CHART_BLUE)),
                ),
            )
    }));
    let kinds = div().flex().flex_col().gap_3().child(whole).child(legend);
    // Side by side from 576 wide (`@xl`).
    div()
        .grid()
        .grid_cols(if width >= 576. { 2 } else { 1 })
        .gap(px(20.))
        .child(kinds)
        .child(sessions)
        .into_any_element()
}

/// The heatmap of the tokens per day, which `draw` draws from the days up to today; or why there is none yet. How the
/// days are told is said by the 「i」 beside its title.
fn render_heatmap(
    live: &Live,
    now: f64,
    draw: impl FnOnce(&HashMap<String, Vec<TokenDay>>, String) -> AnyElement,
) -> AnyElement {
    let text = |id: &str| {
        div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text(id))
            .into_any_element()
    };
    let Some(days) = &live.machines.token_days else {
        return text("home-heatmap-loading");
    };
    if days.values().all(|d| d.iter().all(|d| d.1 == 0)) {
        return text(if live.machines.token_days_reported {
            "home-heatmap-none"
        } else {
            "home-heatmap-outdated"
        });
    }
    draw(days, token_day_of(now))
}

/// The key a row of a session's screen operations in a row is kept open by: its first call, which stays as later ones
/// join it.
fn screen_row_key(calls: &[&MachineHookEvent]) -> String {
    let first = calls[calls.len() - 1];
    format!("{}/{}/{}", first.machine, first.session_id, first.at)
}

/// The latest operations (gasho-web's `OperationsList`): a session's screen operations in a row (the trial feature
/// senju) as one row, which `open` keeps open, listing each call under it.
fn render_operations(
    live: &Live,
    open: &HashSet<String>,
    now: f64,
    buttons: &RefCell<Buttons>,
    cx: &Context<Root>,
) -> AnyElement {
    let rows = recent_operations(&live.machines.operations, OPERATIONS_SHOWN, gasho_gpui::trial::SENJU);
    if rows.is_empty() {
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("home-operations-none"))
            .into_any_element();
    }
    let place_of = |e: &MachineHookEvent| {
        let machine = live.machines.list.iter().find(|m| m.id == e.machine);
        let session = machine.and_then(|m| m.sessions.iter().find(|s| s.session_id == e.session_id));
        let place = match session {
            Some(s) => session_label(s),
            None if e.session_id.is_empty() || e.event == "Gasho:session.remove" => {
                machine.map(|m| m.name.clone()).unwrap_or_else(|| {
                    if e.event.starts_with("Gasho:plugin.") {
                        i18n::text("home-operation-of-plugin").into()
                    } else {
                        String::new()
                    }
                })
            }
            None => i18n::text("home-operation-of-ended").into(),
        };
        let opens = machine.zip(session).map(|(m, s)| (m.id.clone(), s.session_id.clone()));
        (place, opens)
    };
    // An operation's row: its icon, its words and what is under them; one that opens its session when pressed. A call
    // in an open row is a little tighter, its words wrapped rather than cut, for what came of it is at their end.
    let line = |id: SharedString, name: &'static str, text: String, under: String, call: bool| {
        div()
            .id(id)
            .flex()
            .items_start()
            .gap(px(10.))
            .px_2()
            .py(px(if call { 4. } else { 6. }))
            .rounded(px(RADIUS_LG))
            .child(div().mt(px(2.)).child(icon(name, 14., NEUTRAL_500())))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .when(!call, |b| b.truncate())
                            .tw_text_sm()
                            .text_color(FOREGROUND())
                            .child(text),
                    )
                    .child(div().truncate().tw_text_xs().text_color(MUTED_ON_GRAY()).child(under)),
            )
    };
    let opening = |row: gpui::Stateful<gpui::Div>, key: String, opens: Option<(String, String)>| match opens {
        Some((machine_id, session_id)) => {
            let focus = buttons.borrow_mut().button("operations", key, cx);
            focusable_button(
                row.cursor_pointer().hover_now(|b| b.bg(overlay(0x0a))),
                &focus,
                move |this, _, cx| this.open_session(&machine_id, &session_id, cx),
                cx,
            )
            .into_any_element()
        }
        None => row.into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .children(rows.into_iter().enumerate().map(|(i, row)| {
            let latest = row.latest();
            let (place, opens) = place_of(latest);
            let under = format!("{place} · {}", relative_time(latest.at, now));
            let OperationRow::Screen(calls) = &row else {
                return opening(
                    line(format!("operation-{i}").into(), row.icon(), row.text(), under, false),
                    format!("operation-{i}"),
                    opens,
                );
            };
            let key = screen_row_key(calls);
            let shown = open.contains(&key);
            let focus = buttons.borrow_mut().button("operations", format!("operation-{i}"), cx);
            let toggle = focusable_button(
                line(format!("operation-{i}").into(), row.icon(), row.text(), under, false)
                    .debug_selector(|| "screen-operations".into())
                    .cursor_pointer()
                    .hover_now(|b| b.bg(overlay(0x0a)))
                    .child(div().mt(px(2.)).child(anim::chevron(
                        SharedString::from(format!("screen-chevron-{key}")),
                        anim::Turn::Quarter,
                        shown,
                        14.,
                        NEUTRAL_500(),
                        Tween::TRANSITION,
                    ))),
                &focus,
                move |this, _, cx| {
                    if !this.home_tiles.screen_open.remove(&key) {
                        this.home_tiles.screen_open.insert(key.clone());
                    }
                    cx.notify();
                },
                cx,
            );
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(toggle)
                .when(shown, |b| {
                    // Each call, the latest first, a little in by a line; scrolled in the tile however many there are.
                    b.child(
                        div()
                            .id(("screen-calls", i))
                            .debug_selector(|| "screen-calls".into())
                            .max_h(px(SCREEN_CALLS_HEIGHT))
                            .scroll_down()
                            .ml_6()
                            .pl_1()
                            .border_l_1()
                            .border_color(overlay(0x0f))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .children(calls.iter().enumerate().map(|(j, e)| {
                                opening(
                                    line(
                                        format!("operation-{i}-{j}").into(),
                                        operation_icon(&e.event).unwrap_or(SCREEN_OPERATIONS_ICON),
                                        operation_text(e),
                                        relative_time(e.at, now),
                                        true,
                                    ),
                                    format!("operation-{i}-{j}"),
                                    opens.clone(),
                                )
                            }))
                            .scrollbars(),
                    )
                })
                .into_any_element()
        }))
        .into_any_element()
}

fn render_machines(live: &Live, now: f64) -> AnyElement {
    let (machines, latest) = (&live.machines.list, live.machines.latest.as_ref());
    if machines.is_empty() {
        return nothing(live, "machines", "home-machines-none").into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .children(machines.iter().map(|m| {
            let shown = m.sessions.iter().filter(|s| s.managed && m.lists(s)).count();
            let facts = if m.connected {
                let facts = i18n::dotted(
                    [
                        i18n::text("common-connected").into_owned(),
                        i18n::text_with("home-machine-sessions", [("count", i18n::plain(shown))]),
                    ]
                    .into_iter()
                    .chain(m.daemon_version.as_ref().map(|v| format!("gasho-daemon {v}"))),
                );
                if daemon_update_to(m, latest).is_some() {
                    i18n::text_with("home-machine-can-update", [("facts", facts.into())])
                } else {
                    facts
                }
            } else {
                let when = m.last_seen.map_or_else(|| "-".to_owned(), |at| relative_time(at, now));
                i18n::text_with("home-machine-offline", [("when", when.into())])
            };
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(
                    div()
                        .mt(px(6.))
                        .size(px(8.))
                        .flex_none()
                        .rounded_full()
                        .bg(rgb(if m.connected { rgb(EMERALD) } else { NEUTRAL_600() })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .child(m.name.clone()),
                        )
                        .child(div().tw_text_xs().text_color(MUTED_FG()).child(facts)),
                )
        }))
        .into_any_element()
}

fn render_memory(live: &Live) -> AnyElement {
    let machines = &live.machines.list;
    if machines.is_empty() {
        return nothing(live, "memory", "home-machines-none").into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap_3()
        .children(machines.iter().map(|m| {
            let name = div()
                .flex_1()
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(FOREGROUND())
                .child(m.name.clone());
            let Some(memory) = live.machines.memory.get(&m.id).filter(|_| m.connected) else {
                return div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_2()
                    .child(name)
                    .child(
                        div()
                            .flex_none()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text(if m.connected {
                                "home-memory-unsupported"
                            } else {
                                "common-offline"
                            })),
                    );
            };
            let meter = memory_meter(memory);
            let (color, text) = match meter.level {
                MemoryLevel::Normal => (rgb(CHART_BLUE), FOREGROUND()),
                MemoryLevel::Caution => (rgb(CHART_AMBER), rgb(AMBER_400)),
                MemoryLevel::Warning => (rgb(CHART_RED), rgb(RED_400)),
            };
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap_2()
                        .child(name)
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .items_baseline()
                                .gap(px(6.))
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .tabular_nums()
                                .text_color(text)
                                .when_some(meter.level.word(), |b, word| b.child(div().tw_text_xs().child(word)))
                                .child(format!("{}%", meter.percent)),
                        ),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .h(px(6.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(overlay(0x0f))
                        .child(meter_fill(
                            SharedString::from(format!("memory-{}", m.id)),
                            meter.percent as f32 / 100.,
                            color,
                        )),
                )
                .child(
                    div()
                        .mt_1()
                        .tw_text_xs()
                        .tabular_nums()
                        .text_color(MUTED_FG())
                        .child(meter.amount),
                )
        }))
        .into_any_element()
}

#[cfg(test)]
mod notification_body_tests {
    use super::collapse_spaces;

    // A notification's body is laid out as a paragraph: its line breaks do not make lines of their own.
    #[test]
    fn a_body_runs_on_over_its_line_breaks() {
        assert_eq!(
            collapse_spaces("返事です。\n\n  - 許可\n- エラー "),
            "返事です。 - 許可 - エラー"
        );
    }
}

#[cfg(test)]
mod totals_tests {
    use std::rc::Rc;

    use gasho_gpui::dashboard::{home_sessions, sent_trend, status_summary, token_trend};
    use gasho_gpui::state::{
        MAX_OPERATIONS, MachineInfo, MachineList, Machines, SessionInfo, SessionStatus, TokenUsage,
    };

    use super::{HOUR, Totals};

    /// 2026-12-08 12:00 in Japan Standard Time.
    const NOW: f64 = 1_796_698_800_000.;

    fn session(id: &str, status: SessionStatus) -> SessionInfo {
        let tokens = TokenUsage {
            input: 1,
            output: 2,
            cache_write: 3,
            cache_read: 4,
        };
        SessionInfo {
            session_id: id.into(),
            cwd: format!("/home/a/{id}"),
            name: Some(id.into()),
            status,
            managed: true,
            last_activity_at: Some(NOW),
            token_hours: vec![(NOW - 23. * HOUR, tokens.clone()), (NOW, tokens)],
            ..SessionInfo::default()
        }
    }

    fn list() -> MachineList {
        let machine = |id: &str, sessions| MachineInfo {
            id: id.into(),
            name: id.into(),
            connected: true,
            sessions,
            ..MachineInfo::default()
        };
        vec![
            machine(
                "m1",
                vec![session("a", SessionStatus::Idle), session("b", SessionStatus::Waiting)],
            ),
            machine("m2", vec![session("c", SessionStatus::Busy)]),
        ]
        .into()
    }

    fn ids(rows: &[(&MachineInfo, &SessionInfo)]) -> Vec<String> {
        rows.iter().map(|(_, s)| s.session_id.clone()).collect()
    }

    #[test]
    fn the_sessions_are_listed_and_counted_again_only_with_a_new_list() {
        let mut list = list();
        let mut totals = Totals::default();
        let (rows, summary) = totals.sessions(&list);
        let rows: Vec<_> = rows.collect();
        let shown = home_sessions(&list);
        assert_eq!(rows.len(), shown.len());
        assert!(
            rows.iter()
                .zip(&shown)
                .all(|(a, b)| std::ptr::eq(a.0, b.0) && std::ptr::eq(a.1, b.1))
        );
        assert_eq!(*summary, status_summary(&list));
        assert!(Rc::ptr_eq(&summary, &totals.sessions(&list).1), "the same list");

        list[1].sessions[0].status = SessionStatus::Waiting;
        let (rows, summary) = totals.sessions(&list);
        let rows: Vec<_> = rows.collect();
        assert_eq!(ids(&rows), ids(&home_sessions(&list)));
        assert_eq!(*summary, status_summary(&list));
        assert_eq!(summary.waiting.count, 2);
    }

    #[test]
    fn the_tokens_are_added_up_again_only_with_a_new_list_or_hour() {
        let list = list();
        let mut totals = Totals::default();
        let (rows, _) = totals.sessions(&list);
        let rows: Vec<_> = rows.collect();
        let trend = totals.tokens(list.version(), rows.iter().copied(), NOW);
        assert_eq!(*trend, token_trend(&rows, NOW));
        assert!(Rc::ptr_eq(
            &trend,
            &totals.tokens(list.version(), rows.iter().copied(), NOW + HOUR - 1.)
        ));

        // The hour after, the oldest hour is of the 24 hours before.
        let next = totals.tokens(list.version(), rows.iter().copied(), NOW + HOUR);
        assert_eq!(*next, token_trend(&rows, NOW + HOUR));
        assert_ne!(*next, *trend);

        let mut changed = list.clone();
        changed[0].sessions.remove(0);
        let (rows, _) = totals.sessions(&changed);
        let rows: Vec<_> = rows.collect();
        assert_eq!(
            *totals.tokens(changed.version(), rows.iter().copied(), NOW + HOUR),
            token_trend(&rows, NOW + HOUR)
        );
    }

    #[test]
    fn the_sent_trend_is_worked_out_again_as_soon_as_it_reads_otherwise() {
        // In the 24 hours before the last 24, on a step's edge, in steps, and one ahead of the clock.
        let times: Vec<f64> = [-47.5, -30., -24.5, -23.9, -12., -2.1, -0.5, 1.]
            .map(|h| NOW + h * HOUR)
            .to_vec();
        let mut machines = Machines::default();
        machines.sent = Some(times.clone());
        let mut totals = Totals::default();
        let mut moments: Vec<f64> = (0..=26 * 6).map(|i| NOW + i as f64 * 600_000.).collect();
        for at in &times {
            for hours in 0..=48 {
                moments.extend([-1., 0., 1.].map(|d| at + hours as f64 * HOUR + d));
            }
        }
        moments.retain(|&now| now >= NOW);
        moments.sort_by(f64::total_cmp);
        for now in moments {
            assert_eq!(
                *totals.sent(&machines, now),
                sent_trend(&[], Some(&times), now),
                "at {now}"
            );
        }

        let mut totals = Totals::default();
        let trend = totals.sent(&machines, NOW + 1.);
        assert!(
            Rc::ptr_eq(&trend, &totals.sent(&machines, NOW + 60_000.)),
            "no time is on an edge between"
        );
        machines.sent.as_mut().unwrap().push(NOW);
        assert_eq!(totals.sent(&machines, NOW + 60_000.).total, trend.total + 1);
    }

    #[test]
    fn the_day_before_is_known_as_the_oldest_of_the_most_kept_leaves_it() {
        let times = vec![NOW - 47. * HOUR; MAX_OPERATIONS];
        let mut machines = Machines::default();
        machines.sent = Some(times.clone());
        let mut totals = Totals::default();
        let mut previous = Vec::new();
        for now in [NOW, NOW + HOUR - 1., NOW + HOUR, NOW + HOUR + 1.] {
            let trend = totals.sent(&machines, now);
            assert_eq!(*trend, sent_trend(&[], Some(&times), now));
            previous.push(trend.previous);
        }
        assert_eq!(previous, [None, None, Some(MAX_OPERATIONS as u64), Some(0)]);
    }
}

#[cfg(test)]
mod tile_order_tests {
    use super::{TILE_IDS, arrange_tiles};

    #[test]
    fn uses_the_default_order_when_nothing_was_saved() {
        assert_eq!(arrange_tiles(&TILE_IDS, &[]), TILE_IDS);
    }

    #[test]
    fn keeps_the_saved_order_and_adds_new_tiles_after_their_default_predecessor() {
        let defaults = ["new-first", "busy", "new-after-busy", "new-next", "sessions", "memory"];
        let saved = ["memory", "sessions", "busy"].map(str::to_owned);
        assert_eq!(
            arrange_tiles(&defaults, &saved),
            ["new-first", "memory", "sessions", "busy", "new-after-busy", "new-next"],
        );
    }

    #[test]
    fn drops_removed_unknown_and_duplicate_ids() {
        let saved = ["sessions", "removed-tile", "sessions", "unknown", "busy"].map(str::to_owned);
        assert_eq!(arrange_tiles(&["busy", "sessions"], &saved), ["sessions", "busy"]);
    }
}

#[cfg(test)]
mod meter_tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gasho_gpui::motion::ease;
    use gpui::{
        Context, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px,
    };

    use super::{METER_EMERALD, meter_fill};

    /// A track 100px across, with a meter filling `share` of it.
    struct Track {
        share: Rc<Cell<f32>>,
    }

    impl Render for Track {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(100.))
                .h(px(10.))
                .child(meter_fill("meter".into(), self.share.get(), METER_EMERALD))
        }
    }

    #[gpui::test]
    fn a_meter_fills_to_its_new_share_over_500ms_along_tailwind_s_curve(app: &mut TestAppContext) {
        let share = Rc::new(Cell::new(0.2));
        let (_, cx) = app.add_window_view({
            let share = share.clone();
            move |_, _| Track { share }
        });
        let draw = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        };
        let filled = |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("meter").expect("drawn").size.width);
        draw(cx);
        assert!((filled(cx) - 20.).abs() < 1e-3, "drawn at its share first");

        share.set(0.8);
        draw(cx);
        assert!(
            (filled(cx) - 20.).abs() < 1e-3,
            "set off, and nothing has gone by on the test's clock"
        );
        cx.executor().advance_clock(Duration::from_millis(100));
        draw(cx);
        // The layout rounds a width to a whole pixel.
        let want = 100. * (0.2 + 0.6 * ease::TAILWIND.at(0.2));
        assert!((filled(cx) - want).abs() <= 0.5, "{} at 100ms for {want}", filled(cx));
        cx.executor().advance_clock(Duration::from_millis(300));
        draw(cx);
        assert!(filled(cx) < 80., "{} at 400ms", filled(cx));
        cx.executor().advance_clock(Duration::from_millis(100));
        draw(cx);
        assert!((filled(cx) - 80.).abs() < 1e-3, "{} at 500ms", filled(cx));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::time::Duration;
    use std::{net::TcpListener, sync::mpsc, thread};

    use gasho_gpui::ws;
    use gpui::{AppContext, Entity};
    use serde_json::{Value, json};

    use super::super::tests::root_for_test;
    use super::*;

    fn notification(id: &str, session: &str) -> GashoNotification {
        serde_json::from_value(json!({
            "id": id, "machine": "m1", "sessionId": session, "at": 0, "kind": "done", "title": id
        }))
        .unwrap()
    }

    /// The home showing `ids` of the session s1, connected to a gasho-hub, with what the app has sent it to mark read
    /// since the last look.
    fn home_with_notifications(ids: &[&str], cx: &mut App) -> (Entity<Root>, impl Fn() -> Vec<Value> + use<>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel::<Value>();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(message) = socket.read() {
                if let Ok(text) = message.to_text()
                    && let Ok(wire) = serde_json::from_str(text)
                {
                    let _ = sent_tx.send(wire);
                }
            }
        });
        let read = move || -> Vec<Value> {
            let mut read = vec![];
            while let Ok(wire) = sent_rx.recv_timeout(Duration::from_millis(300)) {
                if wire["type"] == "notification.read" {
                    read.push(wire["ids"].clone());
                }
            }
            read
        };

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &live.connected.device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true,
                    // Started from Gasho: the home shows its notifications.
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}]
                }))
                .unwrap(),
            ]
            .into();
            live.machines.notifications = ids.iter().map(|id| notification(id, "s1")).collect();
            live.route = Route::Home;
            live.detail = None;
        });
        (root, read)
    }

    fn route(root: &Root) -> &Route {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        &live.route
    }

    // 4rtofl/Gasho.Epic#1290
    #[test]
    fn the_count_of_the_sessions_waiting_is_lit_whatever_the_language() {
        let of = |count| dashboard::StateCount {
            count,
            ..Default::default()
        };
        let lit = |state: State, count| state.card(&of(count), 1).value_color.is_some();
        for language in [&i18n::JAPANESE, &i18n::ENGLISH] {
            i18n::use_language_on_this_thread(language);
            assert!(lit(State::Waiting, 1), "{language:?}");
            assert!(!lit(State::Waiting, 0) && !lit(State::Busy, 1) && !lit(State::Idle, 1));
        }
        i18n::use_language_on_this_thread(&i18n::ENGLISH);
        assert_eq!(State::Waiting.card(&of(1), 1).label, "Waiting for you");
        i18n::use_language_on_this_thread(&i18n::JAPANESE);
        assert_eq!(State::Waiting.card(&of(1), 1).label, "確認待ち");
    }

    #[test]
    fn a_notification_selected_opens_its_session_and_every_one_is_read_at_once() {
        gpui_platform::headless().run(|cx| {
            let (root, read) = home_with_notifications(&["n1", "n2", "n3"], cx);
            root.update(cx, |root, cx| {
                // The card of a notification that is no longer unread is not found: nothing is opened or read.
                root.open_unread_notification("gone", cx);
                assert!(read().is_empty());
                assert_eq!(route(root), &Route::Home);

                // Selected, the card opens its session, which is read.
                root.open_unread_notification("n2", cx);
                assert_eq!(read(), [json!(["n2"])]);
                assert_eq!(
                    route(root),
                    &Route::Session {
                        machine: "m1".into(),
                        session_id: "s1".into()
                    }
                );
            });
            root.update(cx, |root, cx| {
                // 「すべて既読」 reads those unread, in the order shown.
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                live.machines.notifications[1].read = true;
                root.read_all_notifications(cx);
                assert_eq!(read(), [json!(["n1", "n3"])]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod home_window_tests {
    use gpui::{Entity, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::detail::layer_tests::Written;
    use super::super::parts::{painted_boxes, window_for_test};
    use super::super::tests::root_for_test;
    use super::*;
    use gasho_gpui::state::MachineHookEvent;

    const DAY: f64 = 24. * HOUR;

    /// The home in a window: 4 instructions sent in the last 24 hours (1 in their first 2 hours, 3 in their last 2), 2
    /// in the 24 before; with less motion where `reduced`.
    fn home(app: &mut TestAppContext, reduced: bool) -> (Entity<Root>, &mut VisualTestContext) {
        app.update(|cx| anim::set_motion_reduced(cx, reduced));
        let now = now();
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list =
                vec![serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap()].into();
            live.machines.sent = Some([40., 30., 23.5, 1., 0.5, 0.1].map(|hours| now - hours * HOUR).to_vec());
            // Tokens on the latest day, the day before, and 8 days before.
            live.machines.token_days = Some(HashMap::from([(
                "m1".to_owned(),
                [(0., 1_500), (1., 500), (8., 25_000)]
                    .map(|(days, tokens)| TokenDay(token_day_of(now - days * DAY), tokens))
                    .to_vec(),
            )]));
            live.route = Route::Home;
            live.detail = None;
            root
        });
        // gpui tells a blur in an active window only.
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    // gasho-web keeps the 53 weeks, and scrolls sideways through them from the latest.
    #[test]
    fn the_heatmap_keeps_a_year_of_weeks_where_they_do_not_fit() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        for (width, fit) in [(1800., true), (1300., false), (1100., false)] {
            cx.simulate_resize(gpui::size(px(width), px(3000.)));
            redraw(&root, cx);
            let room = cx.debug_bounds("activity-heatmap-room").expect("the heatmap is drawn");
            let weeks = cx.debug_bounds("activity-heatmap-weeks").expect("the heatmap is drawn");
            // 53 cells of 11px or more, 3px apart, and 1px on each side.
            assert!(weeks.size.width >= px(53. * 14. - 3. + 2.), "{weeks:?} at {width}px");
            assert_eq!(
                weeks.size.width <= room.size.width,
                fit,
                "{weeks:?} in {room:?} at {width}px"
            );
            if !fit {
                assert!((weeks.right() - room.right()).abs() <= px(0.5), "{weeks:?} in {room:?}");
            }
        }
    }

    // Its line counts the 53 weeks too: the day with the most is in the first of them, out of the room.
    #[test]
    fn the_heatmap_s_line_says_a_year_where_its_weeks_do_not_fit() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = home(&mut app, true);
        // The room is as measured in the frame before: narrow before the day is there.
        cx.simulate_resize(gpui::size(px(1100.), px(3000.)));
        redraw(&root, cx);
        written.clear();
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let days = live.machines.token_days.as_mut().expect("the days of `home`");
            let first = TokenDay(token_day_of(now() - 360. * DAY), 80_000);
            days.get_mut("m1").expect("the machine of `home`").push(first);
        });
        redraw(&root, cx);
        for line in ["過去1年で 10.7万 トークン", "8万"] {
            assert!(written.drew(line), "{line}");
        }
    }

    /// The home with one session, s1, of `status`, and the height of its card.
    fn card_height(root: &Entity<Root>, cx: &mut VisualTestContext, status: &str) -> f32 {
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![
                serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "sessions": [{
                    "sessionId": "s1", "cwd": "/repo", "managed": true, "status": status, "model": "Opus 5.5",
                    "waitingFor": (status == "waiting").then_some("permission prompt")
                }]}))
                .unwrap(),
            ]
            .into();
        });
        redraw(root, cx);
        cx.debug_bounds("home-card-s1")
            .expect("the card is drawn")
            .size
            .height
            .into()
    }

    // 4rtofl/Gasho.Epic#1753: the badge says the state, and no line under it says it again.
    #[test]
    fn a_card_that_waits_or_that_an_error_stopped_has_no_line_of_its_state() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, false);
        let idle = card_height(&root, cx, "idle");
        assert!(cx.debug_bounds("status-failed").is_none());
        assert_eq!(card_height(&root, cx, "waiting"), idle);

        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.apply(gasho_gpui::state::HubToClient::Event {
                event: MachineHookEvent {
                    machine: "m1".into(),
                    session_id: "s1".into(),
                    event: "StopFailure".into(),
                    ..Default::default()
                },
            });
        });
        assert_eq!(card_height(&root, cx, "idle"), idle);
        assert!(cx.debug_bounds("status-failed").is_some(), "its badge says 「エラー」");
    }

    #[test]
    fn the_tile_of_the_days_is_titled_by_what_it_shows() {
        let mut app = TestAppContext::single();
        let (_, cx) = home(&mut app, false);
        assert!(cx.debug_bounds("home-titled-トークンの使用量").is_some());
    }

    // 4rtofl/Gasho.Epic#1820: the card pressed took the focus, and is not drawn on the session's screen.
    #[test]
    fn the_window_takes_its_keys_right_after_a_card_is_pressed() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        cx.simulate_resize(size(px(1280.), px(3000.)));
        card_height(&root, cx, "idle");
        let at = card(cx, "home-card-s1").center();
        cx.simulate_click(at, gpui::Modifiers::none());
        assert!(root.read_with(
            cx,
            |root, _| matches!(&root.screen, Screen::Connected(live) if !home_shown(live))
        ));
        cx.simulate_keystrokes("ctrl-k");
        assert!(root.read_with(cx, |root, _| root.palette.is_some()));
    }

    // gasho-web's `focus-visible:ring-2` on a number tile, in place of `TILE`'s ring: only where a key gave it the focus.
    #[test]
    fn a_number_tile_is_keyed_only_by_a_key_s_focus() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, false);
        let keyed = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            root.update_in(cx, |root, window, cx| root.keyed_tiles(window, cx))
        };
        assert!(keyed(cx).is_empty());
        // Tab from the handle of the tile before.
        root.update_in(cx, |root, window, cx| {
            window.focus(&root.home_tiles.focus["idle"].handle, cx);
        });
        cx.simulate_keystrokes("tab");
        assert_eq!(keyed(cx), ["sent"]);
        // Given the focus after a click.
        let tokens = cx.debug_bounds("stat-card-tokens").expect("the tile is drawn");
        cx.simulate_mouse_down(tokens.center(), MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_up(tokens.center(), MouseButton::Left, gpui::Modifiers::none());
        root.update_in(cx, |root, window, cx| {
            window.focus(&root.home_tiles.cards["tokens"].handle, cx);
        });
        assert!(keyed(cx).is_empty(), "a click gave it the focus");
    }

    #[test]
    fn the_sessions_show_all_and_fewer_and_tab_reaches_their_cards_and_the_operations() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let sessions: Vec<_> = (0..11)
                .map(|i| json!({"sessionId": format!("s{i}"), "cwd": "/repo", "managed": true, "status": "idle"}))
                .collect();
            live.machines.list = vec![
                serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions}))
                    .unwrap(),
            ]
            .into();
            // One of a session still there, which opens it, and one of a session gone, which is no button.
            live.machines.operations = [("s3", 2.), ("ended", 1.)]
                .map(|(session, at)| MachineHookEvent {
                    machine: "m1".into(),
                    session_id: session.into(),
                    event: "Gasho:session.input".into(),
                    at: now() - at * 60_000.,
                    summary: Some("hi".into()),
                    ..Default::default()
                })
                .into();
            cx.notify();
        });
        cx.run_until_parked();
        let stops = |root: &Entity<Root>, cx: &mut VisualTestContext, tile: &'static str| {
            root.read_with(cx, |root, _| root.home_tiles.buttons.borrow().of(tile).to_vec())
        };
        let focused_at = |root: &Entity<Root>, cx: &mut VisualTestContext, tile: &'static str| {
            let stops = stops(root, cx, tile);
            root.update_in(cx, |_, window, _| {
                stops.iter().position(|f| f.handle.is_focused(window))
            })
        };
        // 9 cards and 「すべて表示（11）」.
        assert_eq!(stops(&root, cx, "sessions").len(), 10);
        assert_eq!(stops(&root, cx, "operations").len(), 1);
        assert_eq!(stops(&root, cx, HEADER).len(), 1);

        // From the handle of the tile before, Tab comes to the cards, one after another, then the button.
        root.update_in(cx, |root, window, cx| {
            window.focus(&root.home_tiles.focus["sent"].handle, cx)
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        assert_eq!(focused_at(&root, cx, "sessions"), Some(0));
        for _ in 0..9 {
            cx.simulate_keystrokes("tab");
        }
        assert_eq!(focused_at(&root, cx, "sessions"), Some(9));
        // Ringed as Chromium rings a button the keys brought the focus to.
        redraw(&root, cx);
        assert!(super::super::focus_ring::drawn::last_outline());

        // Enter shows them all, and the button stays where the focus is, reading 「少なく表示」.
        cx.simulate_keystrokes("enter");
        assert!(root.read_with(cx, |root, _| root.home_tiles.all_sessions));
        assert_eq!(stops(&root, cx, "sessions").len(), 12);
        assert_eq!(focused_at(&root, cx, "sessions"), Some(11));
        // Space shows fewer again.
        cx.simulate_keystrokes("space");
        assert!(!root.read_with(cx, |root, _| root.home_tiles.all_sessions));
        assert_eq!(stops(&root, cx, "sessions").len(), 10);

        // Enter on a card opens its session.
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(focused_at(&root, cx, "sessions"), Some(8));
        cx.simulate_keystrokes("enter");
        assert_eq!(
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.route.clone(),
                _ => panic!("expected connected screen"),
            }),
            Route::Session {
                machine: "m1".into(),
                session_id: "s8".into()
            }
        );
        cx.update(|_, cx| cx.quit());
    }

    // A session's screen operations in a row (the trial feature senju) are one row, which opens and closes; each call in
    // it opens the session.
    // gasho-web's `main`, whose `scrollTop` goes back to 0 as `pageOf(route)` changes: the home and the devices'
    // screen open at their tops again once another page showed, and stay where they are scrolled meanwhile.
    #[test]
    fn the_home_and_the_devices_open_at_their_tops_after_another_page() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        cx.simulate_resize(gpui::size(px(1280.), px(300.)));
        redraw(&root, cx);
        let down = gpui::point(px(0.), px(-120.));
        let at = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                (root.home_scroll.offset().y, root.devices.scroll.offset().y)
            })
        };
        root.update(cx, |root, _| root.home_scroll.set_offset(down));
        redraw(&root, cx);
        assert_eq!(at(&root, cx).0, px(-120.), "kept while the home shows");

        root.update(cx, |root, cx| root.go(Route::Devices, cx));
        redraw(&root, cx);
        root.update(cx, |root, _| root.devices.scroll.set_offset(down));
        redraw(&root, cx);
        assert_eq!(at(&root, cx).1, px(-120.), "kept while the devices show");

        root.update(cx, |root, cx| root.go(Route::Home, cx));
        redraw(&root, cx);
        assert_eq!(at(&root, cx).0, px(0.), "the home, from its top");
        root.update(cx, |root, cx| root.go(Route::Devices, cx));
        redraw(&root, cx);
        assert_eq!(at(&root, cx).1, px(0.), "the devices, from their top");
    }

    // gasho-web's `p-4 md:p-6` round the home: 16px in a window narrower than 768px, 24px from there, by the window's
    // width (the media query), not the page's. Its columns (`@container/home`) share what is left inside it.
    #[test]
    fn the_home_is_16px_in_from_its_page_below_768px_and_24px_from_there() {
        // The window's width, the padding, and the columns of the tiles in what is left.
        for (width, padding, columns) in [(720., 16., 3.), (767., 16., 3.), (768., 24., 2.), (1280., 24., 4.)] {
            let mut app = TestAppContext::single();
            let (root, cx) = home(&mut app, true);
            cx.simulate_resize(gpui::size(px(width), px(900.)));
            redraw(&root, cx);
            redraw(&root, cx);
            let page = cx.debug_bounds("home").expect("the home is drawn");
            let content = cx.debug_bounds("home-content").expect("its content is drawn");
            let header = cx.debug_bounds("home-header").expect("its header is drawn");
            let busy = cx.debug_bounds("home-tile-busy").expect("a number tile is drawn");
            let padding = px(padding);
            assert_eq!(content.origin, page.origin, "{width}");
            assert_eq!(
                (header.left() - content.left(), header.top() - content.top()),
                (padding, padding),
                "{width}"
            );
            assert_eq!(busy.left(), header.left(), "{width}");
            // On half pixels.
            let column = (page.size.width - padding * 2. - px(GAP) * (columns - 1.)) / columns;
            assert!(
                (busy.size.width - column).abs() <= px(0.5),
                "{width}: {busy:?}, {column:?} wide"
            );
        }
    }

    // 4rtofl/Gasho.Epic#1239 (V2), as the browser's `line-clamp-2` of what a notification says in gasho-web. Nothing
    // else of the notifications is cut, in the smallest window either.
    #[test]
    fn what_a_notification_says_past_two_lines_is_cut_with_an_ellipsis_and_nothing_else_is() {
        const SHORT: &str = "直しました";
        let long = "ログインの画面を直し、試験を足しました。".repeat(40);
        for window in [size(px(1280.), px(800.)), size(px(720.), px(480.))] {
            let written = std::sync::Arc::new(Written::default());
            let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
            let (root, cx) = home(&mut app, true);
            cx.simulate_resize(window);
            let at = now() - 5.5 * HOUR;
            let show = |notifications: &[(&str, &str)], cx: &mut VisualTestContext| {
                let notifications = notifications
                    .iter()
                    .map(|(id, body)| {
                        serde_json::from_value(json!({
                            "id": id, "machine": "m1", "sessionId": "s1", "at": at, "kind": "done",
                            "title": "終わりました", "body": body
                        }))
                        .unwrap()
                    })
                    .collect();
                root.update(cx, |root, _| {
                    root.chat_text_size = gasho_gpui::config::CHAT_TEXT_MAX;
                    let Screen::Connected(live) = &mut root.screen else {
                        panic!("expected connected screen");
                    };
                    live.machines.notifications = notifications;
                });
                redraw(&root, cx);
            };
            show(&[], cx);
            show(&[("n1", SHORT), ("n2", &long)], cx);
            assert!(cx.debug_bounds("notification-n2").is_some(), "the cards are drawn");
            assert!(written.cut(&long), "{window:?}");
            let time = relative_time(at, now());
            for whole in [
                SHORT,
                "終わりました",
                time.as_str(),
                "新しい通知はありません",
                "通知（2）",
                "すべて既読",
                "すべて表示",
            ] {
                assert!(!written.cut(whole), "{whole} in {window:?}");
            }
        }
    }

    // gasho-web's `<Tile className="px-2 pb-2">` of the notifications: 16px over the cards, as any tile's, and 8px at
    // their sides and under them, so that their titles have room.
    #[test]
    fn the_notifications_sit_8px_in_from_their_tile_s_sides_and_bottom() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.notifications = vec![
                serde_json::from_value(json!({
                    "id": "n1", "machine": "m1", "sessionId": "s1", "at": now(), "kind": "done", "title": "終わりました"
                }))
                .unwrap(),
            ];
            cx.notify();
        });
        redraw(&root, cx);
        let tile = cx.debug_bounds("home-tile-notifications").expect("the tile is drawn");
        let stack = cx.debug_bounds("home-notifications").expect("the stack is drawn");
        assert_eq!(
            (
                stack.top() - tile.top(),
                stack.left() - tile.left(),
                tile.right() - stack.right(),
                tile.bottom() - stack.bottom(),
            ),
            (px(16.), px(8.), px(8.), px(8.))
        );
    }

    /// Two notifications in a window lower than the page, and where their cards overlap.
    fn stacked_notifications(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, Point<Pixels>) {
        let (root, cx) = home(app, true);
        cx.simulate_resize(size(px(1280.), px(480.)));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.notifications = ["n1", "n2"]
                .map(|id| {
                    serde_json::from_value(json!({
                        "id": id, "machine": "m1", "sessionId": "s1", "at": now(), "kind": "done", "title": id
                    }))
                    .unwrap()
                })
                .to_vec();
        });
        redraw(&root, cx);
        // They come in, and then stay where they are.
        for _ in 0..2 {
            cx.executor().advance_clock(std::time::Duration::from_secs(3));
            redraw(&root, cx);
        }
        let middle = cx.debug_bounds("notification-n1").expect("the card is drawn").center();
        root.update(cx, |root, _| {
            root.home_scroll
                .set_offset(gpui::point(px(0.), (px(240.) - middle.y).min(px(0.))));
        });
        redraw(&root, cx);
        let (over, behind) = (card(cx, "notification-n1"), card(cx, "notification-n2"));
        let at = over.center();
        assert!(behind.contains(&at), "{behind:?} is behind {over:?}");
        assert!(at.y < px(480.), "{at:?} is in the window");
        (root, cx, at)
    }

    fn card(cx: &mut VisualTestContext, id: &'static str) -> gpui::Bounds<Pixels> {
        cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"))
    }

    // 4rtofl/Gasho.GPUI#872, 完了の条件 1.
    #[test]
    fn the_wheel_over_a_notification_scrolls_the_home() {
        let mut app = TestAppContext::single();
        let (root, cx, at) = stacked_notifications(&mut app);
        let offset = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.home_scroll.offset().y);
        let from = offset(cx);
        cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-30.))),
            ..Default::default()
        });
        assert_eq!(offset(cx), from - px(30.));
    }

    // 4rtofl/Gasho.GPUI#872, 完了の条件 2.
    #[test]
    fn only_the_notification_over_the_others_is_hovered_and_dragged_where_they_overlap() {
        use gpui::{Modifiers, MouseButton, point};

        let mut app = TestAppContext::single();
        let (root, cx, at) = stacked_notifications(&mut app);
        let ids = ["notification-n1", "notification-n2"];
        // Whether the border of each card is lit (neutral-700).
        let lit = |cx: &mut VisualTestContext| {
            let boxes = painted_boxes(cx);
            ids.map(|id| {
                let card = card(cx, id);
                let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
                let drawn = boxes.iter().find(|b| {
                    b.sides == [true; 4]
                        && near(b.bounds.left(), card.left())
                        && near(b.bounds.right(), card.right())
                        && near(b.bounds.top(), card.top())
                });
                drawn.unwrap_or_else(|| panic!("{id} is painted")).border == 0x404040ff
            })
        };
        assert_eq!(lit(cx), [false, false]);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(lit(cx), [true, false]);

        let from = ids.map(|id| card(cx, id).left());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        cx.simulate_mouse_move(at + point(px(20.), px(0.)), MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(ids.map(|id| card(cx, id).left()), [from[0] + px(20.), from[1]]);
        cx.simulate_mouse_up(at + point(px(20.), px(0.)), MouseButton::Left, Modifiers::none());
    }

    /// The left and the right of `words`, written in 11px in the middle of the box `id`.
    fn words_in(cx: &mut VisualTestContext, id: &'static str, words: &'static str) -> [Pixels; 2] {
        let middle = card(cx, id).center().x;
        let width = cx.update(|window, _| {
            let run = window.text_style().to_run(words.len());
            window
                .text_system()
                .shape_line(words.into(), px(11.), &[run], None)
                .width()
        });
        [middle - width / 2., middle + width / 2.]
    }

    // 4rtofl/Gasho.Epic#1818: gasho-web's `gap-3`, between buttons with neither a padding nor a border.
    #[test]
    fn the_words_of_the_buttons_over_the_notifications_are_12px_apart_and_clear_of_each_other_s_ring() {
        let mut app = TestAppContext::single();
        let (root, cx, _) = stacked_notifications(&mut app);
        let ring = |cx: &mut VisualTestContext| {
            redraw(&root, cx);
            let boxes = painted_boxes(cx);
            let ring = boxes
                .iter()
                .find(|b| b.sides == [true; 4] && b.border == 0x737373ff)
                .expect("the ring of the button a key gave the focus");
            (ring.bounds.left(), ring.bounds.right())
        };
        for label in ["すべて表示", "重ねる"] {
            let read_all = words_in(cx, "notifications-read-all", "すべて既読");
            let toggle = words_in(cx, "notifications-toggle", label);
            // gpui rounds the width of a text up to a whole pixel.
            let apart = toggle[0] - read_all[1];
            assert!((apart - px(12.)).abs() <= px(1.), "{apart:?}, beside 「{label}」");

            root.update_in(cx, |root, window, cx| {
                assert!(root.notifications.stops.focus_first(window, cx));
            });
            let (left, right) = ring(cx);
            assert!(left < read_all[0] && read_all[1] < right, "around 「すべて既読」");
            assert!(right <= toggle[0], "{right:?}, over 「{label}」 at {toggle:?}");
            cx.simulate_keystrokes("tab");
            let (left, right) = ring(cx);
            assert!(left < toggle[0] && toggle[1] < right, "around 「{label}」");
            assert!(read_all[1] <= left, "{left:?}, over 「すべて既読」 at {read_all:?}");

            // 「すべて表示」 pressed, it reads 「重ねる」.
            let toggle = card(cx, "notifications-toggle").center();
            cx.simulate_click(toggle, gpui::Modifiers::none());
            redraw(&root, cx);
        }
    }

    // 4rtofl/Gasho.Epic#1847: the notifications let nothing under them hear the pointer, the element the window draws
    // first either. egpui keeps which button the keys came to last, so that it was ringed again by a press.
    #[test]
    fn a_button_over_the_notifications_the_keys_left_has_no_ring_as_the_pointer_presses_it() {
        let mut app = TestAppContext::single();
        let (root, cx, _) = stacked_notifications(&mut app);
        let ringed = |cx: &mut VisualTestContext| {
            redraw(&root, cx);
            (painted_boxes(cx).iter()).any(|b| b.sides == [true; 4] && b.border == 0x737373ff)
        };
        root.update_in(cx, |root, window, cx| {
            assert!(root.notifications.stops.focus_first(window, cx));
        });
        assert!(ringed(cx), "a key came to 「すべて既読」");
        cx.simulate_keystrokes("tab");
        assert!(ringed(cx), "Tab came to 「すべて表示」");

        let toggle = card(cx, "notifications-toggle").center();
        let heading = gpui::point(card(cx, "home-notifications").left() + px(24.), toggle.y);
        cx.simulate_click(heading, gpui::Modifiers::none());
        assert!(!ringed(cx), "the focus left it");
        cx.simulate_click(toggle, gpui::Modifiers::none());
        assert!(!ringed(cx), "pressed with the pointer");

        cx.simulate_keystrokes("shift-tab");
        assert!(ringed(cx), "Shift+Tab came to 「すべて既読」");
    }

    /// The left of the card of a notification titled `title` 5 minutes ago, then its title, its time and its 「×」.
    fn notification_line(title: &str) -> (Pixels, [gpui::Bounds<Pixels>; 3]) {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.notifications = vec![
                serde_json::from_value(json!({
                    "id": "n1", "machine": "m1", "sessionId": "s1", "at": now() - 5. * 60_000., "kind": "done",
                    "title": title
                }))
                .unwrap(),
            ];
            cx.notify();
        });
        // The card has come in.
        for _ in 0..2 {
            cx.executor().advance_clock(std::time::Duration::from_secs(3));
            redraw(&root, cx);
        }
        let card = cx.debug_bounds("notification-n1").expect("the card is drawn");
        let parts = ["notification-title-n1", "notification-time-n1", "notification-read-n1"];
        (card.left(), parts.map(|part| cx.debug_bounds(part).expect(part)))
    }

    /// Laid out to the window's pixels, half of one here.
    fn near(got: Pixels, want: f32) {
        assert!((got - px(want)).abs() <= px(0.5), "{got:?}, not {want}px");
    }

    // gasho-web's notifications: `p-3` in a border of 1px, the icon of 16px and `gap-2.5`.
    #[test]
    fn a_notification_s_card_has_12px_around_what_it_holds() {
        let (card, [title, ..]) = notification_line("終わりました");
        near(title.left() - card, 1. + 12. + 16. + 10.);
    }

    // gasho-web's title is as wide as its words (`truncate`), the time after them (`shrink-0`).
    #[test]
    fn a_notification_s_time_comes_right_after_its_title() {
        let (_, [title, time, read]) = notification_line("終わりました");
        near(time.left() - title.right(), 8.);
        assert!(read.left() - time.right() > px(40.), "{time:?}, then {read:?}");

        let (_, [long, after, read]) = notification_line(&"とても長い題の通知".repeat(20));
        near(after.left() - long.right(), 8.);
        near(after.size.width, f32::from(time.size.width));
        assert!(after.right() <= read.left(), "{after:?}, then {read:?}");
    }

    // The operations of screens are senju's, Gasho Canary's.
    #[cfg(feature = "canary")]
    #[test]
    fn a_row_of_screen_operations_opens_and_its_calls_open_the_session() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![
                serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}
                ]}))
                .unwrap(),
            ]
            .into();
            live.machines.operations = [
                ("screenshot", 3., "A: 撮る → 済み"),
                ("click", 2., "A: 押す (1, 2) → 済み"),
                ("key", 1., "A: キー ctrl+s → 済み"),
            ]
            .map(|(command, at, summary)| MachineHookEvent {
                machine: "m1".into(),
                session_id: "s1".into(),
                event: format!("Gasho:screen.{command}"),
                at: now() - at * 60_000.,
                summary: Some(summary.into()),
                ..Default::default()
            })
            .into();
            cx.notify();
        });
        cx.run_until_parked();
        let stops = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.home_tiles.buttons.borrow().of("operations").to_vec())
        };
        let press = |root: &Entity<Root>, cx: &mut VisualTestContext, at: usize| {
            let focus = stops(root, cx)[at].clone();
            root.update_in(cx, |_, window, cx| window.focus(&focus.handle, cx));
            cx.run_until_parked();
            cx.simulate_keystrokes("enter");
            cx.run_until_parked();
        };
        // One row, closed.
        assert_eq!(stops(&root, cx).len(), 1);
        assert!(cx.debug_bounds("screen-calls").is_none());

        // Pressed, it lists the 3 calls under it, each a button; pressed again, it closes.
        press(&root, cx, 0);
        assert_eq!(stops(&root, cx).len(), 4);
        assert!(cx.debug_bounds("screen-calls").is_some());
        press(&root, cx, 0);
        assert_eq!(stops(&root, cx).len(), 1);
        assert!(cx.debug_bounds("screen-calls").is_none());

        // Its ▼ turns a quarter over 150ms as it closes (`transition-transform`, `-rotate-90`), from pointing down to
        // pointing right.
        let drawn_after = |root: &Entity<Root>, cx: &mut VisualTestContext, ms: u64| {
            cx.executor().advance_clock(std::time::Duration::from_millis(ms));
            redraw(root, cx);
        };
        press(&root, cx, 0);
        let key = root.read_with(cx, |root, _| root.home_tiles.screen_open.iter().next().cloned());
        let chevron = format!("screen-chevron-{}", key.expect("the open row"));
        let turned = |cx: &mut VisualTestContext, degrees: u32| {
            cx.debug_bounds(format!("{chevron}-turned-{degrees}").leak()).is_some()
        };
        drawn_after(&root, cx, 200);
        assert!(turned(cx, 90), "open");
        press(&root, cx, 0);
        assert!(!turned(cx, 0), "not at once");
        drawn_after(&root, cx, 75);
        assert!(!turned(cx, 90) && !turned(cx, 0), "on its way");
        drawn_after(&root, cx, 100);
        assert!(turned(cx, 0), "closed");

        // A call opens the session.
        press(&root, cx, 0);
        press(&root, cx, 2);
        assert_eq!(
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.route.clone(),
                _ => panic!("expected connected screen"),
            }),
            Route::Session {
                machine: "m1".into(),
                session_id: "s1".into()
            }
        );
        cx.update(|_, cx| cx.quit());
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(super) mod tile_sort_tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use gasho_gpui::config::{self, Config};
    use gpui::{Bounds, Entity, Modifiers, TestAppContext, VisualTestContext, point, size};

    use super::super::parts::window_for_test;
    use super::super::test_hub::temp_dir;
    use super::super::tests::root_for_test;
    use super::*;

    pub(in crate::ui) fn config_file() -> PathBuf {
        let path = temp_dir("home-tile-order").join("gpui.json");
        let config = Config {
            server: "http://127.0.0.1:7742".into(),
            device: None,
            chat_text_size: None,
            notify: None,
            sidebar: Default::default(),
            home_tile_order: Vec::new(),
            tab_order: Default::default(),
            panel_width: None,
            settings_open: Vec::new(),
            background_hidden: false,
            panel_flags: Default::default(),
            outside_dismissed: Default::default(),
            theme: Default::default(),
            picked_theme: None,
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
            ctrl_enter_send: false,
            language: None,
            plugin_kept: Default::default(),
            #[cfg(feature = "canary")]
            plugin_views: Default::default(),
        };
        config::save(&path, &config).unwrap();
        path
    }

    /// The home in a window 1400 wide, keeping the tiles' order in `path`.
    fn home<'a>(app: &'a mut TestAppContext, path: &Path) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.path = Ok(path.to_owned());
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.route = Route::Home;
            live.detail = None;
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        (root, cx)
    }

    /// Where the tile `id` is drawn.
    fn tile(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
        // gpui looks up only a `&'static str`.
        cx.debug_bounds(format!("home-tile-{id}").leak())
            .unwrap_or_else(|| panic!("{id} is not drawn"))
    }

    /// The middle of the handle of a tile drawn at `tile` (`h-5` at the middle of its top edge).
    fn handle(tile: Bounds<Pixels>) -> Point<Pixels> {
        point(tile.center().x, tile.top() + px(10.))
    }

    fn saved(path: &Path) -> Vec<String> {
        config::load(path).unwrap().unwrap().home_tile_order
    }

    fn kept(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<&'static str> {
        root.read_with(cx, |root, _| root.home_tiles.ids.clone())
    }

    fn dragging(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.read_with(cx, |root, _| root.home_tiles.sort.dragging())
    }

    /// The order the tiles show in while one is dragged.
    fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Vec<String>> {
        root.read_with(cx, |root, _| root.home_tiles.sort.order(&()).map(<[String]>::to_vec))
    }

    /// The tiles in their first order, with `id` moved to `to`.
    fn with(id: &str, to: usize) -> Vec<String> {
        let mut ids: Vec<String> = TILE_IDS
            .iter()
            .filter(|&&tile| tile != id)
            .map(|&tile| tile.to_owned())
            .collect();
        ids.insert(to, id.to_owned());
        ids
    }

    /// The order changes at most once every 60ms (gasho-web's `MOVE_INTERVAL`).
    fn after_a_move(cx: &mut VisualTestContext) {
        cx.executor().advance_clock(Duration::from_millis(60));
    }

    #[test]
    fn a_tile_dragged_by_its_handle_follows_the_pointer_while_the_others_make_room_and_stays_where_it_is_let_go() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, &path);
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let [busy, waiting, idle] = ["busy", "waiting", "idle"].map(|id| tile(cx, id));
        assert_eq!((busy.top(), busy.size), (idle.top(), idle.size));
        // Each tile fills its place in the grid, the wide and the tall as well.
        for id in TILE_IDS {
            assert_eq!(
                Some(tile(cx, id)),
                cx.debug_bounds(format!("home-slot-{id}").leak()),
                "{id}"
            );
        }
        assert!(cx.debug_bounds("home-tile-place").is_none());
        let grab = handle(busy);
        // Its `title` (ドラッグして移動) shows once the pointer has rested on it (gpui's 500ms).
        cx.simulate_mouse_move(grab, None, none);
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(cx.debug_bounds("tooltip").is_some());
        cx.simulate_mouse_down(grab, MouseButton::Left, none);
        // Not yet 4 pixels away: not dragged.
        cx.simulate_mouse_move(grab + point(px(3.), px(0.)), held, none);
        assert!(!dragging(&root, cx));

        // Over the right half of idle, and lower: it follows the pointer both ways, and goes after idle at once. On
        // whole pixels, which gpui draws it on.
        let to = point(idle.right() - px(10.), idle.center().y).map(|p| p.round());
        cx.simulate_mouse_move(to, held, none);
        assert!(dragging(&root, cx));
        assert_eq!(tile(cx, "busy").origin, busy.origin + (to - grab));
        assert_eq!(shown(&root, cx), Some(with("busy", 2)));
        // The others make room: waiting is laid out where busy was; the place busy will be dropped in, outlined, is
        // where idle was.
        let laid = root.read_with(cx, |root, _| root.home_tiles.sort.laid(&(), "waiting"));
        assert_eq!(laid, Some(busy));
        assert_eq!(cx.debug_bounds("home-tile-place"), Some(idle));

        // Let go: it is kept there, and springs from under the pointer into its place.
        cx.simulate_mouse_up(to, MouseButton::Left, none);
        assert!(!dragging(&root, cx));
        assert_eq!(saved(&path), with("busy", 2));
        assert_eq!(kept(&root, cx), with("busy", 2));
        cx.executor().advance_clock(Duration::from_millis(1000));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(tile(cx, "busy"), idle);
        assert_eq!(tile(cx, "waiting"), busy);
        assert_eq!(tile(cx, "idle"), waiting);
        assert!(cx.debug_bounds("home-tile-place").is_none());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// The tile `id` moved by `key` from its handle.
    fn tile_key(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str, key: &'static str) {
        let key = gpui::Keystroke::parse(key).unwrap();
        root.update(cx, |root, cx| root.home_tile_key(id, &key, cx));
    }

    // 4rtofl/Gasho.Epic#525: a tile's handle moves it by the arrows one place back or on, and by Home and End to the
    // first and last places; at the ends it stays, and with a modifier nothing moves.
    #[test]
    fn the_keys_move_a_tile_one_place_or_to_an_end_and_stop_at_the_ends() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, &path);
        let last = TILE_IDS.len() - 1;
        let first = TILE_IDS[0];
        for (key, to) in [
            ("left", 0),
            ("up", 0),
            ("right", 1),
            ("down", 2),
            ("left", 1),
            ("up", 0),
            ("end", last),
            ("right", last),
            ("down", last),
            ("home", 0),
            ("shift-end", 0),
            ("ctrl-right", 0),
            ("alt-down", 0),
            ("enter", 0),
        ] {
            tile_key(&root, cx, first, key);
            assert_eq!(kept(&root, cx), with(first, to), "{key}");
        }
        assert_eq!(saved(&path), Vec::<String>::new(), "back in the first order");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#525: a tile moved to its own place, or past the last, changes nothing and saves nothing.
    #[test]
    fn a_tile_is_not_moved_to_its_own_place_or_past_the_last() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, &path);
        let id = TILE_IDS[1];
        for to in [1, TILE_IDS.len(), TILE_IDS.len() + 3] {
            let moved = root.update(cx, |root, cx| root.move_home_tile(id, to, cx));
            assert!(!moved, "to {to}");
            assert_eq!(kept(&root, cx), TILE_IDS);
        }
        assert_eq!(saved(&path), Vec::<String>::new());
        assert!(root.update(cx, |root, cx| root.move_home_tile(id, 0, cx)));
        assert_eq!(kept(&root, cx), with(id, 0));
        assert_eq!(saved(&path), with(id, 0));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#525: the tiles are saved in their order, unless it is the first one, which leaves nothing
    // saved; putting them back brings the first order, and the order saved goes.
    #[test]
    fn the_first_order_is_saved_as_none_and_putting_the_tiles_back_forgets_the_order_saved() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, &path);
        let last = TILE_IDS.len() - 1;
        assert!(root.update(cx, |root, cx| root.move_home_tile(TILE_IDS[0], last, cx)));
        assert_eq!(saved(&path), with(TILE_IDS[0], last));
        assert!(root.update(cx, |root, cx| root.move_home_tile(TILE_IDS[0], 0, cx)));
        assert_eq!(kept(&root, cx), TILE_IDS);
        assert_eq!(saved(&path), Vec::<String>::new(), "the first order");

        assert!(root.update(cx, |root, cx| root.move_home_tile(TILE_IDS[1], last, cx)));
        assert_eq!(saved(&path), with(TILE_IDS[1], last));
        cx.update(|window, cx| root.update(cx, |root, cx| root.reset_home_tiles(window, cx)));
        assert_eq!(kept(&root, cx), TILE_IDS);
        assert_eq!(saved(&path), Vec::<String>::new(), "put back");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_order_follows_where_the_tiles_were_when_one_was_lifted_and_esc_puts_it_back() {
        let path = config_file();
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, &path);
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        let [busy, waiting, idle] = ["busy", "waiting", "idle"].map(|id| tile(cx, id));
        cx.simulate_mouse_down(handle(busy), MouseButton::Left, none);
        let over_waiting = point(waiting.right() - px(10.), waiting.center().y);
        cx.simulate_mouse_move(over_waiting, held, none);
        assert_eq!(shown(&root, cx), Some(with("busy", 1)));
        // Over the gap between idle and the next: nothing new.
        after_a_move(cx);
        let gap = point(idle.right() + px(8.), idle.center().y);
        cx.simulate_mouse_move(gap, held, none);
        assert_eq!(shown(&root, cx), Some(with("busy", 1)));
        // Over the right half of where busy was when it was lifted, the right half of waiting as laid out now: back in
        // its place.
        after_a_move(cx);
        let over_its_own = point(busy.right() - px(10.), busy.center().y);
        cx.simulate_mouse_move(over_its_own, held, none);
        assert_eq!(shown(&root, cx), Some(with("busy", 0)));
        // Esc: nothing is dragged, and the button's release keeps nothing.
        after_a_move(cx);
        cx.simulate_mouse_move(over_waiting, held, none);
        assert_eq!(shown(&root, cx), Some(with("busy", 1)));
        cx.simulate_keystrokes("escape");
        assert!(!dragging(&root, cx));
        assert_eq!(shown(&root, cx), None);
        cx.simulate_mouse_up(over_waiting, MouseButton::Left, none);
        assert_eq!(saved(&path), Vec::<String>::new());
        assert_eq!(kept(&root, cx), TILE_IDS);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}

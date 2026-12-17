// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home screen as gasho-web's `views/home.tsx` draws it: a bento grid of tiles. The sessions by state and the
//! instructions sent lately as number tiles, the sessions as the largest tile, the notifications beside it, the tokens
//! used (the last 24 hours, by kind, and a year of days as a heatmap), then the latest operations, the working servers
//! and their memory. As many columns as the home's width holds, from two to five.

use crate::ui::theme::rgb;
use crate::ui::theme::{NEUTRAL_100, NEUTRAL_700, Tint};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use gasho_gpui::bulk_update::daemon_update_to;
use gasho_gpui::config;
use gasho_gpui::dashboard::{
    self, MemoryLevel, OperationRow, SCREEN_OPERATIONS_ICON, StatusSummary, TokenTrend, Trend, compact, home_order,
    memory_meter, operation_icon, operation_text, recent_operations, sent_trend, session_label, share, summary_of,
    token_day_of, token_trend_of, usage_total, waiting_text,
};
use gasho_gpui::local_time;
use gasho_gpui::motion::Tween;
use gasho_gpui::notification_stack::{self, Drag, STACK_OFFSET, Target, step, targets};
use gasho_gpui::state::{
    GashoNotification, LatestVersions, MachineHookEvent, MachineInfo, MachineList, Machines, PROMPT_TOOLS, SENJU,
    SessionInfo, SessionStatus, TokenDay,
};
use gasho_gpui::usage::relative_time;
use gasho_gpui::worktree::basename;
use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, Context, CursorStyle, FontWeight, Hsla, Keystroke, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, Rgba, SharedString, Window, canvas, div, prelude::*, px, relative,
    rgba,
};

use super::anim::{self, GroupHoverExt, HoverColorsExt, Hovered, Slots, Transition, TransitionExt, mix_oklab};
use super::badge;
use super::focus_ring::{self, FocusRingExt};
use super::heatmap::activity_heatmap;
use super::icons::icon;
use super::screens::{self, SenjuOps};
use super::scrollbar::ScrollbarsExt;
use super::sortable::{Mode, Sorter};
use super::stat_card::{self, CHART_BLUE, CardTrend, StatCard, stat_card, tile_surface};
use super::theme::{
    AMBER, AMBER_300, AMBER_400, EMERALD, FOREGROUND, MUTED_FG, NEUTRAL_400, PRIMARY, PRIMARY_FG, RADIUS_2XL,
    RADIUS_LG, RADIUS_XL, RING, SURFACE, TwShadow, TwText, VIOLET, VIOLET_200, alpha, with_ring,
};
use super::theme::{CYAN, CYAN_200, NEUTRAL_200, NEUTRAL_500, NEUTRAL_600, NEUTRAL_800};
use super::tooltip;
use super::{LaunchPlacement, Live, Root, Route, Screen, ScrollFocus, launcher};

/// The meters of the number tiles: the state's share of the sessions, in the colors of its dot elsewhere.
const METER_AMBER: u32 = 0xf59e0b;
const METER_EMERALD: u32 = 0x10b981;
/// A meter's fill as its share changes (`transition-[width] duration-500`, `stat-card.tsx`, `memory-meters.tsx`).
const METER: Tween = Tween::TRANSITION.lasting(500);
const GAP: f32 = 16.;
/// The home's content is at most this wide (`max-w-7xl`), with 24 around it.
const MAX_WIDTH: f32 = 1280.;
const PADDING: f32 = 24.;
/// Sessions shown before "すべて表示".
const SESSIONS_SHOWN: usize = 9;
const OPERATIONS_SHOWN: usize = 6;
/// The most an open row of screen operations lists before it scrolls (`max-h-72`).
const SCREEN_CALLS_HEIGHT: f32 = 288.;

/// The kinds of tokens, in the order and colors of gasho-web's validated palette.
const TOKEN_KINDS: [(&str, u32); 4] = [
    ("入力", 0x3987e5),
    ("出力", 0xd95926),
    ("キャッシュへの書き込み", 0x199e70),
    ("キャッシュからの読み込み", 0xc98500),
];

const TILE_IDS: [&str; 12] = [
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

const HEATMAP: &str = "token-heatmap";

/// The tiles that take the focus themselves, before the handle they are moved by: the number tiles with a trend, and
/// the heatmap.
const FOCUSED_TILES: [&str; 3] = ["sent", "tokens", HEATMAP];

pub(super) struct TileOrder {
    ids: Vec<&'static str>,
    focus: HashMap<&'static str, ScrollFocus>,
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
        Self {
            ids: arrange_tiles(&TILE_IDS, saved),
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
        if cached.version != machines.version() {
            cached.version = machines.version();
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

fn arrange_tiles<'a>(defaults: &[&'a str], saved: &[String]) -> Vec<&'a str> {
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

/// The home's content width when the right of the window is `main` wide.
pub fn content_width(main: f32) -> f32 {
    main.min(MAX_WIDTH) - 2. * PADDING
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
#[derive(Clone, Copy)]
enum Size {
    Stat,
    Small,
    Medium,
    Large,
}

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

fn white(alpha: u8) -> Rgba {
    rgba(0xffffff00 | alpha as u32)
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
    let width = content_width(main_width);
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

    let header = div()
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("ホーム"))
                .child(div().tw_text_sm().text_color(MUTED_FG()).child(format!(
                    "{} 台の working server・{} セッション",
                    machines.len(),
                    rows.len()
                ))),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .when(root.home_tiles.ids != TILE_IDS, |b| {
                    b.child(
                        div()
                            .id("home-reset-order")
                            .hover_group("home-reset-order")
                            .track_focus(&root.home_tiles.reset.handle)
                            .track_scroll(&root.home_tiles.reset.layout)
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .rounded(px(RADIUS_LG))
                            .px(px(10.))
                            .py(px(6.))
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .cursor_pointer()
                            .hover_now(|b| b.text_color(FOREGROUND()))
                            .focus(|b| b.bg(SURFACE()).text_color(FOREGROUND()))
                            .child({
                                let lit = root.home_tiles.reset.handle.is_focused(window);
                                icon("rotate-ccw", 16., rgb(if lit { FOREGROUND() } else { MUTED_FG() }))
                                    .group_hover_now("home-reset-order", |s| s.text_color(FOREGROUND()))
                            })
                            .child("並びを元に戻す")
                            .tooltip(tooltip::text("タイルを最初の並びに戻します"))
                            .on_click(cx.listener(|this, _, window, cx| this.reset_home_tiles(window, cx)))
                            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                                if !event.keystroke.modifiers.modified()
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    this.reset_home_tiles(window, cx);
                                    cx.stop_propagation();
                                }
                            })),
                    )
                })
                .when(launch.is_none(), |b| {
                    let focus = buttons.borrow_mut().button(HEADER, "launch".into(), cx);
                    b.child(focusable_button(
                        div()
                            .id("home-launch")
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
                            .hover_now(|b| b.opacity(0.9))
                            .child(icon("plus", 16., PRIMARY_FG()))
                            .child("新しいセッション"),
                        &focus,
                        |this, _, cx| this.new_session(LaunchPlacement::Home, cx),
                        cx,
                    ))
                }),
        );

    let wide = window.viewport_size().width >= px(stat_card::NARROW);
    let reduced = anim::motion_reduced(cx);
    let stat = |label: &'static str, name: &'static str, count: &dashboard::StateCount, color: u32| {
        stat_card(
            StatCard {
                label,
                icon: name,
                value: count.count as u64,
                format: stat_card::tenths,
                value_color: (label == "確認待ち" && count.count > 0).then_some(AMBER_400),
                period: count.names.clone().into(),
                meter: Some((summary.online, color)),
                trend: None,
            },
            wide,
            reduced,
        )
    };
    let offset = local_time::offset_seconds((now / 1000.) as i64);
    let keyed = root.keyed_tiles(window, cx);
    let card_trend = |id: &'static str, steps: Vec<u64>, labels: Vec<String>, previous: Option<u64>| CardTrend {
        steps,
        labels,
        previous,
        previous_label: "前の24時間と比べて",
        focus: root.home_tiles.cards[id].clone(),
        keyed: keyed.contains(&id),
    };
    // Each 2 hours of the last 24, to the minute; of the tokens', from the hour 23 hours before this one.
    let sent_from = now - 24. * HOUR;
    let sent_labels = (0..sent.steps.len())
        .map(|i| {
            let at = |i: usize| local_time::clock_time(sent_from + i as f64 * 2. * HOUR, offset);
            format!("{}〜{}", at(i), at(i + 1))
        })
        .collect();
    let tokens_from = (now / HOUR).floor() * HOUR - 23. * HOUR;
    let token_labels = (0..tokens.steps.len())
        .map(|i| {
            let at = |i: usize| local_hour(tokens_from + i as f64 * 2. * HOUR, offset);
            format!("{}時〜{}時", at(i), at(i + 1))
        })
        .collect();
    // Each tile's size, whether it is as high as its content rather than its row (gasho-web's `fit`), its id and itself.
    let mut tiles: Vec<(Size, bool, &'static str, AnyElement)> = vec![
        (
            Size::Stat,
            false,
            "busy",
            stat("作業中", "zap", &summary.busy, METER_AMBER),
        ),
        (
            Size::Stat,
            false,
            "waiting",
            stat("確認待ち", "hand", &summary.waiting, METER_AMBER),
        ),
        (
            Size::Stat,
            false,
            "idle",
            stat("待機中", "moon", &summary.idle, METER_EMERALD),
        ),
        (
            Size::Stat,
            false,
            "sent",
            stat_card(
                StatCard {
                    label: "送った指示",
                    icon: "send",
                    value: sent.total,
                    format: stat_card::tenths,
                    value_color: None,
                    period: "過去24時間".into(),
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
        tile(Some(("layers", "セッション")))
            .child(render_sessions(
                rows,
                now,
                tile_inner(Size::Large),
                live.machines.received,
                &root.parts.root_motion,
                root.home_tiles.all_sessions,
                live.machines.beta_enabled(PROMPT_TOOLS),
                live.machines.beta_enabled(SENJU).then_some(&live.senju),
                buttons,
                cx,
            ))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        true,
        "notifications",
        tile(None)
            .child(render_notifications(
                &unread,
                &root.notifications,
                now,
                tile_inner(Size::Small),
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
                label: "トークン",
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
    tiles.push((
        Size::Medium,
        false,
        "token-breakdown",
        tile(Some(("cpu", "トークンの内訳（過去24時間）")))
            .child(render_breakdown(&tokens, tile_inner(Size::Medium)))
            .into_any_element(),
    ));
    tiles.push((
        Size::Large,
        false,
        HEATMAP,
        tile(Some(("calendar-days", "トークンのヒートマップ")))
            .child(render_heatmap(live, now, |days, end| {
                activity_heatmap(days, end, root.home_tiles.cards[HEATMAP].clone(), reduced)
            }))
            .into_any_element(),
    ));
    tiles.push((
        Size::Medium,
        false,
        "operations",
        tile(Some(("circle-dot", "最近の操作")))
            .child(render_operations(live, &root.home_tiles.screen_open, now, buttons, cx))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        false,
        "machines",
        tile(Some(("server", "working server")))
            .child(render_machines(machines, live.machines.latest.as_ref(), now))
            .into_any_element(),
    ));
    tiles.push((
        Size::Small,
        false,
        "memory",
        tile(Some(("memory-stick", "メモリ")))
            .child(render_memory(live))
            .into_any_element(),
    ));

    // While a tile is dragged, in the order it would be dropped in (gasho-web's `preview`).
    let sort = &root.home_tiles.sort;
    sort.scroll_in(&root.home_scroll);
    let shown = match sort.order(&()) {
        Some(order) => arrange_tiles(&TILE_IDS, order),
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
                        this.notifications.focused = None;
                        this.press_home_tile(id, event.position);
                        cx.notify();
                    }),
                )
                .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                    this.home_tile_key(id, &event.keystroke, cx);
                }))
                .tooltip(tooltip::text("ドラッグして移動（矢印キーでも動かせます）"))
                // `dark:hover:bg-white/[0.06] dark:hover:text-neutral-200`, over `transition-[color,background-color]`.
                .hover_along(|grip, along| {
                    let color = mix_oklab(NEUTRAL_500().into(), NEUTRAL_200().into(), along);
                    grip.bg(mix_oklab(
                        alpha(0xffffff, 0).into(),
                        alpha(0xffffff, 0x0f).into(),
                        along,
                    ))
                    .child(icon("grip-horizontal", 16., color))
                })
                // `dark:focus-visible:ring-white/40`.
                .focus_ring(Some(&focus.handle))
                .ring_color(alpha(0xffffff, 0x66));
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
                        TwShadow::Xl2.colored(alpha(0x000000, 0x80)),
                        1.,
                        alpha(0xffffff, 0x33),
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
                            .border_color(alpha(0xffffff, 0x33)),
                    )
                })
                .child(sort.item((), id, generation, body))
        }));
    div()
        .id("home")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&root.home_scroll)
        .child(
            div()
                .w_full()
                .max_w(px(MAX_WIDTH))
                .mx_auto()
                .p(px(PADDING))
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
                        cx,
                    )
                    .into_any_element()
                }))
                // Kept under a dialog, with its own fields: drawn as it was, reached by nothing.
                .children(live.home_kept.as_ref().filter(|_| launch.is_none()).map(|kept| {
                    let inputs = root.kept_home_inputs();
                    launcher::render_home(live, kept, &inputs, None, &root.parts.root_motion, cx).into_any_element()
                }))
                .child(grid),
        )
        .scrollbars()
        .handle(&root.home_scroll)
}

/// A tile under its title, if it has one.
fn tile(title: Option<(&'static str, &'static str)>) -> gpui::Div {
    tile_surface().p_4().when_some(title, |b, (name, title)| {
        b.child(
            div()
                .mb_3()
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(NEUTRAL_100())
                .child(icon(name, 16., NEUTRAL_500()))
                .child(title),
        )
    })
}

/// The fill of a meter, `share` of its track, which moves as the share changes.
pub(super) fn meter_fill(id: SharedString, share: f32, color: impl Tint) -> Transition<gpui::Div> {
    div()
        .debug_selector(|| id.to_string())
        .h_full()
        .rounded_full()
        .bg(color.tint())
        .with_transition(id, share, METER, |fill, share| fill.w(relative(share)))
}

/// A state as a session card shows it, laid out `over` [`Root`]'s layer: gasho-web's `StatusBadge`, or "オフライン" while
/// the working server is not connected.
fn status_badge(machine: &MachineInfo, s: &SessionInfo, over: &Slots) -> AnyElement {
    if !machine.connected {
        return div()
            .flex_none()
            .whitespace_nowrap()
            .child("オフライン")
            .into_any_element();
    }
    let ping = SharedString::from(format!("home-ping-{}-{}", machine.id, s.session_id));
    badge::status_badge(ping, s, over)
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

#[allow(clippy::too_many_arguments)]
fn render_sessions<'a>(
    rows: impl ExactSizeIterator<Item = (&'a MachineInfo, &'a SessionInfo)>,
    now: f64,
    width: f32,
    received: bool,
    over: &Slots,
    all: bool,
    fast: bool,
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
            .border_color(white(0x1a))
            .child(div().tw_text_sm().text_color(MUTED_FG()).child(if received {
                "Gasho から起動したセッションはまだありません。"
            } else {
                "一覧を待っています…"
            }))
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
                    .border_color(white(0x1a))
                    .tw_text_sm()
                    .cursor_pointer()
                    .hover_now(|b| b.border_color(white(0x38)))
                    .child(icon("rocket", 16., FOREGROUND()))
                    .child("セッションを起動する"),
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
                session_card(m, s, now, card_width, over, fast, strip, &focus, cx)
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
                            "少なく表示".to_owned()
                        } else {
                            format!("すべて表示（{count}）")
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

/// A session's card, with the Fast chip while the session uses it and `fast` (the Beta feature prompt-tools) is
/// enabled. With `strip` (the session's grants of Senjus' screens, the Beta feature senju), the card is a box with the
/// button that opens the session in it and the strip under it, whose buttons cannot be in that button (gasho-web's
/// `SessionCard`).
#[allow(clippy::too_many_arguments)]
fn session_card(
    machine: &MachineInfo,
    s: &SessionInfo,
    now: f64,
    width: f32,
    over: &Slots,
    fast: bool,
    strip: Option<AnyElement>,
    focus: &ScrollFocus,
    cx: &Context<Root>,
) -> AnyElement {
    let waiting = machine.connected && s.status == SessionStatus::Waiting;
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
    let muted = MUTED_FG();
    // `rounded-xl ring-1`, waiting in amber: of the card, or of the box round it and its strip.
    let face = |b: gpui::Stateful<gpui::Div>| {
        b.rounded(px(RADIUS_XL)).border_1().map(|b| {
            if waiting {
                b.bg(alpha(AMBER, 0x0f))
                    .border_color(alpha(AMBER, 0x66))
                    .hover_now(|b| b.border_color(alpha(AMBER, 0x99)))
            } else {
                b.bg(white(0x08))
                    .border_color(white(0x0f))
                    .hover_now(|b| b.bg(white(0x0d)).border_color(white(0x1f)))
            }
        })
    };
    let card = div()
        .id(SharedString::from(format!("card-{}-{}", machine.id, s.session_id)))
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
                .child(status_badge(machine, s, over))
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
        .when(waiting, |b| {
            b.child(div().tw_text_xs().text_color(rgb(AMBER_400)).child(waiting_text(s)))
        })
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
                    b.child(chip(model, white(0x0f), MUTED_FG()))
                })
                .when_some(s.effort.as_deref().and_then(effort_name), |b, effort| {
                    b.child(chip(effort, white(0x0f), MUTED_FG()))
                })
                .when(s.ultracode, |b| {
                    b.child(chip("Ultracode", alpha(VIOLET, 0x26), VIOLET_200))
                })
                .when(fast && s.fast, |b| b.child(chip("Fast", alpha(CYAN, 0x26), CYAN_200)))
                .when(s.pending_inputs > 0, |b| {
                    b.child(chip(
                        format!("送信待ち {}", s.pending_inputs),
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
                            .child(format!("{} トークン", compact(t))),
                    )
                })
                .when_some(s.cost_usd, |b, cost| {
                    b.child(
                        div()
                            .when(tokens.is_none(), |b| b.ml_auto())
                            .tabular_nums()
                            .child(format!("${cost:.2}")),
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
#[derive(Default)]
pub struct Notifications {
    /// 「すべて表示」 was pressed: every card is shown, one under another.
    expanded: bool,
    /// The card pressed, followed while the button is held.
    drag: Option<Drag>,
    /// What Tab reached.
    focused: Option<Target>,
    /// How the cards move: brought to the cards shown each time they are drawn.
    motion: RefCell<notification_stack::Motion>,
    /// Each card's height as tall as its content, once it was drawn so: for the places of those under it while spread.
    heights: Rc<RefCell<HashMap<String, f32>>>,
    /// Each card's height as last drawn, for it going out.
    drawn: Rc<RefCell<HashMap<String, f32>>>,
}

impl Notifications {
    /// Forgets how the cards moved, as the home is left: shown again, they come in again, as gasho-web's do once the
    /// home is mounted anew.
    pub(super) fn forget(&self) {
        self.motion.borrow_mut().forget();
        self.heights.borrow_mut().clear();
        self.drawn.borrow_mut().clear();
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
            || self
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
        let stops: Vec<ScrollFocus> = (self.home_tiles.ids != TILE_IDS)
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
        if let Some(at) = stops.iter().position(|focus| focus.handle.is_focused(window)) {
            let next = if m.shift { at.checked_sub(1) } else { Some(at + 1) };
            if let Some(focus) = next.and_then(|i| stops.get(i)) {
                focus.focus(None, &self.home_scroll, window, cx);
                return true;
            }
            window.focus(&self.focus, cx);
        }

        let edge = if m.shift {
            stops[stops.len() - 1].clone()
        } else {
            stops[0].clone()
        };
        // Continue into the tiles when the existing notification tab order runs out.
        self.notification_key(key, false, cx);
        if self.notifications.focused.is_none() {
            edge.focus(None, &self.home_scroll, window, cx);
        }
        true
    }

    fn home_tile_key(&mut self, id: &'static str, key: &Keystroke, cx: &mut Context<Self>) {
        if key.modifiers.modified()
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || self.sidebar.drawer
        {
            return;
        }
        let index = self.home_tiles.ids.iter().position(|&tile| tile == id).unwrap();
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
                self.set_home_tile_order(arrange_tiles(&TILE_IDS, &next), cx);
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
        if self.set_home_tile_order(TILE_IDS.to_vec(), cx) && self.home_tiles.reset.handle.is_focused(window) {
            window.focus(&self.focus, cx);
        }
    }

    fn set_home_tile_order(&mut self, order: Vec<&'static str>, cx: &mut Context<Self>) -> bool {
        if self.task.is_some() {
            return false;
        }
        let save = || -> Result<(), String> {
            let path = self.path.as_ref().map_err(Clone::clone)?;
            let mut saved = config::load(path)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "設定ファイルが見つかりません。".to_owned())?;
            saved.home_tile_order = if order == TILE_IDS {
                Vec::new()
            } else {
                order.iter().map(|&id| id.to_owned()).collect()
            };
            config::save(path, &saved).map_err(|e| e.to_string())
        };
        let result = save();
        cx.notify();
        if let Err(e) = result {
            self.notice = Some(format!("ホームの並びを保存できませんでした。{e}").into());
            return false;
        }
        self.home_tiles.ids = order;
        true
    }
}

/// The notifications' state and what the mouse and the keys do to them.
impl Root {
    fn toggle_notifications(&mut self, cx: &mut Context<Self>) {
        self.notifications.expanded = !self.notifications.expanded;
        cx.notify();
    }

    /// A pressed card stops across where it is, and is followed from there.
    fn press_notification(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let origin = self.notifications.motion.get_mut().hold(id, now).unwrap_or(0.);
        self.notifications.drag = Some(Drag::new(id, (f32::from(at.x), f32::from(at.y)), origin, now));
        cx.notify();
    }

    /// A card clicked opens its session, but not by the click that ends a drag.
    fn click_notification(
        &mut self,
        event: &ClickEvent,
        id: &str,
        machine: &str,
        session: &str,
        cx: &mut Context<Self>,
    ) {
        if let ClickEvent::Mouse(click) = event {
            let at = |p: Point<Pixels>| (f32::from(p.x), f32::from(p.y));
            if notification_stack::moved(at(click.down.position), at(click.up.position)) {
                return;
            }
        }
        self.open_notification(id, machine, session, cx)
    }

    /// Its × reads it, and the card under it is not clicked.
    fn dismiss_notification(&mut self, id: &str, cx: &mut Context<Self>) {
        self.mark_read(vec![id.to_owned()], cx);
        cx.stop_propagation();
    }

    /// The pressed card follows the pointer to the right.
    pub(super) fn drag_notification(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.notifications.drag.as_mut() else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.release_notification(cx);
            return;
        }
        let now = cx.background_executor().now();
        drag.move_to((f32::from(event.position.x), f32::from(event.position.y)), now);
        if drag.started {
            self.notifications.motion.get_mut().drag(&drag.id, drag.offset(), now);
            cx.notify();
        }
    }

    /// The card let go is thrown by its drag's inertia, as gasho-web's: let go still, it stays where it was left, and
    /// out of its constraints it is sprung back to their end. Let go far enough to the right, it is read, and goes out
    /// once gasho-hub says it is.
    pub(super) fn release_notification(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.notifications.drag.take() else {
            return;
        };
        let velocity = if drag.started { drag.velocity() } else { 0. };
        self.notifications
            .motion
            .get_mut()
            .throw(&drag.id, velocity, cx.background_executor().now());
        if drag.started && drag.dismisses() {
            self.mark_read(vec![drag.id], cx);
        }
        cx.notify();
    }

    /// Tab and Shift+Tab go between the notifications' button, cards and ×, Enter and Space press the one reached and
    /// Esc leaves them, while the home is shown and nothing else takes the keys (`typing`: a field has them). Whether the
    /// key was taken.
    pub(super) fn notification_key(&mut self, keystroke: &Keystroke, typing: bool, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let m = keystroke.modifiers;
        let key = keystroke.key.as_str();
        let pressed = matches!(key, "enter" | "space") && !m.modified();
        let tab = key == "tab" && !m.control && !m.alt && !m.platform && !m.function;
        if !(tab || pressed || key == "escape" && !m.modified())
            || !home_shown(live)
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || typing
        {
            return false;
        }
        let unread = unread_notifications(live);
        let shown = notification_stack::shown(unread.len(), self.notifications.expanded);
        let targets = targets(unread.iter().take(shown).map(|n| n.id.as_str()), unread.len());
        let focused = self.notifications.focused.clone().filter(|t| targets.contains(t));
        if tab {
            self.notifications.focused = step(&targets, focused.as_ref(), m.shift);
            cx.notify();
            return self.notifications.focused.is_some() || focused.is_some();
        }
        if key == "escape" {
            self.notifications.focused = None;
            cx.notify();
            return focused.is_some();
        }
        let open = |id: &str| {
            unread
                .iter()
                .find(|n| n.id == id)
                .map(|n| (n.machine.clone(), n.session_id.clone()))
        };
        match focused {
            Some(Target::ReadAll) => {
                let ids = unread.iter().map(|n| n.id.clone()).collect();
                self.notifications.focused = None;
                self.mark_read(ids, cx);
            }
            Some(Target::Toggle) => self.toggle_notifications(cx),
            Some(Target::Open(id)) => {
                if let Some((machine, session)) = open(&id) {
                    self.notifications.focused = None;
                    self.open_notification(&id, &machine, &session, cx);
                }
            }
            Some(Target::Dismiss(id)) => {
                self.mark_read(vec![id], cx);
            }
            None => return false,
        }
        true
    }
}

/// A button of the notifications' heading: `text-[11px] text-neutral-500 hover:text-neutral-400`.
fn heading_button(id: &'static str) -> impl StatefulInteractiveElement + ParentElement + Styled + IntoElement + use<> {
    div()
        .id(id)
        .px_1()
        .rounded(px(4.))
        .border_1()
        .border_color(gpui::transparent_black())
        .text_size(px(11.))
        .text_color(NEUTRAL_500())
        .cursor_pointer()
        .hover_now(|b| b.text_color(NEUTRAL_400()))
}

fn render_notifications(
    unread: &[&GashoNotification],
    state: &Notifications,
    now: f64,
    width: f32,
    window: &mut Window,
    cx: &Context<Root>,
) -> AnyElement {
    let total = unread.len();
    // A tile's toggle, card or ×, ringed while the keyboard has it.
    fn ring<E: Styled>(b: E, on: bool) -> E {
        if on { b.border_color(RING()) } else { b }
    }
    let focused = |target: &Target| state.focused.as_ref() == Some(target);
    let header = div()
        .px_1()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(NEUTRAL_400())
                .child(icon("bell", 14., NEUTRAL_600()))
                .child(format!("通知（{total}）")),
        )
        .child(
            // `flex items-center gap-3`: 「すべて既読」 (with onDismissAll) before 「すべて表示」.
            div()
                .flex()
                .items_center()
                .gap_3()
                .when(total > 0, |b| {
                    let ids: Vec<String> = unread.iter().map(|n| n.id.clone()).collect();
                    b.child(ring(
                        heading_button("notifications-read-all")
                            .child("すべて既読")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.mark_read(ids.clone(), cx);
                            })),
                        focused(&Target::ReadAll),
                    ))
                })
                .when(notification_stack::can_expand(total), |b| {
                    b.child(ring(
                        heading_button("notifications-toggle")
                            .child(if state.expanded { "重ねる" } else { "すべて表示" })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_notifications(cx))),
                        focused(&Target::Toggle),
                    ))
                }),
        );
    let shown = notification_stack::shown(total, state.expanded);
    let frame = cx.background_executor().now();
    let mut motion = state.motion.borrow_mut();
    motion.update(&unread[..shown], total, state.expanded, &state.heights.borrow(), frame);
    state.heights.borrow_mut().retain(|id, _| motion.card(id).is_some());
    state.drawn.borrow_mut().retain(|id, _| motion.card(id).is_some());
    if motion.is_moving(frame) {
        window.request_animation_frame();
    }
    let last = shown.saturating_sub(1);
    let card = |card: &notification_stack::Card| {
        let n = &card.notification;
        let pose = card.pose(frame);
        let (icon_name, color) = match n.kind.as_str() {
            // gasho-web's NotificationStack: CheckCircle2 in white, AlertCircle in amber-400, Info in neutral-200.
            "done" => ("circle-check", rgb(0xffffff)),
            "permission" | "error" => ("circle-alert", rgb(AMBER_400)),
            _ => ("info", NEUTRAL_200()),
        };
        let dragging = state.drag.as_ref().is_some_and(|d| d.id == n.id && d.started);
        let base = div()
            .id(SharedString::from(format!("notification-{}", n.id)))
            .debug_selector(|| format!("notification-{}", n.id))
            .flex()
            .items_start()
            .gap_2()
            .p(px(14.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(NEUTRAL_800())
            .bg(SURFACE())
            .shadow(TwShadow::Md.layers())
            .opacity(pose.opacity)
            // Let the enclosing tile receive the drop when a tile is dragged over the cards.
            .when(!cx.has_active_drag(), |card| card.block_mouse_except_scroll())
            .cursor(if dragging {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            })
            .hover_now(|b| b.border_color(NEUTRAL_700()));
        // gpui cannot scale a div: a card is narrowed about its middle, and keeps its height.
        let inset = width * (1. - pose.scale) / 2.;
        let natural = !card.leaving && (state.expanded || card.index == 0);
        let placed = if card.leaving || (state.expanded && !card.laid) {
            // Gone from the list, it goes out over the others from where it showed, as tall (`popLayout`); not
            // measured yet, it lies over the column at its place.
            let height = card.leaving.then(|| state.drawn.borrow().get(&n.id).copied()).flatten();
            base.absolute()
                .overflow_hidden()
                .top(px(card.place + pose.y))
                .when_some(height, |b, height| b.h(px(height)))
                .left(px(inset + pose.x))
                .right(px(inset - pose.x))
        } else if state.expanded || card.index == 0 {
            // In the flow: stacked, the first sets the stack's height; spread, each lies under the one before.
            base.relative().top(px(pose.y)).left(px(pose.x)).mx(px(inset))
        } else {
            // Behind the first, lower and narrower, as tall as the first and cut there.
            base.absolute()
                .overflow_hidden()
                .top(px(pose.y))
                .bottom(px(last as f32 * STACK_OFFSET - pose.y))
                .left(px(inset + pose.x))
                .right(px(inset - pose.x))
        };
        let measured = {
            let (heights, drawn, id) = (state.heights.clone(), state.drawn.clone(), n.id.clone());
            canvas(
                move |bounds, _, _| {
                    let height = f32::from(bounds.size.height);
                    if natural {
                        heights.borrow_mut().insert(id.clone(), height);
                    }
                    drawn.borrow_mut().insert(id, height);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };
        let read = div()
            .id(SharedString::from(format!("notification-read-{}", n.id)))
            .flex_none()
            .p(px(1.))
            .rounded(px(4.))
            .border_1()
            .border_color(gpui::transparent_black())
            .cursor_pointer()
            .child(icon("x", 14., NEUTRAL_600()));
        let content = |placed: Hovered<gpui::Stateful<gpui::Div>>, read: gpui::Stateful<gpui::Div>| {
            placed
                .child(measured)
                .child(div().flex_none().mt(px(2.)).child(icon(icon_name, 16., rgb(color))))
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
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .tw_text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(FOREGROUND())
                                        .child(n.title.clone()),
                                )
                                .child(
                                    div()
                                        .flex_none()
                                        .text_size(px(10.))
                                        .text_color(NEUTRAL_500())
                                        .child(relative_time(n.at, now)),
                                ),
                        )
                        .when_some(n.body.clone().filter(|b| !b.is_empty()), |b, body| {
                            b.child(
                                div()
                                    .mt(px(2.))
                                    .text_size(px(11.))
                                    .text_color(NEUTRAL_400())
                                    .line_clamp(2)
                                    // As the browser lays out a paragraph (`white-space: normal`): its line breaks and
                                    // runs of spaces are one space, so that two lines are cut of the whole.
                                    .child(collapse_spaces(&body)),
                            )
                        }),
                )
                .child(read)
        };
        if card.leaving {
            return content(placed, read).into_any_element();
        }
        let (id, machine, session) = (n.id.clone(), n.machine.clone(), n.session_id.clone());
        let (pressed, dismiss) = (n.id.clone(), n.id.clone());
        let placed = ring(placed, focused(&Target::Open(n.id.clone())))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    this.press_notification(&pressed, event.position, cx)
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.click_notification(event, &id, &machine, &session, cx)
            }));
        let read = ring(
            read.on_click(cx.listener(move |this, _, _, cx| this.dismiss_notification(&dismiss, cx))),
            focused(&Target::Dismiss(n.id.clone())),
        );
        content(placed, read).into_any_element()
    };
    let cards = motion.cards().iter().map(card);
    let body = if shown == 0 {
        let empty = div()
            .p_6()
            .flex()
            .justify_center()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(NEUTRAL_800())
            .bg(SURFACE())
            .tw_text_xs()
            .text_color(NEUTRAL_500())
            .child("新しい通知はありません")
            // It fades in each time it comes, by framer-motion's own transition for opacity.
            .with_animation("notifications-empty", Tween::FRAMER_DEFAULT.animation(), |b, delta| {
                b.opacity(delta)
            });
        div().relative().flex().flex_col().child(empty).children(cards)
    } else if state.expanded {
        // Painted from the last, which the column lays out from the bottom: the first is over the others.
        div().relative().flex().flex_col_reverse().gap_2().children(cards)
    } else {
        // Painted from the last: the first, in front, sets the stack's height.
        div()
            .relative()
            .flex()
            .flex_col()
            .pb(px(last as f32 * STACK_OFFSET))
            .children(cards)
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(header)
        .child(body)
        .into_any_element()
}

/// The last day's tokens by kind (a bar of the whole, then each kind) and by session (bars from a common baseline).
fn render_breakdown(tokens: &dashboard::TokenTrend, width: f32) -> AnyElement {
    if tokens.total == 0 {
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child("過去24時間に使ったトークンはありません。")
            .into_any_element();
    }
    let kinds = [
        tokens.by_kind.input,
        tokens.by_kind.output,
        tokens.by_kind.cache_write,
        tokens.by_kind.cache_read,
    ];
    let whole = div()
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
        );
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
                .child(div().flex_1().min_w_0().truncate().text_color(MUTED_FG()).child(name))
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
                div().h(px(8.)).rounded_r(px(4.)).bg(white(0x0a)).child(
                    div()
                        .h_full()
                        .w(gpui::relative(fill))
                        .rounded_r(px(4.))
                        .bg(rgb(CHART_BLUE)),
                ),
            )
    }));
    let kinds = div().flex().flex_col().gap_3().child(whole).child(legend).child(
        div()
            .text_size(px(11.))
            .leading_relaxed()
            .text_color(MUTED_FG())
            .child("キャッシュからの読み込みは、それまでの会話を毎回読み直した分です。"),
    );
    // Side by side from 576 wide (`@xl`).
    div()
        .grid()
        .grid_cols(if width >= 576. { 2 } else { 1 })
        .gap(px(20.))
        .child(kinds)
        .child(sessions)
        .into_any_element()
}

/// The heatmap of the tokens per day, which `draw` draws from the days up to today, with the note on how the days are
/// told; or why there is none yet.
fn render_heatmap(
    live: &Live,
    now: f64,
    draw: impl FnOnce(&HashMap<String, Vec<TokenDay>>, String) -> AnyElement,
) -> AnyElement {
    let text = |t: &'static str| div().tw_text_sm().text_color(MUTED_FG()).child(t).into_any_element();
    let Some(days) = &live.machines.token_days else {
        return text("読み込んでいます…");
    };
    if days.values().all(|d| d.iter().all(|d| d.1 == 0)) {
        return text(if live.machines.token_days_reported {
            "まだトークンの使用量はありません。Gasho から起動したセッションで使うと、ここに日ごとの量が出ます。"
        } else {
            "日ごとのトークン数を送る gasho-daemon がありません。gasho-daemon を更新すると、ここに出ます。"
        });
    }
    div()
        .flex()
        .flex_col()
        .child(draw(days, token_day_of(now)))
        .child(
            div()
                .debug_selector(|| "heatmap-note".into())
                .mt_2()
                .text_size(px(11.))
                .text_color(MUTED_FG())
                .child(dashboard::heatmap_note(&live.machines.list)),
        )
        .into_any_element()
}

/// The key a row of a session's screen operations in a row is kept open by: its first call, which stays as later ones
/// join it.
fn screen_row_key(calls: &[&MachineHookEvent]) -> String {
    let first = calls[calls.len() - 1];
    format!("{}/{}/{}", first.machine, first.session_id, first.at)
}

/// The latest operations (gasho-web's `OperationsList`): a session's screen operations in a row (the Beta feature
/// senju) as one row, which `open` keeps open, listing each call under it.
fn render_operations(
    live: &Live,
    open: &HashSet<String>,
    now: f64,
    buttons: &RefCell<Buttons>,
    cx: &Context<Root>,
) -> AnyElement {
    let rows = recent_operations(
        &live.machines.operations,
        OPERATIONS_SHOWN,
        live.machines.beta_enabled(SENJU),
    );
    if rows.is_empty() {
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child("まだ操作はありません。")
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
                        "プラグイン".into()
                    } else {
                        String::new()
                    }
                })
            }
            None => "終了したセッション".into(),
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
                    .child(div().truncate().tw_text_xs().text_color(MUTED_FG()).child(under)),
            )
    };
    let opening = |row: gpui::Stateful<gpui::Div>, key: String, opens: Option<(String, String)>| match opens {
        Some((machine_id, session_id)) => {
            let focus = buttons.borrow_mut().button("operations", key, cx);
            focusable_button(
                row.cursor_pointer().hover_now(|b| b.bg(white(0x0a))),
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
                    .hover_now(|b| b.bg(white(0x0a)))
                    .child(div().mt(px(2.)).child(icon(
                        if shown { "chevron-down" } else { "chevron-right" },
                        14.,
                        NEUTRAL_500(),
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
                            .overflow_y_scroll()
                            .ml_6()
                            .pl_1()
                            .border_l_1()
                            .border_color(white(0x0f))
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

fn render_machines(machines: &[MachineInfo], latest: Option<&LatestVersions>, now: f64) -> AnyElement {
    if machines.is_empty() {
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child("登録された working server はありません。")
            .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .children(machines.iter().map(|m| {
            let shown = m.sessions.iter().filter(|s| s.managed && m.lists(s)).count();
            let facts = if m.connected {
                format!(
                    "接続中・セッション {shown}{}{}",
                    m.daemon_version
                        .as_ref()
                        .map(|v| format!("・gasho-daemon {v}"))
                        .unwrap_or_default(),
                    if daemon_update_to(m, latest).is_some() {
                        "（更新できます）"
                    } else {
                        ""
                    }
                )
            } else {
                format!(
                    "オフライン・最後の接続 {}",
                    m.last_seen.map_or_else(|| "-".to_owned(), |at| relative_time(at, now))
                )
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
        return div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child("登録された working server はありません。")
            .into_any_element();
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
                            .child(if m.connected { "未対応" } else { "オフライン" }),
                    );
            };
            let meter = memory_meter(memory);
            let (color, text): (u32, Hsla) = match meter.level {
                MemoryLevel::Normal => (CHART_BLUE, FOREGROUND().into()),
                MemoryLevel::Caution => (0xf59e0b, rgb(AMBER_400).into()),
                MemoryLevel::Warning => (0xef4444, rgb(0xff6467).into()),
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
                        .bg(white(0x0f))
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
    use std::time::Duration;

    use gasho_gpui::motion::ease;

    use super::{METER_EMERALD, meter_fill};

    #[test]
    fn a_meter_fills_to_its_new_share_over_500ms_along_tailwind_s_curve() {
        let fill = meter_fill("meter".into(), 0.8, METER_EMERALD);
        let at = |millis| fill.drawn_after([0.2], Duration::from_millis(millis))[0];
        let want = 0.2 + 0.6 * ease::TAILWIND.at(0.2);
        assert!((at(100) - want).abs() < 1e-5, "{} at 100ms for {want}", at(100));
        assert!(at(499) < 0.8, "{} at 499ms", at(499));
        assert_eq!(at(500), 0.8);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::time::{Duration, Instant};
    use std::{net::TcpListener, sync::mpsc, thread};

    use gasho_gpui::notification_stack::DRAG_LIMIT;
    use gasho_gpui::ws;
    use gpui::{AppContext, Entity, MouseClickEvent, MouseUpEvent, point};
    use serde_json::{Value, json};

    use super::super::tests::root_for_test;
    use super::*;

    fn notification(id: &str, session: &str) -> GashoNotification {
        serde_json::from_value(json!({
            "id": id, "machine": "m1", "sessionId": session, "at": 0, "kind": "done", "title": id
        }))
        .unwrap()
    }

    fn key(source: &'static str) -> Keystroke {
        Keystroke::parse(source).unwrap()
    }

    fn mouse_to(x: f32, pressed: bool) -> MouseMoveEvent {
        MouseMoveEvent {
            position: point(px(x), px(10.)),
            pressed_button: pressed.then_some(MouseButton::Left),
            modifiers: Default::default(),
        }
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

    /// Brings the cards' motion to the cards the home shows, as drawing them does.
    fn draw_notifications(root: &Root) {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        let unread = unread_notifications(live);
        let state = &root.notifications;
        let shown = notification_stack::shown(unread.len(), state.expanded);
        state.motion.borrow_mut().update(
            &unread[..shown],
            unread.len(),
            state.expanded,
            &HashMap::new(),
            Instant::now(),
        );
    }

    /// Where across the card `id` comes to rest.
    fn rests_at(root: &Root, id: &str) -> f32 {
        let motion = root.notifications.motion.borrow();
        motion.card(id).expect("the card is drawn").rest().x
    }

    fn route(root: &Root) -> &Route {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        &live.route
    }

    /// A left click from `from` to `to`, as GPUI gives it to `on_click`.
    fn click(from: Point<Pixels>, to: Point<Pixels>) -> ClickEvent {
        ClickEvent::Mouse(MouseClickEvent {
            down: MouseDownEvent {
                button: MouseButton::Left,
                position: from,
                click_count: 1,
                ..Default::default()
            },
            up: MouseUpEvent {
                button: MouseButton::Left,
                position: to,
                click_count: 1,
                ..Default::default()
            },
        })
    }

    /// Draws the home's notifications in a window, come in long ago, stacked and then spread, and reads where each card
    /// is drawn.
    #[test]
    fn notification_cards_are_drawn_where_they_move() {
        use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};

        fn bounds(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
            let leaked: &'static str = format!("notification-{id}").leak();
            cx.debug_bounds(leaked)
                .unwrap_or_else(|| panic!("{leaked} is not drawn"))
        }
        /// The same, but for the rounding to the device's pixels.
        fn close(a: Pixels, b: Pixels) -> bool {
            (f32::from(a) - f32::from(b)).abs() <= 1.
        }
        let ids = ["n1", "n2", "n3"];

        let mut cx = TestAppContext::single();
        let (root, cx) = cx.add_window_view(|_, cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list =
                vec![serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap()].into();
            live.machines.notifications = ids.iter().map(|id| notification(id, "s1")).collect();
            live.route = Route::Home;
            live.detail = None;
            root
        });
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let unread = unread_notifications(live);
            let long_ago = cx.background_executor().now() - Duration::from_secs(3);
            let mut motion = root.notifications.motion.borrow_mut();
            motion.forget();
            motion.update(&unread, unread.len(), false, &HashMap::new(), long_ago);
            cx.notify();
        });

        // Stacked, each behind the one before lies 12 lower, 4% narrower about the same middle, and as tall.
        let stacked = ids.map(|id| bounds(cx, id));
        let first = stacked[0];
        for (index, card) in stacked.iter().enumerate().skip(1) {
            let (offset, scale) = notification_stack::stacked(index);
            assert!(close(card.top(), first.top() + px(offset)), "card {index}: {card:?}");
            assert!(
                close(card.size.width, first.size.width * scale),
                "card {index}: {card:?}"
            );
            assert!(close(card.center().x, first.center().x), "card {index}: {card:?}");
            assert_eq!(card.size.height, first.size.height, "card {index}");
        }

        // Spread, each shows first where it was stacked, and lies under the one before once it is measured.
        root.update(cx, |root, cx| root.toggle_notifications(cx));
        for (index, id) in ids.iter().enumerate() {
            let card = bounds(cx, id);
            assert!(close(card.top(), stacked[index].top()), "card {index}: {card:?}");
            assert!(
                close(card.size.width, stacked[index].size.width),
                "card {index}: {card:?}"
            );
        }
        // Laid by the heights measured in the frame before, not by those measured anew in this one: while the cards
        // move, each frame draws them across other fractions of a device pixel, which rounds a height by half a pixel.
        let measured = root.update(cx, |root, _| root.notifications.heights.borrow().clone());
        root.update(cx, |_, cx| cx.notify());
        root.update(cx, |root, _| {
            let motion = root.notifications.motion.borrow();
            let mut below = 0.;
            for id in ids {
                let card = motion.card(id).unwrap();
                assert!(card.laid, "{id}");
                assert_eq!(card.place, below, "{id}");
                below += measured[id] + notification_stack::SPREAD_GAP;
            }
        });

        // Left, the home forgets them: shown again, they come in again.
        root.update(cx, |root, cx| root.go(Route::Settings, cx));
        root.update(cx, |root, _| {
            assert!(root.notifications.motion.borrow().cards().is_empty())
        });
        cx.update(|_, cx| cx.quit());
    }

    #[test]
    fn a_notification_is_opened_by_a_click_but_not_by_a_drag_and_read_by_its_x() {
        gpui_platform::headless().run(|cx| {
            let (root, read) = home_with_notifications(&["n1", "n2"], cx);
            root.update(cx, |root, cx| {
                let from = point(px(10.), px(10.));
                // A press moved 3px before it is let go is a drag: GPUI gives the card the move, the click that ends
                // it, then the window the release. Nothing is opened or read.
                let moved = point(px(13.), px(10.));
                root.press_notification("n1", from, cx);
                root.drag_notification(&mouse_to(13., true), cx);
                root.click_notification(&click(from, moved), "n1", "m1", "s1", cx);
                root.release_notification(cx);
                assert!(read().is_empty());
                assert_eq!(route(root), &Route::Home);
                assert!(root.notifications.drag.is_none());

                // The press on the × reaches the card under it too, but the × takes the click: only that one is read,
                // and the home stays.
                let x = point(px(300.), px(10.));
                root.press_notification("n1", x, cx);
                root.dismiss_notification("n1", cx);
                root.release_notification(cx);
                assert_eq!(read(), [json!(["n1"])]);
                assert_eq!(route(root), &Route::Home);
                assert!(root.notifications.drag.is_none());

                // Let go where it was pressed, the card opens its session, which is read.
                root.press_notification("n2", from, cx);
                root.click_notification(&click(from, from), "n2", "m1", "s1", cx);
                root.release_notification(cx);
                assert_eq!(read(), [json!(["n2"])]);
                assert_eq!(
                    route(root),
                    &Route::Session {
                        machine: "m1".into(),
                        session_id: "s1".into()
                    }
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn notifications_are_spread_read_by_a_drag_or_their_x_and_opened_by_the_keys() {
        gpui_platform::headless().run(|cx| {
            let (root, read) = home_with_notifications(&["n1", "n2", "n3", "n4"], cx);
            root.update(cx, |root, cx| {
                // Spread, then stacked again.
                assert!(!root.notifications.expanded);
                root.toggle_notifications(cx);
                assert!(root.notifications.expanded);
                root.toggle_notifications(cx);
                assert!(!root.notifications.expanded);

                // Dragged short of 60 and let go, the card stays unread, thrown on from where it was left.
                draw_notifications(root);
                root.press_notification("n1", point(px(10.), px(10.)), cx);
                root.drag_notification(&mouse_to(60., true), cx);
                assert_eq!(root.notifications.drag.as_ref().map(Drag::offset), Some(50.));
                root.release_notification(cx);
                assert!(root.notifications.drag.is_none());
                assert!(read().is_empty());
                let left = rests_at(root, "n1");
                assert!((50. ..=DRAG_LIMIT).contains(&left), "{left}");

                // Pressed again, it is held where it is and dragged on from there; let go past 60, it is read, and
                // thrown out past the end of its constraints, it is sprung back to it, where it stays until it goes.
                root.press_notification("n1", point(px(10.), px(10.)), cx);
                let held = rests_at(root, "n1");
                assert_eq!(root.notifications.drag.as_ref().map(|d| d.origin), Some(held));
                root.drag_notification(&mouse_to(90., true), cx);
                root.release_notification(cx);
                assert_eq!(read(), [json!(["n1"])]);
                let left = rests_at(root, "n1");
                assert_eq!(left, DRAG_LIMIT);
                // A move with no button held after it does not move it.
                root.drag_notification(&mouse_to(10., false), cx);
                assert_eq!(rests_at(root, "n1"), left);
                // Nor does a click elsewhere.
                root.release_notification(cx);
                assert_eq!(rests_at(root, "n1"), left);

                // gasho-hub says it is read: it leaves the list.
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!()
                };
                live.machines.notifications[0].read = true;
                let ids = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    unread_notifications(live)
                        .iter()
                        .map(|n| n.id.clone())
                        .collect::<Vec<_>>()
                };
                assert_eq!(ids(root), ["n2", "n3", "n4"]);

                // Tab reaches 「すべて既読」 and the button, then the first card and its ×: Enter on the × reads it.
                assert!(root.notification_key(&key("tab"), false, cx));
                assert_eq!(root.notifications.focused, Some(Target::ReadAll));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert_eq!(root.notifications.focused, Some(Target::Toggle));
                assert!(root.notification_key(&key("enter"), false, cx));
                assert!(root.notifications.expanded);
                assert!(root.notification_key(&key("tab"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert_eq!(root.notifications.focused, Some(Target::Dismiss("n2".into())));
                assert!(root.notification_key(&key("space"), false, cx));
                assert_eq!(read(), [json!(["n2"])]);

                // Shift+Tab goes back to the card; Enter opens its session, which is read.
                assert!(root.notification_key(&key("shift-tab"), false, cx));
                assert_eq!(root.notifications.focused, Some(Target::Open("n2".into())));
                // While a field has the keys, they are its own.
                assert!(!root.notification_key(&key("enter"), true, cx));
                // Esc leaves the cards, and Enter then does nothing.
                assert!(root.notification_key(&key("escape"), false, cx));
                assert!(!root.notification_key(&key("enter"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert!(root.notification_key(&key("tab"), false, cx));
                assert_eq!(root.notifications.focused, Some(Target::Open("n3".into())));
                assert!(root.notification_key(&key("enter"), false, cx));
                assert_eq!(read(), [json!(["n3"])]);
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                assert_eq!(
                    live.route,
                    Route::Session {
                        machine: "m1".into(),
                        session_id: "s1".into()
                    }
                );
                assert_eq!(root.notifications.focused, None);
                // Off the home, the keys are not the notifications'.
                assert!(!root.notification_key(&key("tab"), false, cx));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod home_window_tests {
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use serde_json::json;

    use super::super::parts::window_for_test;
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
        let tokens = cx.debug_bounds("stat-card-トークン").expect("the tile is drawn");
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

    // A session's screen operations in a row (the Beta feature senju) are one row, which opens and closes; each call in
    // it opens the session.
    #[test]
    fn a_row_of_screen_operations_opens_and_its_calls_open_the_session() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.beta = serde_json::from_value(json!({
                "channel": "beta",
                "features": [{
                    "id": SENJU, "name": "", "description": "", "epic": "4rtofl/Gasho.Epic#782",
                    "status": "trial", "default": false, "requires": {}, "on": true, "chosen": true,
                    "enabled": true, "missing": []
                }]
            }))
            .unwrap();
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
mod tile_sort_tests {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use gasho_gpui::config::{self, Config};
    use gpui::{Bounds, Entity, Modifiers, TestAppContext, VisualTestContext, point, size};

    use super::super::parts::window_for_test;
    use super::super::test_hub::temp_dir;
    use super::super::tests::root_for_test;
    use super::*;

    fn config_file() -> PathBuf {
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
            reactions_opened: Default::default(),
            reactions_last: None,
            session_header_hidden: false,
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

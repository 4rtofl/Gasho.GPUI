// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 「Beta 機能」 screen, opened from the sidebar on the Beta channel: what each Beta feature is, its state, a switch
//! to turn it On or Off for every device, the parts it needs and those that are not there, and its Issues. gasho-hub
//! keeps the list and the On/Off, and decides whether each is enabled. The features are a list beside the detail of
//! the one picked (gasho-web's `views/beta-columns.tsx`).
//!
//! Where this app names a feature, the screen says whether this app uses it ([`Machines::beta_enabled`]), and leaves
//! out the gasho-web that gasho-hub always lists as missing for this app.

use crate::ui::theme::rgb;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::motion::Spring;
use gasho_gpui::state::{BETA_FEATURES, BetaFeature, BetaMissing, CommandResult, Machines};
use gpui::{
    AnyElement, App, Context, Display, Div, Entity, FlexDirection, FocusHandle, FontWeight, InteractiveElement, Point,
    ScrollHandle, SharedString, StatefulInteractiveElement, Style, Task, Window, div, prelude::*, px, relative,
};

use super::anim::{HoverColorsExt, Slots};
use super::icons::icon;
use super::input::TextInput;
use super::layout_mark::Mark;
use super::scrollbar::ScrollbarsExt;
use super::search_bar::{BarShape, shaped_search_bar};
use super::skeleton::{Round, skeleton};
use super::sticky::Sticky;
use super::stretch_switch::{SwitchSize, stretch_switch};
use super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stops, act, act_on_key_down, pressable};
use super::theme::{AMBER_400, DESTRUCTIVE, FOREGROUND, MONO, MUTED_FG, RADIUS_LG, RADIUS_MD, TwText, border_hover};
use super::{BETA_QUERY, Link, Live, Root, Route, Screen};

/// The row picked (`bg-[#2f6fde]`).
const LIT: u32 = 0x2f6fde;
/// The list and the detail's frame (`bg-[#111111]`).
const FRAME: u32 = 0x111111;
/// A feature turned Off, in the list, and the heading 「情報」 (`text-[#8a8a8a]`).
const DIM: u32 = 0x8a8a8a;
/// The description and the detail's flask (`text-[#c4c4c4]`).
const SOFT: u32 = 0xc4c4c4;
/// The links of the detail, and its 「‹ Beta 機能」 (`text-[#d4d4d4]`).
const LINK: u32 = 0xd4d4d4;
/// The box of the detail's flask (`bg-[#1c1c1c]`).
const ICON_BOX: u32 = 0x1c1c1c;
/// A row's height on a computer (`min-h-[34px]`) and on a phone (`min-h-[50px]`).
const ROW: f32 = 34.;
const PHONE_ROW: f32 = 50.;
/// The list's width (`grid-cols-[minmax(240px,340px)_…]`), which the screen keeps at its widest.
const LIST_WIDTH: f32 = 340.;
const LIST_MIN: f32 = 240.;

#[cfg(test)]
thread_local! {
    /// The colors drawn last, by what they are of.
    static DRAWN: std::cell::RefCell<std::collections::HashMap<String, gpui::Hsla>> = std::cell::RefCell::default();
}

#[cfg(test)]
fn drawn(of: String, color: impl Into<gpui::Hsla>) {
    DRAWN.with_borrow_mut(|drawn| drawn.insert(of, color.into()));
}

/// `white/…`: what gasho-web draws its lines and the rows' marks in.
fn white(percent: f32) -> gpui::Rgba {
    let mut white = rgb(0xffffff);
    white.a = percent / 100.;
    white
}

pub(super) enum Change {
    Pending { request_id: String, _timeout: Task<()> },
    Error(SharedString),
}

impl Live {
    pub(super) fn beta_result(&mut self, request_id: &str, result: &CommandResult) {
        let Some(id) = self
            .beta_changes
            .iter()
            .find(|(_, change)| matches!(change, Change::Pending { request_id: pending, .. } if pending == request_id))
            .map(|(id, _)| id.clone())
        else {
            return;
        };
        // Changed, the screen shows it as gasho-hub tells it: what failed is all it says.
        if result.ok {
            self.beta_changes.remove(&id);
        } else {
            let error = result.error.as_deref().unwrap_or("変えられませんでした。");
            self.beta_changes.insert(id, Change::Error(error.to_owned().into()));
        }
    }

    pub(super) fn beta_disconnected(&mut self) {
        for change in self.beta_changes.values_mut() {
            if matches!(change, Change::Pending { .. }) {
                *change = Change::Error("接続が切れたため、設定の変更を確認できませんでした。".into());
            }
        }
    }
}

/// What the screen keeps while the app runs.
pub(super) struct Page {
    /// The feature asked for (gasho-web's `#/beta/<id>`); with none, a computer shows the first.
    asked: Option<String>,
    pub(super) scroll: ScrollHandle,
    /// The focus of each control the keys come to.
    stops: Stops,
}

impl Page {
    pub(super) fn new() -> Self {
        Self {
            asked: None,
            scroll: ScrollHandle::new(),
            stops: Stops::default(),
        }
    }

    /// Opened again (from the sidebar, or another screen): its list, at its top.
    pub(super) fn open(&mut self) {
        self.asked = None;
        self.scroll.set_offset(Point::default());
    }

    /// Whether it shows its search box: its list, not a phone's detail in its place, nor what it says when it lists
    /// none.
    pub(super) fn searching(&self, live: &Live, narrow: bool) -> bool {
        if empty(&live.machines).is_some() {
            return false;
        }
        let detail = || {
            let features = live.machines.beta_features().unwrap_or_default();
            self.asked
                .as_deref()
                .is_some_and(|id| features.iter().any(|feature| feature.id == id))
        };
        !(narrow && detail())
    }

    /// Whether one of its controls has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.stops.focused(window)
    }

    fn stop(&self, id: &SharedString, cx: &App) -> FocusHandle {
        self.stops.get(id.clone(), cx)
    }
}

impl Root {
    fn set_beta(&mut self, id: &str, on: Option<bool>, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.route != Route::Beta
            || !matches!(live.link, Link::Online)
            || matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))
        {
            return;
        }
        let Some(message) = live.machines.beta_set(request_id.clone(), id, on) else {
            return;
        };
        // The list beside the detail says what failed of the one changed last only.
        live.beta_changes
            .retain(|_, change| matches!(change, Change::Pending { .. }));
        let change = match live.send(&message) {
            Ok(()) => {
                let id = id.to_owned();
                let request = request_id.clone();
                let timer = cx.background_executor().timer(Duration::from_secs(20));
                let timeout = cx.spawn(async move |this, cx| {
                    timer.await;
                    this.update(cx, |this, cx| {
                        if let Screen::Connected(live) = &mut this.screen
                            && let Some(change @ Change::Pending { .. }) = live.beta_changes.get_mut(&id)
                            && matches!(change, Change::Pending { request_id, .. } if *request_id == request)
                        {
                            *change = Change::Error("Gasho サーバーから応答がありませんでした。".into());
                            cx.notify();
                        }
                    })
                    .ok();
                });
                Change::Pending {
                    request_id,
                    _timeout: timeout,
                }
            }
            Err(error) => Change::Error(format!("変えられませんでした。{error}").into()),
        };
        live.beta_changes.insert(id.to_owned(), change);
        cx.notify();
    }

    /// A row pressed: its detail, beside the list on a computer, in its place on a phone, from its top.
    fn pick_beta(&mut self, id: &str, cx: &mut Context<Self>) {
        self.beta_page.asked = Some(id.to_owned());
        if self.sidebar.narrow {
            self.beta_page.scroll.set_offset(Point::default());
        }
        cx.notify();
    }

    /// 「‹ Beta 機能」, on a phone: back to the list, at its top.
    fn beta_list(&mut self, cx: &mut Context<Self>) {
        self.beta_page.open();
        cx.notify();
    }

    /// A switch pressed. On a computer the detail follows it, to show what it says if it could not change.
    fn toggle_beta(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if !self.sidebar.narrow {
            self.beta_page.asked = Some(id.to_owned());
        }
        self.set_beta(id, Some(on), cx);
    }
}

/// What the screen says of a feature: for one this app names, whether this app uses it, and what it lacks but
/// gasho-web.
struct Shown<'a> {
    feature: &'a BetaFeature,
    enabled: bool,
    missing: Vec<&'a BetaMissing>,
}

fn shown<'a>(machines: &Machines, feature: &'a BetaFeature) -> Shown<'a> {
    let named = BETA_FEATURES.contains(&feature.id.as_str());
    Shown {
        feature,
        enabled: if named {
            machines.beta_enabled(&feature.id)
        } else {
            feature.enabled
        },
        missing: feature
            .missing
            .iter()
            .filter(|missing| !named || missing.part != "web")
            .collect(),
    }
}

/// What a switch and 「既定に戻す」 of a feature can do now, and what failed of it.
struct Controls {
    enabled: bool,
    error: Option<SharedString>,
}

fn controls(live: &Live, id: &str) -> Controls {
    let change = live.beta_changes.get(id);
    Controls {
        enabled: matches!(live.link, Link::Online) && !matches!(change, Some(Change::Pending { .. })),
        error: match change {
            Some(Change::Error(error)) => Some(error.clone()),
            _ => None,
        },
    }
}

/// The screen. Its skeleton goes on moving `over` [`Root`]'s layer.
pub(super) fn render(
    live: &Live,
    page: &Page,
    query: &Entity<TextInput>,
    narrow: bool,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let content = columns(live, page, query, narrow, over, cx);
    div()
        .id("beta")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(&page.scroll)
        .child(content)
        .scrollbars()
        .handle(&page.scroll)
        .into_any_element()
}

/// `text-xl font-semibold tracking-tight`.
fn title() -> Div {
    div()
        .debug_selector(|| "beta-title".into())
        .tw_text_xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child("Beta 機能")
}

// --- The list beside the detail ---

/// How far the detail stays lower than the page's top as it is scrolled, under the window's buttons: its switch, 29
/// below its top, then 41, 5 below their 36.
const STUCK_LOWERED: f32 = 12.;

fn columns(live: &Live, page: &Page, query: &Entity<TextInput>, narrow: bool, over: &Slots, cx: &Context<Root>) -> Div {
    let desktop = !narrow;
    let empty = empty(&live.machines);
    let features: Vec<Shown> = live
        .machines
        .beta_features()
        .unwrap_or_default()
        .iter()
        .map(|feature| shown(&live.machines, feature))
        .collect();
    let asked = page
        .asked
        .as_deref()
        .and_then(|id| features.iter().position(|f| f.feature.id == id));
    let picked = asked.or((desktop && !features.is_empty()).then_some(0));
    let typed = query.read(cx).text().trim().to_lowercase();
    let found: Vec<usize> = (0..features.len())
        .filter(|&i| found(features[i].feature, &typed))
        .collect();
    // A feature searched out of the list takes its detail with it.
    let shown_detail = picked.filter(|i| found.contains(i));
    let phone_detail = narrow.then_some(picked).flatten();

    let body = if let Some(empty) = empty {
        match empty.note() {
            Some(text) => note(text),
            None => loading(desktop, over),
        }
    } else if let Some(i) = phone_detail {
        detail(&features[i], true, &controls(live, &features[i].feature.id), page, cx)
    } else {
        let mark = Mark::default();
        let list = div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .map(|wrap| if desktop { wrap.p(px(10.)) } else { wrap.pb(px(6.)) })
                    .child(shaped_search_bar(
                        "beta-search",
                        query,
                        if desktop { BarShape::LIST } else { BarShape::LIST_NARROW },
                        cx.listener(|root, _, window, cx| {
                            root.set_value(BETA_QUERY, "", cx);
                            window.focus(&root.focus(BETA_QUERY, cx), cx);
                            cx.notify();
                        }),
                    )),
            )
            .child(
                div()
                    .debug_selector(|| "beta-rows".into())
                    .relative()
                    .flex()
                    .flex_col()
                    .when(desktop, |rows| rows.px(px(6.)).pb_2())
                    .child(mark.drawn("beta-lit", rgb(LIT), Some(RADIUS_MD), Spring::SMOOTH))
                    .children(found.iter().map(|&i| {
                        let lit = desktop && picked == Some(i);
                        row(
                            &features[i],
                            lit,
                            desktop,
                            &controls(live, &features[i].feature.id),
                            page,
                            &mark,
                            cx,
                        )
                    })),
            )
            .when(found.is_empty(), |list| {
                list.child(
                    div()
                        .px_2()
                        .py_4()
                        .text_size(px(12.5))
                        .text_color(MUTED_FG())
                        .child("当てはまる機能はありません。"),
                )
            });
        if desktop {
            div()
                .debug_selector(|| "beta-frame".into())
                .flex()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(white(10.))
                .bg(rgb(FRAME))
                .child(
                    list.debug_selector(|| "beta-list".into())
                        .w(px(LIST_WIDTH))
                        .min_w(px(LIST_MIN))
                        .border_r_1()
                        .border_color(white(8.)),
                )
                .child(Sticky {
                    // `sticky top-0 min-w-0 self-start px-8 pt-7 pb-8`.
                    child: div()
                        .debug_selector(|| "beta-detail-side".into())
                        .px_8()
                        .pt_7()
                        .pb_8()
                        .when_some(shown_detail, |side, i| {
                            side.child(detail(
                                &features[i],
                                false,
                                &controls(live, &features[i].feature.id),
                                page,
                                cx,
                            ))
                        })
                        .into_any_element(),
                    viewport: page.scroll.clone(),
                    // Under the window's buttons, its switch at the right stays lower ([`super::window_controls`]).
                    top: if super::window_controls::shown() {
                        px(STUCK_LOWERED)
                    } else {
                        px(0.)
                    },
                    // `minmax(0,1fr)`, its child laid out at its own height.
                    style: {
                        let mut style = Style {
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            flex_grow: 1.,
                            flex_shrink: 1.,
                            flex_basis: relative(0.).into(),
                            ..Style::default()
                        };
                        style.min_size.width = px(0.).into();
                        style
                    },
                })
        } else {
            list
        }
    };

    let enabled = features.iter().filter(|f| f.enabled).count();
    // `mx-auto flex max-w-[1120px] flex-col gap-3.5 px-4 pb-6 md:px-6 md:pt-7 md:pb-10`, `pt-1` over a detail on a
    // phone, `pt-4` over its list.
    div()
        .debug_selector(|| "beta-page".into())
        .mx_auto()
        .w_full()
        .max_w(px(1120.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .map(|page| match (desktop, phone_detail.is_some()) {
            (true, _) => page.px_6().pt_7().pb_10(),
            (false, true) => page.px_4().pt_1().pb_6(),
            (false, false) => page.px_4().pt_4().pb_6(),
        })
        .when(phone_detail.is_none(), |page| {
            page.child(
                div()
                    .flex()
                    .items_baseline()
                    .gap_3()
                    .child(title())
                    .when(empty.is_none(), |heading| {
                        heading.child(
                            div()
                                .debug_selector(|| "beta-count".into())
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(format!("{} 件のうち {enabled} 件が有効", features.len())),
                        )
                    }),
            )
        })
        .child(body)
}

/// Why the screen lists no feature (gasho-web's `BetaView`'s `body` before its list).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Empty {
    /// Before gasho-hub's first snapshot, which tells the features.
    Loading,
    /// gasho-hub has no Beta features.
    Unsupported,
    /// On Stable, where every Beta feature is Off.
    Stable,
    /// None is being tried now.
    NoFeature,
}

impl Empty {
    /// What the screen says in place of the list: nothing while loading, which shows the shape of the list.
    fn note(self) -> Option<&'static str> {
        match self {
            Self::Loading => None,
            Self::Unsupported => {
                Some("この Gasho サーバーは、Beta 機能に対応していません。Gasho サーバーを更新してください。")
            }
            Self::Stable => Some("Stable チャネルでは、Beta 機能はすべて Off です。"),
            Self::NoFeature => Some("今は、機能はありません。"),
        }
    }
}

/// Why `machines` lists no feature on the screen, if they list none.
fn empty(machines: &Machines) -> Option<Empty> {
    if !machines.received {
        return Some(Empty::Loading);
    }
    match &machines.beta {
        None => Some(Empty::Unsupported),
        Some(beta) if beta.channel != "beta" => Some(Empty::Stable),
        Some(beta) if beta.features.is_empty() => Some(Empty::NoFeature),
        Some(_) => None,
    }
}

/// What the screen says in place of the list (`NOTE`: `rounded-[10px] border border-white/10 bg-[#111111] p-4 text-sm
/// text-muted-foreground`).
fn note(text: &'static str) -> Div {
    div()
        .debug_selector(|| "beta-note".into())
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(white(10.))
        .bg(rgb(FRAME))
        .p_4()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text)
}

/// The widths of the skeleton's rows (gasho-web's `Loading`'s `widths`).
const LOADING_ROWS: [f32; 10] = [0.62, 0.78, 0.54, 0.70, 0.66, 0.82, 0.58, 0.74, 0.64, 0.50];

/// While the screen does not know the features yet, the shape of the list and, on a computer, of a detail beside it
/// in the frame (gasho-web's `Loading`).
fn loading(desktop: bool, over: &Slots) -> Div {
    let block = |id: String, round: Round| skeleton(id, round).over(over);
    let list = div()
        .flex()
        .flex_col()
        .gap_1()
        .p(px(10.))
        .child(
            div()
                .h(px(30.))
                .mb(px(6.))
                .child(block("beta-loading-search".into(), Round::By(7.))),
        )
        .children(LOADING_ROWS.iter().enumerate().map(|(i, &width)| {
            div()
                .flex()
                .h(px(30.))
                .items_center()
                .gap(px(10.))
                .px_2()
                .child(
                    div()
                        .flex_none()
                        .size(px(14.))
                        .child(block(format!("beta-loading-mark-{i}"), Round::By(4.))),
                )
                .child(
                    div()
                        .h(px(10.))
                        .w(relative(width))
                        .child(block(format!("beta-loading-name-{i}"), Round::Full)),
                )
        }));
    let line = |id: &str, height: f32, width: f32| {
        div()
            .h(px(height))
            .w(relative(width))
            .child(block(format!("beta-loading-{id}"), Round::Full))
    };
    let frame = div()
        .debug_selector(|| "beta-loading".into())
        .flex()
        .rounded(px(RADIUS_LG));
    if !desktop {
        return frame.flex_col().child(list);
    }
    frame
        .border_1()
        .border_color(white(10.))
        .bg(rgb(FRAME))
        .child(
            list.w(px(LIST_WIDTH))
                .min_w(px(LIST_MIN))
                .flex_none()
                .border_r_1()
                .border_color(white(8.)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(14.))
                .px_8()
                .py_7()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(
                            div()
                                .flex_none()
                                .size(px(44.))
                                .child(block("beta-loading-icon".into(), Round::By(RADIUS_LG))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(line("name", 14., 0.46))
                                .child(line("state", 10., 0.14)),
                        ),
                )
                .child(line("description-0", 10., 0.88).mt(px(10.)))
                .child(line("description-1", 10., 0.80))
                .child(line("description-2", 10., 0.56)),
        )
}

/// Whether `feature`'s name or id holds `typed` (in lower case), case ignored; any while nothing is.
fn found(feature: &BetaFeature, typed: &str) -> bool {
    typed.is_empty() || feature.name.to_lowercase().contains(typed) || feature.id.contains(typed)
}

fn row(
    f: &Shown,
    lit: bool,
    desktop: bool,
    controls: &Controls,
    page: &Page,
    mark: &Mark,
    cx: &Context<Root>,
) -> AnyElement {
    let feature = f.feature;
    let id = feature.id.clone();
    let name_color = if lit {
        rgb(0xffffff)
    } else if feature.on {
        FOREGROUND()
    } else {
        rgb(DIM)
    };
    #[cfg(test)]
    drawn(format!("row-{id}"), name_color);
    let mark_icon = if f.missing.is_empty() {
        icon("flask-conical", 14., if lit { white(85.) } else { MUTED_FG() })
    } else {
        icon("triangle-alert", 14., rgb(AMBER_400))
    };
    let row_id = SharedString::from(format!("beta-row-{id}"));
    let row_focus = page.stop(&row_id, cx);
    let button = div()
        .id(row_id.clone())
        .debug_selector(move || row_id.to_string())
        .relative()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_2()
        .self_stretch()
        .rounded(px(RADIUS_MD))
        .map(|button| if desktop { button.pl_2() } else { button.py_2() })
        .child(mark_icon)
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .debug_selector({
                            let id = id.clone();
                            move || format!("beta-row-{id}-name")
                        })
                        .line_height(relative(1.4))
                        .text_color(name_color)
                        .map(|name| {
                            if desktop {
                                name.text_size(px(13.)).truncate()
                            } else {
                                name.text_size(px(14.))
                            }
                        })
                        .child(feature.name.clone()),
                )
                .when_some(controls.error.clone().filter(|_| !desktop), |name, error| {
                    name.child(div().tw_text_xs().text_color(DESTRUCTIVE()).child(error))
                }),
        )
        .when(feature.status == "iterate", |button| button.child(iterate(lit)));
    let button = pressable(
        button,
        &row_focus,
        BUTTON_KEYS,
        Some(act(cx, {
            let id = id.clone();
            move |root, _, cx| root.pick_beta(&id, cx)
        })),
    );
    let switch_id = SharedString::from(format!("beta-row-switch-{id}"));
    let switch_focus = page.stop(&switch_id, cx);
    let on = feature.on;
    let toggle = Rc::new(act(cx, move |root, _, cx| root.toggle_beta(&id, !on, cx)));
    let by_key = toggle.clone();
    let switch = stretch_switch(switch_id.clone(), on, SwitchSize::Sm, controls.enabled, move |button| {
        let button = button
            .relative()
            .w(px(52.))
            .self_stretch()
            .min_h(px(if desktop { ROW } else { PHONE_ROW }));
        if desktop { button } else { button.justify_end() }
    })
    .focus_handle(&switch_focus)
    .on_change(move |_, window, cx| toggle(window, cx));
    let switch = div()
        .debug_selector(move || switch_id.to_string())
        .flex()
        .flex_none()
        .self_stretch()
        .child(switch)
        .when(controls.enabled, |holder| {
            act_on_key_down(holder, &switch_focus, move |window, cx| by_key(window, cx))
        });
    let row = div()
        .relative()
        .flex()
        .items_center()
        .min_h(px(if desktop { ROW } else { PHONE_ROW }))
        .map(|row| {
            if desktop {
                row.rounded(px(RADIUS_MD))
            } else {
                row.border_b_1().border_color(white(7.))
            }
        })
        .child(button)
        .child(switch);
    if lit { mark.under(row) } else { row.into_any_element() }
}

/// 「改善中」, the only state a row shows in words, as all the others are on trial: gasho-web's `Badge` (`outline`),
/// `h-auto shrink-0 px-1.5 py-px text-[10.5px] font-normal`, its words in a `py-px` span of their own.
fn iterate(lit: bool) -> Div {
    div()
        .debug_selector(|| "beta-iterate".into())
        .flex_none()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .rounded_full()
        .border_1()
        .border_color(if lit { white(50.) } else { white(20.) })
        .px(px(6.))
        .py(px(1.))
        .text_size(px(10.5))
        .text_color(if lit { white(85.) } else { MUTED_FG() })
        .child(div().py(px(1.)).child("改善中"))
}

/// What the detail says of a feature's state, under its name.
fn state_text(f: &Shown) -> &'static str {
    if f.enabled {
        "有効"
    } else if !f.feature.on {
        "Off"
    } else if !f.missing.is_empty() {
        "部品が足りないので、有効になっていません"
    } else {
        "有効になっていません"
    }
}

fn on_off(on: bool) -> &'static str {
    if on { "On" } else { "Off" }
}

fn detail(f: &Shown, phone: bool, controls: &Controls, page: &Page, cx: &Context<Root>) -> Div {
    let feature = f.feature;
    let id = feature.id.clone();
    let short = feature.on && !f.enabled && !f.missing.is_empty();
    #[cfg(test)]
    drawn(
        "detail-state".into(),
        rgb(if short { rgb(AMBER_400) } else { MUTED_FG() }),
    );
    let requires = requires_text(feature);
    let switch_id = SharedString::from("beta-detail-switch");
    let switch_focus = page.stop(&switch_id, cx);
    let on = feature.on;
    let toggle = Rc::new({
        let id = id.clone();
        act(cx, move |root, _, cx| root.toggle_beta(&id, !on, cx))
    });
    let by_key = toggle.clone();
    let switch = stretch_switch(switch_id.clone(), on, SwitchSize::Md, controls.enabled, |button| {
        button.h(px(44.)).px_1()
    })
    .focus_handle(&switch_focus)
    .leading(div().tw_text_xs().text_color(MUTED_FG()).child(on_off(on)))
    .on_change(move |_, window, cx| toggle(window, cx));
    let switch = div()
        .debug_selector(move || switch_id.to_string())
        .flex()
        .flex_none()
        .child(switch)
        .when(controls.enabled, |holder| {
            act_on_key_down(holder, &switch_focus, move |window, cx| by_key(window, cx))
        });
    let cell = || div().py_2().border_t_1().border_color(white(8.));
    let label_width = px(if phone { 92. } else { 120. });
    let info_row = |label: &'static str, value: Div, last: bool| {
        div()
            .flex()
            .when(last, |row| row.border_b_1().border_color(white(8.)))
            .child(cell().w(label_width).flex_none().text_color(MUTED_FG()).child(label))
            .child(value.flex_1().min_w_0())
    };

    div()
        .debug_selector(|| "beta-detail".into())
        .flex()
        .flex_col()
        .gap_5()
        .min_w_0()
        .when(phone, |detail| {
            let back = SharedString::from("beta-back");
            let focus = page.stop(&back, cx);
            detail.child(pressable(
                div()
                    .id(back.clone())
                    .debug_selector(move || back.to_string())
                    .mb(px(-8.))
                    .flex()
                    .h(px(44.))
                    .items_center()
                    .gap(px(2.))
                    .self_start()
                    .pr_2()
                    .tw_text_sm()
                    .text_color(rgb(LINK))
                    .child(icon("chevron-left", 18., rgb(LINK)))
                    .child("Beta 機能"),
                &focus,
                BUTTON_KEYS,
                Some(act(cx, |root, _, cx| root.beta_list(cx))),
            ))
        })
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap(px(14.))
                        .child(
                            div()
                                .debug_selector(|| "beta-detail-icon".into())
                                .flex_none()
                                .size(px(44.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(RADIUS_LG))
                                .border_1()
                                .border_color(white(8.))
                                .bg(rgb(ICON_BOX))
                                .child(icon("flask-conical", 22., rgb(SOFT))),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .child(
                                    div()
                                        .debug_selector(|| "beta-detail-name".into())
                                        .text_size(px(17.))
                                        .line_height(relative(1.4))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(feature.name.clone()),
                                )
                                .child(
                                    div()
                                        .debug_selector(|| "beta-detail-state".into())
                                        .mt(px(2.))
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_2()
                                        .tw_text_xs()
                                        .text_color(rgb(if short { rgb(AMBER_400) } else { MUTED_FG() }))
                                        .child(state_text(f))
                                        .when(feature.status == "iterate", |state| state.child(iterate(false))),
                                )
                                .when_some(controls.error.clone(), |side, error| {
                                    side.child(
                                        div()
                                            .debug_selector(|| "beta-detail-error".into())
                                            .mt_1()
                                            .tw_text_xs()
                                            .text_color(DESTRUCTIVE())
                                            .child(error),
                                    )
                                }),
                        ),
                )
                .child(switch),
        )
        .child(
            div()
                .debug_selector(|| "beta-detail-description".into())
                .max_w(px(640.))
                .text_size(px(13.5))
                .line_height(relative(1.75))
                .text_color(rgb(SOFT))
                .child(feature.description.clone()),
        )
        .when(!f.missing.is_empty(), |detail| {
            detail.child(
                div().flex().flex_col().gap_1().children(
                    f.missing
                        .iter()
                        .filter_map(|missing| missing_text(missing))
                        .map(|text| {
                            div()
                                .flex()
                                .items_start()
                                .gap_2()
                                .text_size(px(12.5))
                                .line_height(relative(1.6))
                                .text_color(rgb(AMBER_400))
                                .child(div().mt(px(3.)).child(icon("triangle-alert", 14., rgb(AMBER_400))))
                                .child(text)
                        }),
                ),
            )
        })
        .child(
            div()
                .debug_selector(|| "beta-info".into())
                .max_w(px(640.))
                .child(
                    div()
                        .mb(px(6.))
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(DIM))
                        .child("情報"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .text_size(px(12.5))
                        .child(info_row(
                            "ID",
                            cell().child(div().font_family(MONO).tw_text_xs().child(feature.id.clone())),
                            false,
                        ))
                        .child(info_row(
                            "要る部品",
                            cell().child(if requires.is_empty() {
                                "なし".to_owned()
                            } else {
                                requires.join("、")
                            }),
                            false,
                        ))
                        .child(info_row("既定", cell().child(on_off(feature.default)), false))
                        .child(info_row(
                            "元の Issue",
                            cell().child(issue("beta-detail-epic", &feature.epic, Some(LINK), page, cx)),
                            false,
                        ))
                        .child(info_row(
                            "判定の Issue",
                            match &feature.judge {
                                Some(judge) => cell().child(issue("beta-detail-judge", judge, Some(LINK), page, cx)),
                                None => cell().text_color(MUTED_FG()).child("まだありません"),
                            },
                            true,
                        )),
                ),
        )
        .when(feature.chosen, |detail| {
            let reset = SharedString::from("beta-detail-reset");
            let focus = page.stop(&reset, cx);
            let enabled = controls.enabled;
            // `inline-flex h-8 items-center gap-1.5 self-start rounded-[7px] border border-white/[0.12] px-3 text-xs
            // hover:border-border-hover disabled:cursor-not-allowed disabled:opacity-40`.
            let button = div()
                .id(reset.clone())
                .debug_selector(move || reset.to_string())
                .flex()
                .h_8()
                .items_center()
                .gap(px(6.))
                .self_start()
                .rounded(px(7.))
                .border_1()
                .border_color(white(12.))
                .px_3()
                .tw_text_xs()
                .text_color(FOREGROUND())
                .when(!enabled, |button| button.cursor_not_allowed().opacity(0.4))
                .child(icon("rotate-ccw", 13., FOREGROUND()))
                .child(format!("既定（{}）に戻す", on_off(feature.default)))
                .hover_now(|style| style.border_color(border_hover()));
            detail.child(pressable(
                button,
                &focus,
                BUTTON_KEYS,
                enabled.then(|| act(cx, move |root, _, cx| root.set_beta(&id, None, cx))),
            ))
        })
}

// --- A card each ---

// --- Words ---

/// An Issue named as `owner/repo#123`, a link to it (`underline underline-offset-2 hover:text-foreground`, in `color`
/// or the color it is in) that Tab comes to and Enter opens; as it is written otherwise.
fn issue(id: &str, issue: &str, color: Option<u32>, page: &Page, cx: &Context<Root>) -> AnyElement {
    let Some(url) = issue_url(issue) else {
        return div().child(issue.to_owned()).into_any_element();
    };
    let id = SharedString::from(id.to_owned());
    let focus = page.stop(&id, cx);
    let link = div()
        .id(id.clone())
        .debug_selector(move || id.to_string())
        .underline()
        .cursor_pointer()
        .when_some(color, |link, color| link.text_color(rgb(color)))
        .child(issue.to_owned())
        .hover_now(|style| style.text_color(FOREGROUND()));
    pressable(
        link,
        &focus,
        LINK_KEYS,
        Some(move |_: &mut Window, cx: &mut App| cx.open_url(&url)),
    )
    .into_any_element()
}

/// The parts a feature needs, as the screen says them: 「gasho-web 1.43.0 以上」.
fn requires_text(feature: &BetaFeature) -> Vec<String> {
    [
        ("gasho-web", feature.requires.web.as_deref()),
        ("gasho-daemon", feature.requires.daemon.as_deref()),
    ]
    .into_iter()
    .filter_map(|(part, version)| version.map(|version| format!("{part} {version} 以上")))
    .collect()
}

/// What the screen says of a part that is not there; nothing for a reason it does not know.
fn missing_text(missing: &BetaMissing) -> Option<String> {
    let part = match missing.part.as_str() {
        "web" => "gasho-web",
        "daemon" => "gasho-daemon",
        part => part,
    };
    // A gasho-daemon's: on which working server.
    let device = [missing.name.as_deref(), missing.machine.as_deref()]
        .into_iter()
        .flatten()
        .find(|device| !device.is_empty())
        .filter(|_| missing.part == "daemon");
    let place = device.map(|device| format!("{device} の ")).unwrap_or_default();
    let need = &missing.need;
    Some(match missing.reason.as_str() {
        "version" => {
            let have = match missing.have.as_deref() {
                Some(have) if !have.is_empty() => format!("今は {have}"),
                _ => "版が分かりません".to_owned(),
            };
            format!("{place}{part} の更新が要ります（{need} 以上。{have}）。")
        }
        "undeclared" => format!(
            "{place}{part}（{}）は、この機能に対応していません。",
            missing.have.as_deref().unwrap_or("版が分からないもの")
        ),
        "offline" => format!("{part}（{need} 以上）がつながっていません。"),
        _ => return None,
    })
}

fn issue_url(issue: &str) -> Option<String> {
    let (repo, number) = issue.split_once('#')?;
    let (owner, name) = repo.split_once('/')?;
    let valid = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
    (valid(owner)
        && valid(name)
        && !number.starts_with('0')
        && !number.is_empty()
        && number.bytes().all(|b| b.is_ascii_digit()))
    .then(|| format!("https://github.com/{repo}/issues/{number}"))
}

#[cfg(test)]
mod view_tests {
    use gasho_gpui::state::{BetaInfo, BetaRequirements};
    use serde_json::json;

    use super::*;

    fn missing(part: &str, reason: &str, have: Option<&str>, machine: Option<&str>, name: Option<&str>) -> BetaMissing {
        BetaMissing {
            part: part.into(),
            need: if part == "web" { "1.43.0" } else { "1.30.0" }.into(),
            reason: reason.into(),
            have: have.map(Into::into),
            machine: machine.map(Into::into),
            name: name.map(Into::into),
        }
    }

    // gasho-web's `missingText` (`lib/beta.ts`).
    #[test]
    fn missing_text_says_what_gasho_web_says() {
        for (missing, text) in [
            (
                missing("daemon", "version", Some("1.29.0"), Some("m1"), Some("ノート")),
                Some("ノート の gasho-daemon の更新が要ります（1.30.0 以上。今は 1.29.0）。"),
            ),
            (
                missing("daemon", "version", None, Some("m1"), Some("")),
                Some("m1 の gasho-daemon の更新が要ります（1.30.0 以上。版が分かりません）。"),
            ),
            (
                missing("daemon", "version", Some(""), None, None),
                Some("gasho-daemon の更新が要ります（1.30.0 以上。版が分かりません）。"),
            ),
            (
                missing("daemon", "undeclared", Some("1.30.0"), None, None),
                Some("gasho-daemon（1.30.0）は、この機能に対応していません。"),
            ),
            (
                missing("daemon", "undeclared", None, Some("m1"), None),
                Some("m1 の gasho-daemon（版が分からないもの）は、この機能に対応していません。"),
            ),
            (
                missing("daemon", "offline", None, Some("m1"), Some("ノート")),
                Some("gasho-daemon（1.30.0 以上）がつながっていません。"),
            ),
            (
                missing("web", "version", Some("1.42.0"), Some("m1"), None),
                Some("gasho-web の更新が要ります（1.43.0 以上。今は 1.42.0）。"),
            ),
            (
                missing("web", "undeclared", Some("1.43.0"), None, None),
                Some("gasho-web（1.43.0）は、この機能に対応していません。"),
            ),
            (missing("daemon", "later", None, None, None), None),
        ] {
            assert_eq!(missing_text(&missing).as_deref(), text, "{missing:?}");
        }
    }

    #[test]
    fn issue_url_links_only_owner_repo_and_number() {
        assert_eq!(
            issue_url("4rtofl/Gasho.Epic#262").as_deref(),
            Some("https://github.com/4rtofl/Gasho.Epic/issues/262")
        );
        assert_eq!(
            issue_url("a_b/c-d.e#10").as_deref(),
            Some("https://github.com/a_b/c-d.e/issues/10")
        );
        for issue in [
            "not an issue",
            "",
            "#262",
            "4rtofl#262",
            "4rtofl/Gasho.Epic",
            "4rtofl/Gasho.Epic#",
            "4rtofl/Gasho.Epic#0",
            "4rtofl/Gasho.Epic#0262",
            "4rtofl/Gasho.Epic#26a",
            "4rtofl/Gasho.Epic#-1",
            "4rtofl/Gasho.Epic#1#2",
            "/Gasho.Epic#262",
            "4rtofl/#262",
            "4rtofl/Gasho/Epic#262",
            "4rtofl/Gasho Epic#262",
            "4rtofl/Gasho.Epic?#262",
        ] {
            assert_eq!(issue_url(issue), None, "{issue}");
        }
    }

    fn feature(id: &str, enabled: bool, on: bool, missing: Vec<BetaMissing>) -> BetaFeature {
        BetaFeature {
            id: id.into(),
            name: "サンプル".into(),
            description: "説明".into(),
            epic: "4rtofl/Gasho.Epic#1".into(),
            judge: None,
            status: "trial".into(),
            default: false,
            on,
            chosen: false,
            enabled,
            requires: BetaRequirements::default(),
            missing,
        }
    }

    // gasho-web's `stateText`, of whether this app uses the feature.
    #[test]
    fn the_state_follows_the_hub_then_the_setting_then_the_missing_parts() {
        let machines = Machines::default();
        let short = || vec![missing("daemon", "offline", None, None, None)];
        for (feature, expected) in [
            (feature("x", true, true, vec![]), "有効"),
            (feature("x", true, false, short()), "有効"),
            (feature("x", false, false, vec![]), "Off"),
            (feature("x", false, false, short()), "Off"),
            (
                feature("x", false, true, short()),
                "部品が足りないので、有効になっていません",
            ),
            (feature("x", false, true, vec![]), "有効になっていません"),
        ] {
            assert_eq!(state_text(&shown(&machines, &feature)), expected, "{feature:?}");
        }
    }

    // A feature this app does not name (it names none now) is as gasho-hub says: enabled where it says so, and what it
    // finds missing, gasho-web too.
    #[test]
    fn a_feature_this_app_does_not_name_is_as_gasho_hub_says() {
        let web = || missing("web", "undeclared", None, None, None);
        let daemon = || missing("daemon", "offline", None, None, None);
        let used = feature("used-feature", true, true, vec![]);
        let short = feature("work-steps", false, true, vec![web(), daemon()]);
        let other = feature("future-feature", false, true, vec![web()]);
        let mut machines = Machines::default();
        machines.beta = serde_json::from_value(json!({"channel": "beta", "features": []})).unwrap();
        if let Some(beta) = machines.beta.as_mut() {
            beta.features = vec![used.clone(), short.clone(), other.clone()];
        }
        let used = shown(&machines, &used);
        assert!(used.enabled);
        assert!(used.missing.is_empty());
        assert_eq!(state_text(&used), "有効");
        let short = shown(&machines, &short);
        assert!(!short.enabled);
        assert_eq!(short.missing, [&web(), &daemon()]);
        let other = shown(&machines, &other);
        assert!(!other.enabled);
        assert_eq!(other.missing, [&web()]);
        assert_eq!(state_text(&other), "部品が足りないので、有効になっていません");
    }

    // gasho-web's `findFeatures`: by name, case ignored, or by id.
    #[test]
    fn a_feature_is_found_by_its_name_case_ignored_or_its_id() {
        let mut feature = feature("work-steps", false, true, vec![]);
        feature.name = "Work Steps の Stepper".into();
        for (typed, hit) in [
            ("", true),
            ("work steps", true),
            ("STEPPER", true),
            ("  stepper ", true),
            ("work-steps", true),
            ("ステップ", false),
        ] {
            assert_eq!(found(&feature, typed.trim().to_lowercase().as_str()), hit, "{typed}");
        }
    }

    // gasho-web's `BetaView`: the shape of the list before the first snapshot, then what it says of a Gasho server with
    // no Beta features, on Stable, or with none listed, in that order.
    #[test]
    fn with_no_feature_to_list_the_screen_says_why_as_gasho_web() {
        let mut machines = Machines::default();
        assert_eq!(empty(&machines), Some(Empty::Loading));
        machines.received = true;
        assert_eq!(empty(&machines), Some(Empty::Unsupported));
        let beta = |channel: &str, features: Vec<BetaFeature>| BetaInfo {
            channel: channel.into(),
            features,
            concluded: vec![],
        };
        machines.beta = Some(beta("stable", vec![feature("work-steps", true, true, vec![])]));
        assert_eq!(empty(&machines), Some(Empty::Stable));
        machines.beta = Some(beta("beta", vec![]));
        assert_eq!(empty(&machines), Some(Empty::NoFeature));
        machines.beta = Some(beta("beta", vec![feature("work-steps", true, true, vec![])]));
        assert_eq!(empty(&machines), None);

        assert_eq!(Empty::Loading.note(), None, "a skeleton in its place");
        assert_eq!(
            Empty::Unsupported.note(),
            Some("この Gasho サーバーは、Beta 機能に対応していません。Gasho サーバーを更新してください。")
        );
        assert_eq!(
            Empty::Stable.note(),
            Some("Stable チャネルでは、Beta 機能はすべて Off です。")
        );
        assert_eq!(Empty::NoFeature.note(), Some("今は、機能はありません。"));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{net::TcpListener, sync::mpsc, thread};

    use serde_json::{Value, json};

    use super::{super::tests::root_for_test, *};
    use crate::ui::ws;

    #[test]
    fn beta_actions_wait_for_hub_state_and_stop_on_stable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                let message: Value = serde_json::from_str(text.as_str()).unwrap();
                if matches!(message["type"].as_str(), Some("features" | "beta.set")) {
                    sent_tx.send(message).unwrap();
                }
            }
        });
        let next = move || sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let event = |message| ws::Event::Message(serde_json::from_value(message).unwrap());
        let id = "used-feature";

        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.go(Route::Home, cx);
                root.go(Route::Beta, cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home));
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
                            connected_tx.send(event).ok();
                        }
                    },
                )
                .unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                root.ws_event(connected_rx.recv_timeout(Duration::from_secs(5)).unwrap(), cx);
                assert_eq!(next()["beta"], json!(BETA_FEATURES));

                let mut beta = json!({
                    "channel":"beta",
                    "features":[{
                        "id":id, "name":"アカウント選択", "description":"起動時に選ぶ", "epic":"4rtofl/Gasho.Epic#498",
                        "status":"trial", "default":true, "on":true, "chosen":false, "enabled":true
                    }]
                });
                root.ws_event(event(json!({"type":"snapshot", "machines":[], "beta":beta})), cx);
                root.go(Route::Beta, cx);
                root.set_beta(id, Some(false), cx);
                let off = next();
                assert_eq!(off["on"], false);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.route == Route::Beta && live.machines.beta_features().unwrap()[0].on
                        && matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))));
                root.ws_event(event(json!({"type":"server.result", "requestId":"unrelated", "result":{"ok":true}})), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if matches!(live.beta_changes.get(id), Some(Change::Pending { .. }))));

                beta["features"][0]["on"] = json!(false);
                beta["features"][0]["chosen"] = json!(true);
                beta["features"][0]["enabled"] = json!(false);
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.ws_event(event(json!({"type":"server.result", "requestId":off["requestId"], "result":{"ok":true}})), cx);
                // Changed, nothing is said of it: the switch shows it ("設定を保存しました。" is not left).
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if !live.machines.beta_features().unwrap()[0].on && !live.beta_changes.contains_key(id)));

                root.set_beta(id, Some(true), cx);
                let on = next();
                assert_eq!(on["on"], true);
                root.ws_event(event(json!({
                    "type":"server.result", "requestId":on["requestId"], "result":{"ok":false, "error":"サーバーの理由"}
                })), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if matches!(live.beta_changes.get(id), Some(Change::Error(message)) if message == "サーバーの理由")));

                root.set_beta(id, None, cx);
                let reset = next();
                assert_eq!(reset["on"], Value::Null);
                assert!(reset.get("on").is_some());
                beta["features"][0]["on"] = json!(true);
                beta["features"][0]["chosen"] = json!(false);
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.ws_event(event(json!({"type":"server.result", "requestId":reset["requestId"], "result":{"ok":true}})), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.machines.beta_features().unwrap()[0].on
                        && !live.machines.beta_features().unwrap()[0].chosen
                        && !live.beta_changes.contains_key(id)));

                beta["channel"] = json!("stable");
                root.ws_event(event(json!({"type":"beta", "beta":beta})), cx);
                root.set_beta(id, Some(true), cx);
                assert!(matches!(&root.screen, Screen::Connected(live)
                    if live.machines.beta_features().is_none() && !live.beta_changes.contains_key(id)));
                root.go(Route::Home, cx);
                root.go(Route::Beta, cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        server.join().unwrap();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod screen_tests {
    use std::time::Duration;

    use gpui::{Bounds, Entity, Hsla, Pixels, TestAppContext, VisualTestContext, point, size};
    use serde_json::{Value, json};

    use super::super::input::InputEvent;
    use super::super::layout_mark::{self, PROGRESS};
    use super::super::{parts::window_for_test, tests::root_for_test};
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    fn feature(id: &str, name: &str, on: bool, enabled: bool) -> Value {
        json!({
            "id": id, "name": name, "description": "説明", "epic": "4rtofl/Gasho.Epic#659",
            "status": "trial", "default": true, "on": on, "chosen": false, "enabled": enabled
        })
    }

    /// Four features: two enabled, one being improved and turned Off, and one short of parts.
    fn features() -> Vec<Value> {
        let used = feature("used-feature", "アカウント選択", true, true);
        let mut off = feature("work-steps", "作業の工程", false, false);
        off["status"] = json!("iterate");
        off["chosen"] = json!(true);
        off["judge"] = json!("4rtofl/Gasho.Epic#702");
        let mut other = feature("future-feature", "まだ使わない機能", true, false);
        other["missing"] = json!([{"part": "web", "need": "1.43.0", "reason": "undeclared"}]);
        vec![feature("beta-screen", "Beta 機能の画面", true, true), used, off, other]
    }

    fn screen(app: &mut TestAppContext, width: f32, features: Vec<Value>) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.beta = serde_json::from_value(json!({"channel": "beta", "features": features})).unwrap();
            live.machines.received = true;
            root.go(Route::Beta, cx);
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        layout_mark::tests::MARK.set(None);
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
        cx.debug_bounds(selector.to_owned().leak())
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    fn drawn_color(of: &str) -> Hsla {
        DRAWN
            .with_borrow(|drawn| drawn.get(of).copied())
            .unwrap_or_else(|| panic!("{of} is not drawn"))
    }

    fn asked(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| root.beta_page.asked.clone())
    }

    // `views/beta-columns.tsx` on a computer: the list `minmax(240px,340px)` beside the detail in a frame
    // `rounded-[10px] border border-white/10 bg-[#111111]`; the search box `h-[30px]` in `p-2.5`; the rows
    // `min-h-[34px]` in `px-1.5`, the first lit at once; the detail in `px-8 pt-7`, its flask in a box of 44.
    #[gpui::test]
    fn on_a_computer_the_list_lies_beside_the_detail_of_the_first(app: &mut TestAppContext) {
        let (_, cx) = screen(app, 1280., features());
        let (frame, list, side) = (at(cx, "beta-frame"), at(cx, "beta-list"), at(cx, "beta-detail-side"));
        assert_eq!(list.size.width, px(340.));
        assert_eq!(list.origin, frame.origin + gpui::point(px(1.), px(1.)));
        assert_eq!(side.left(), list.right());
        let bar = at(cx, "search-bar");
        assert_eq!(bar.size.height, px(30.));
        assert_eq!(bar.origin, list.origin + gpui::point(px(10.), px(10.)));
        let rows = at(cx, "beta-rows");
        assert_eq!(rows.top(), bar.bottom() + px(10.));
        let first = at(cx, "beta-row-beta-screen");
        let second = at(cx, "beta-row-used-feature");
        assert_eq!(first.origin, rows.origin + gpui::point(px(6.), px(0.)));
        assert_eq!(first.size.height, px(34.));
        assert_eq!(second.top(), first.bottom());
        let switch = at(cx, "beta-row-switch-beta-screen");
        assert_eq!(switch.size, size(px(52.), px(34.)));
        assert_eq!(switch.right(), rows.right() - px(6.));
        assert_eq!(
            layout_mark::tests::MARK.get(),
            Some(Bounds::from_corners(first.origin, switch.bottom_right())),
            "under the first row, at once"
        );
        assert_eq!(layout_mark::tests::COLOR.get(), Some(rgb(0x2f6fde)));
        assert_eq!(drawn_color("row-beta-screen"), Hsla::from(rgb(0xffffff)));
        assert_eq!(drawn_color("row-used-feature"), Hsla::from(FOREGROUND()));
        assert_eq!(drawn_color("row-work-steps"), Hsla::from(rgb(DIM)), "Off");

        let detail = at(cx, "beta-detail");
        assert_eq!(detail.origin, side.origin + gpui::point(px(32.), px(28.)));
        let icon = at(cx, "beta-detail-icon");
        assert_eq!(icon.size, size(px(44.), px(44.)));
        assert_eq!(at(cx, "beta-detail-name").left(), icon.right() + px(14.));
        let switch = at(cx, "beta-detail-switch");
        assert_eq!(switch.size.height, px(44.));
        assert_eq!(switch.right(), detail.right());
        assert!(at(cx, "beta-detail-description").size.width <= px(640.));
        let page = at(cx, "beta-page");
        let title = at(cx, "beta-title");
        assert_eq!(
            title.origin,
            page.origin + gpui::point(px(24.), px(28.)),
            "`md:px-6 md:pt-7`"
        );
        assert_eq!(at(cx, "beta-count").left(), title.right() + px(12.));
        assert_eq!(frame.top(), title.bottom() + px(14.), "`gap-3.5`");
    }

    // `sticky top-0`: scrolled past, the detail stays at the top of the page, down to the bottom of the long list.
    #[gpui::test]
    fn scrolled_past_the_detail_stays_at_the_top_of_the_page(app: &mut TestAppContext) {
        let mut many = features();
        many.extend((0..30).map(|i| feature(&format!("more-{i}"), &format!("機能 {i}"), true, true)));
        let (root, cx) = screen(app, 1280., many);
        // Lower than the detail is tall.
        cx.simulate_resize(size(px(1280.), px(300.)));
        redraw(&root, cx);
        let (side, frame) = (at(cx, "beta-detail-side"), at(cx, "beta-frame"));
        assert!(
            frame.size.height > side.size.height + px(400.),
            "the list is the taller"
        );
        let scroll = root.read_with(cx, |root, _| root.beta_page.scroll.clone());
        let viewport = scroll.bounds();
        scroll.set_offset(point(px(0.), px(-300.)));
        redraw(&root, cx);
        assert_eq!(at(cx, "beta-frame").top(), frame.top() - px(300.));
        assert_eq!(
            at(cx, "beta-detail-side").top(),
            viewport.top(),
            "at the top of the page"
        );
        let rows = at(cx, "beta-rows");
        assert_eq!(
            cx.debug_bounds("search-bar").map(|bar| bar.top()),
            Some(frame.top() + px(11.) - px(300.))
        );
        scroll.set_offset(point(px(0.), px(-100_000.)));
        redraw(&root, cx);
        let (side, frame) = (at(cx, "beta-detail-side"), at(cx, "beta-frame"));
        assert_eq!(
            side.bottom(),
            frame.bottom() - px(1.),
            "down to the bottom of the list's column"
        );
        assert!(rows.bottom() > side.bottom());
    }

    // framer-motion's `layoutId="beta-row"` by `motionTransitions.springSmooth` (200/28/0.85).
    #[gpui::test]
    fn a_row_picked_shows_its_detail_and_the_lit_slides_to_it_by_spring_smooth(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        let from = layout_mark::tests::MARK.get().expect("drawn");
        let row = at(cx, "beta-row-work-steps");
        let center = row.center();
        cx.simulate_click(center, gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(asked(&root, cx).as_deref(), Some("work-steps"));
        cx.executor().advance_clock(MS * 60);
        redraw(&root, cx);
        let smooth = Spring::SMOOTH.set_off(0., PROGRESS, 0.);
        let along = smooth.value(0.06) / PROGRESS;
        let sliding = layout_mark::tests::MARK.get().expect("drawn");
        assert!(
            (f32::from(sliding.top() - from.top()) - f32::from(row.top() - from.top()) * along).abs() < 0.05,
            "{sliding:?}, {along}"
        );
        cx.executor().advance_clock(smooth.duration());
        redraw(&root, cx);
        assert_eq!(layout_mark::tests::MARK.get().map(|mark| mark.origin), Some(row.origin));
        assert_eq!(drawn_color("row-work-steps"), Hsla::from(rgb(0xffffff)));
        assert_eq!(drawn_color("row-beta-screen"), Hsla::from(FOREGROUND()));
        // Its detail: being improved, chosen, with its judge.
        at(cx, "beta-detail-reset");
        at(cx, "beta-detail-judge");
        at(cx, "beta-iterate");
    }

    // An enabled feature reads 有効, and counts so; one short of parts is marked in amber.
    #[gpui::test]
    fn the_state_is_whether_this_app_uses_the_feature(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        root.update(cx, |root, cx| root.pick_beta("used-feature", cx));
        redraw(&root, cx);
        assert_eq!(drawn_color("detail-state"), Hsla::from(MUTED_FG()));
        root.update(cx, |root, cx| root.pick_beta("future-feature", cx));
        redraw(&root, cx);
        assert_eq!(
            drawn_color("detail-state"),
            Hsla::from(rgb(AMBER_400)),
            "short of parts"
        );
        let count = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let features = live.machines.beta_features().unwrap_or_default();
            features.iter().filter(|f| shown(&live.machines, f).enabled).count()
        });
        assert_eq!(count, 2, "the screen and アカウント選択");
    }

    // On a phone the list is the first screen (`min-h-[50px]` rows, a search box `h-9`), and a row opens its detail
    // in its place, which 「‹ Beta 機能」 goes back from.
    #[gpui::test]
    fn on_a_phone_a_row_opens_its_detail_in_the_list_s_place(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 600., features());
        assert!(cx.debug_bounds("beta-frame").is_none());
        assert!(cx.debug_bounds("beta-detail").is_none(), "none picked");
        assert_eq!(at(cx, "search-bar").size.height, px(36.));
        let row = at(cx, "beta-row-work-steps");
        assert_eq!(at(cx, "beta-row-switch-work-steps").size.height, px(50.));
        assert_eq!(layout_mark::tests::MARK.get(), None, "no row lit");
        let page = at(cx, "beta-page");
        assert_eq!(at(cx, "beta-title").top(), page.top() + px(16.), "`pt-4`");
        cx.simulate_click(row.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert!(cx.debug_bounds("beta-rows").is_none());
        assert!(cx.debug_bounds("beta-count").is_none());
        let back = at(cx, "beta-back");
        assert_eq!(back.top(), at(cx, "beta-page").top() + px(4.), "`pt-1`");
        assert_eq!(back.size.height, px(44.));
        assert_eq!(
            at(cx, "beta-detail-switch").top(),
            back.bottom() - px(8.) + px(20.),
            "`-mb-2`, `gap-5`"
        );
        cx.simulate_click(back.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(asked(&root, cx), None);
        at(cx, "beta-rows");
    }

    #[gpui::test]
    fn on_stable_it_lists_no_feature(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.beta = serde_json::from_value(json!({"channel": "stable", "features": []})).unwrap();
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("beta-row-work-steps").is_none());
        assert!(cx.debug_bounds("beta-detail").is_none());
        assert!(cx.debug_bounds("beta-note").is_some(), "it says all are Off on Stable");
    }

    /// Whether `selector` is drawn.
    fn is_drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    // gasho-web's `Loading`: before the first snapshot, the shape of the list and of a detail, and no count. Then, a
    // Gasho server with no Beta features or none listed is told of in a note (`NOTE`) in the frame's place, with no
    // search box and no count.
    #[gpui::test]
    fn the_shape_of_the_list_before_the_first_snapshot_then_a_note_when_none_is_listed(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        let set = |root: &Entity<Root>, cx: &mut VisualTestContext, received: bool, beta: Value| {
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.received = received;
                live.machines.beta = serde_json::from_value(beta).unwrap();
            });
            redraw(root, cx);
        };
        set(&root, cx, false, Value::Null);
        assert!(is_drawn(cx, "beta-loading"));
        assert!(is_drawn(cx, "beta-title"));
        for gone in ["beta-count", "beta-frame", "beta-note"] {
            assert!(!is_drawn(cx, gone), "{gone} is not drawn while loading");
        }
        for beta in [Value::Null, json!({"channel": "beta", "features": []})] {
            set(&root, cx, true, beta.clone());
            assert!(is_drawn(cx, "beta-note"), "{beta}");
            for gone in ["beta-loading", "beta-count", "beta-frame", "search-bar"] {
                assert!(!is_drawn(cx, gone), "{gone} is not drawn with {beta}");
            }
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                assert!(!root.beta_page.searching(live, false), "no search box to type in");
            });
        }
    }

    // gasho-web's buttons and switches: Tab goes from the search box through each row and its switch to the detail's
    // controls and round again; Enter or Space presses the one it is on.
    #[gpui::test]
    fn tab_goes_through_the_controls_and_enter_or_space_presses_them(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        cx.update(|window, _| window.activate_window());
        let query = root.read_with(cx, |root, cx| root.focus(BETA_QUERY, cx));
        let stop = |root: &Entity<Root>, cx: &mut VisualTestContext, id: &str| {
            root.read_with(cx, |root, cx| {
                root.beta_page.stop(&SharedString::from(id.to_owned()), cx)
            })
        };
        let focused = |cx: &mut VisualTestContext, focus: &FocusHandle| cx.update(|window, _| focus.is_focused(window));
        let tab = |cx: &mut VisualTestContext, keys: &str| {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
        };
        // The search box's own Tab, as the window's subscription to it takes it.
        let from_query = |root: &Entity<Root>, cx: &mut VisualTestContext, back: bool| {
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.input_event(BETA_QUERY, &InputEvent::Tab { back }, window, cx)
                })
            });
            cx.run_until_parked();
        };
        tab(cx, "tab");
        assert!(focused(cx, &query), "the search box first");
        from_query(&root, cx, false);
        let first = stop(&root, cx, "beta-row-beta-screen");
        assert!(focused(cx, &first), "then the first row");
        tab(cx, "tab");
        let next = stop(&root, cx, "beta-row-switch-beta-screen");
        assert!(focused(cx, &next), "and its switch");
        tab(cx, "shift-tab");
        assert!(focused(cx, &first), "back");
        for _ in 0..4 {
            tab(cx, "tab");
        }
        let third = stop(&root, cx, "beta-row-work-steps");
        assert!(focused(cx, &third));
        tab(cx, "enter");
        assert_eq!(asked(&root, cx).as_deref(), Some("work-steps"));
        assert!(focused(cx, &third), "the focus stays");

        // Space on a row's switch: the detail follows it, and says what failed (here, with no connection).
        tab(cx, "shift-tab");
        let next = stop(&root, cx, "beta-row-switch-used-feature");
        assert!(focused(cx, &next));
        tab(cx, "space");
        assert_eq!(asked(&root, cx).as_deref(), Some("used-feature"));
        at(cx, "beta-detail-error");

        // From the search box back, round to the last: the detail's last control.
        cx.update(|window, cx| window.focus(&query, cx));
        from_query(&root, cx, true);
        let next = stop(&root, cx, "beta-detail-epic");
        assert!(focused(cx, &next), "its Issue's link");
    }

    // gasho-web's list beside the detail says what failed of the switch pressed last only; opened again, the screen
    // has forgotten it.
    #[gpui::test]
    fn what_failed_is_said_of_the_last_changed_and_forgotten_as_the_screen_opens_again(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        let failed = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let mut failed: Vec<String> = live
                    .beta_changes
                    .iter()
                    .filter(|(_, change)| matches!(change, Change::Error(_)))
                    .map(|(id, _)| id.clone())
                    .collect();
                failed.sort();
                failed
            })
        };
        // With no connection, each fails.
        root.update(cx, |root, cx| root.toggle_beta("used-feature", false, cx));
        assert_eq!(failed(&root, cx), ["used-feature"]);
        root.update(cx, |root, cx| root.toggle_beta("work-steps", true, cx));
        assert_eq!(failed(&root, cx), ["work-steps"]);
        root.update(cx, |root, cx| root.go(Route::Beta, cx));
        assert_eq!(failed(&root, cx), ["work-steps"], "the same screen");
        root.update(cx, |root, cx| {
            root.go(Route::Home, cx);
            root.go(Route::Beta, cx);
        });
        assert!(failed(&root, cx).is_empty());
    }

    // gasho-web's `IOSSearchBar`: what is typed narrows the list by name or id; Esc clears it, then leaves the box.
    #[gpui::test]
    fn the_search_box_narrows_the_list_and_esc_clears_it_then_leaves(app: &mut TestAppContext) {
        let (root, cx) = screen(app, 1280., features());
        cx.update(|window, _| window.activate_window());
        let query = root.read_with(cx, |root, cx| root.focus(BETA_QUERY, cx));
        cx.update(|window, cx| window.focus(&query, cx));
        root.update(cx, |root, cx| root.set_value(BETA_QUERY, "FUTURE", cx));
        redraw(&root, cx);
        assert!(cx.debug_bounds("beta-row-work-steps").is_none());
        at(cx, "beta-row-future-feature");
        // The first, searched out of the list, takes its detail with it.
        assert!(cx.debug_bounds("beta-detail").is_none());
        root.update(cx, |root, cx| root.set_value(BETA_QUERY, "どれでもない", cx));
        redraw(&root, cx);
        assert!(cx.debug_bounds("beta-row-future-feature").is_none());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(root.read_with(cx, |root, cx| root.value(BETA_QUERY, cx)), "");
        assert!(cx.update(|window, _| query.is_focused(window)), "still in the box");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!cx.update(|window, _| query.is_focused(window)), "out of the box");
    }
}

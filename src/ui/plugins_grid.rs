// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins screen as a grid of cards, as gasho-web's
//! `views/plugins-grid.tsx` (4rtofl/Gasho.Epic#331): every plugin, installed or in the catalog of GashoPlugins, as a
//! card, narrowed down by the tabs (入れているもの・探す・更新), a genre and the search box. A card adds or updates its
//! plugin where it is; pressed, it opens the plugin's detail (a dialog, or a sheet from the bottom on a narrow window):
//! what it asks Gasho to do, where it runs, how it stands on each working server, and one button to update, disable or
//! enable it, with removing beside it. A removal waits while 「元に戻す」 is offered and is never sent if it is pressed.

use crate::ui::theme::rgb;
use crate::ui::touch::ScrollsDown as _;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::motion::Spring;
use gasho_gpui::plugin::{self, PluginCatalog, PluginEntry, PluginInfo, PluginTab, RunsOn, Tone};
use gasho_gpui::state::{ClientToHub, MachineInfo};
use gpui::Focusable;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, Hsla, SharedString, Stateful, Task, Window, div,
    prelude::*, px,
};

use super::anim::{self, HoverColorsExt, Hovered, Slots, Timing, Way, swap};
use super::devices::row;
use super::dialogs::{Dialog, PLUGIN_DETAIL_PRIORITY, PluginAsk, modal_at};
use super::focus_ring::FocusRingExt;
use super::gauge::Pick;
use super::icons::icon;
use super::peek_card::peek_card;
use super::plugins::{
    Op, Plugins, catalog_status, empty_box, has_settings, state_look, update_all_button, update_all_label, web_unused,
};
use super::scrollbar::ScrollbarsExt;
use super::search_bar::{BarShape, shaped_search_bar};
use super::sheet::sheet;
use super::split_button::{SplitButton, SplitLook, SplitOption};
use super::spotlight_card::spotlight_card;
use super::tab_stops::{Stops, focusable};
use super::tabs::{ListTab, animated_tab_list};
use super::theme::{
    AMBER_400, BACKGROUND, EMERALD_400, FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, RED_400,
    SURFACE_RAISED, TwText, alpha, border, border_hover,
};
use super::undo_toast::UndoToast;
use super::{Link, Live, Root, Screen, trial};

/// What an action of the detail does to the screen.
type RootAct = Rc<dyn Fn(&mut Root, &mut Window, &mut Context<Root>)>;

/// How long 「入れました」「更新しました」 stay on a card's button.
const DONE: Duration = Duration::from_secs(2);
/// How long 「元に戻す」 is offered before the plugin is removed.
pub(super) const UNDO: Duration = Duration::from_secs(5);
/// How long the toast says the plugin was kept, after 「元に戻す」.
const RESTORED: Duration = Duration::from_millis(1400);
/// The narrowest a card of the grid is (`minmax(240px,1fr)`), and the room between them (`gap-3`).
const CARD_MIN: f32 = 240.;
const GAP: f32 = 12.;
/// The window is a desktop's from this wide (`DESKTOP`, `(min-width: 768px)`): the detail is a dialog, the cards a grid.
pub(super) const DESKTOP: f32 = 768.;
/// How far the search box at the page's top right is lowered under the window's buttons
/// ([`super::window_controls`]): from 32 (the page's padding) to 40, 4 below their 36.
const SEARCH_LOWERED: f32 = 8.;

/// What the grid keeps besides what the list keeps.
#[derive(Default)]
pub(super) struct Grid {
    pub(super) tab: PluginTab,
    /// None: every genre.
    pub(super) genre: Option<String>,
    /// 「入れました」 (`true`) or 「更新しました」, by plugin id, until its time is up.
    pub(super) done: HashMap<String, (bool, Task<()>)>,
    pub(super) removal: Removal,
    /// The focus of the tab picked.
    pub(super) tab_focus: Option<FocusHandle>,
    /// The focus of the screen's and the detail's controls Tab goes among.
    pub(super) stops: Stops,
    /// The focus of the detail, which holds Tab among its controls while it is open.
    pub(super) detail_focus: Option<FocusHandle>,
}

/// Removing with 「元に戻す」: the plugin is hidden and 「元に戻す」 offered; once that is no longer offered (its time is
/// up, × is pressed, another plugin is removed, or the screen is left) the removal is sent.
#[derive(Default)]
pub(super) struct Removal {
    pub(super) toast: Option<Entity<UndoToast>>,
    /// The plugin (id, name) whose removal waits while 「元に戻す」 is offered.
    pub(super) waiting: Option<(String, String)>,
    /// The plugins whose removal was sent, or is once the command they wait for is answered: shown as not installed
    /// until they are gone.
    pub(super) sent: HashSet<String>,
}

impl Removal {
    /// The plugins shown as not installed.
    pub(super) fn hidden(&self) -> HashSet<String> {
        let mut hidden = self.sent.clone();
        hidden.extend(self.waiting.as_ref().map(|(id, _)| id.clone()));
        hidden
    }
}

impl Root {
    fn grid_pick_tab(&mut self, tab: PluginTab, cx: &mut Context<Self>) {
        self.plugins.grid.tab = tab;
        cx.notify();
    }

    fn grid_pick_genre(&mut self, genre: Option<String>, cx: &mut Context<Self>) {
        self.plugins.grid.genre = genre;
        cx.notify();
    }

    /// 「入れる」: a plugin being removed (「元に戻す」 still offered) is kept; one that asks Gasho to do something is added
    /// after the dialog says what (`asked`: it has, or the detail shows it already).
    pub(super) fn grid_install(&mut self, id: &str, asked: bool, undo: bool, cx: &mut Context<Self>) {
        if self.plugins.grid.removal.waiting.as_ref().is_some_and(|(w, _)| w == id) {
            if undo {
                self.grid_undo(cx);
            }
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(plugin) = live
            .machines
            .catalog
            .as_ref()
            .and_then(|c| c.plugins.iter().find(|p| p.id == id))
            .cloned()
        else {
            return;
        };
        if !asked && !plugin.asks().is_empty() {
            self.open_dialog(
                Dialog::Plugin(super::dialogs::PluginConfirm::new(PluginAsk::InstallFromGrid(
                    Box::new(plugin),
                ))),
                cx,
            );
            return;
        }
        let plugin_id = plugin.id.clone();
        self.plugin_command(
            &plugin.id,
            Op::Put,
            |request_id| ClientToHub::PluginInstall {
                request_id,
                plugin: plugin_id,
            },
            cx,
        );
    }

    /// A card's 「入れました」「更新しました」, for 2 seconds.
    pub(super) fn grid_done(&mut self, plugin: &str, installed: bool, cx: &mut Context<Self>) {
        let id = plugin.to_owned();
        let timer = cx.background_executor().timer(DONE);
        let clear = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                this.plugins.grid.done.remove(&id);
                cx.notify();
            })
            .ok();
        });
        self.plugins.grid.done.insert(plugin.to_owned(), (installed, clear));
    }

    fn grid_toggle(&mut self, id: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(enabled) = live.machines.plugins.iter().find(|i| i.id == id).map(|i| i.enabled) else {
            return;
        };
        self.set_plugin_enabled(id, !enabled, cx);
    }

    /// 「外す」 of the detail: it closes, the plugin is hidden, and 「元に戻す」 offered for 5 seconds; another plugin
    /// waiting to be removed is removed now.
    fn grid_remove(&mut self, id: &str, name: &str, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.dialog = None;
        }
        self.plugins.errors.remove(id);
        if let Some((waiting, _)) = self.plugins.grid.removal.waiting.take() {
            self.grid_send_removal(&waiting, cx);
        }
        self.plugins.grid.removal.waiting = Some((id.to_owned(), name.to_owned()));
        let (undo, expire) = (cx.weak_entity(), cx.weak_entity());
        let toast = cx.new(|_| {
            UndoToast::new(
                format!("{name} を外しました"),
                format!("{name} を元に戻しました"),
                UNDO,
                Rc::new(move |_, cx| {
                    undo.update(cx, |this, cx| this.grid_undo(cx)).ok();
                }),
                Rc::new(move |_, cx| {
                    expire.update(cx, |this, cx| this.grid_expire(cx)).ok();
                }),
            )
        });
        self.plugins.grid.removal.toast = Some(toast);
        cx.notify();
    }

    /// 「元に戻す」: the plugin stays, and the toast says so for a while.
    fn grid_undo(&mut self, cx: &mut Context<Self>) {
        if self.plugins.grid.removal.waiting.take().is_none() {
            return;
        }
        let Some(toast) = self.plugins.grid.removal.toast.clone() else {
            return;
        };
        toast.update(cx, |toast, cx| toast.restore(cx));
        let shown = toast.downgrade();
        let timer = cx.background_executor().timer(RESTORED);
        cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                if this
                    .plugins
                    .grid
                    .removal
                    .toast
                    .as_ref()
                    .is_some_and(|t| t.downgrade() == shown)
                {
                    this.plugins.grid.removal.toast = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// The toast's time is up, or × was pressed: the removal is sent.
    fn grid_expire(&mut self, cx: &mut Context<Self>) {
        let waiting = self.plugins.grid.removal.waiting.take();
        self.plugins.grid.removal.toast = None;
        if let Some((id, _)) = waiting {
            self.grid_send_removal(&id, cx);
        }
        cx.notify();
    }

    /// Sends the removal of `id`; while it waits for another command, [`Root::plugin_free`] does once that ends.
    pub(super) fn grid_send_removal(&mut self, id: &str, cx: &mut Context<Self>) {
        self.plugins.grid.removal.sent.insert(id.to_owned());
        let plugin = id.to_owned();
        self.plugin_command(
            id,
            Op::Remove,
            |request_id| ClientToHub::PluginRemove { request_id, plugin },
            cx,
        );
        // Not sent: it shows again, with why on its card.
        if !self.plugins.pending.contains_key(id) {
            self.plugins.grid.removal.sent.remove(id);
        }
    }

    /// Leaving the screen: what waits to be removed is removed now (「元に戻す」 can no longer be pressed).
    pub(super) fn grid_leave(&mut self, cx: &mut Context<Self>) {
        self.plugins.grid.removal.toast = None;
        if let Some((id, _)) = self.plugins.grid.removal.waiting.take() {
            self.grid_send_removal(&id, cx);
        }
    }

    fn open_plugin_detail(&mut self, id: &str, window: &Window, cx: &mut Context<Self>) {
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::PluginDetail(id.to_owned()), cx);
        self.dialog_opener = opener;
    }
}

/// A plugin's card button and detail: what it is doing, what it did, why it did not, and what is to know of it.
struct CardState {
    busy: Option<Op>,
    done: Option<bool>,
    error: Option<SharedString>,
    status: Vec<(String, Tone)>,
    /// That a gasho-daemon is too old for what its button adds or updates it to.
    old_daemons: Option<String>,
    updating_all: bool,
}

fn card_state(e: &PluginEntry, live: &Live, plugins: &Plugins) -> CardState {
    let machines: Vec<&str> = live.machines.list.iter().map(|m| m.id.as_str()).collect();
    let missing = plugin::not_in_catalog(&live.machines.plugins, live.machines.catalog.as_ref()).contains(&e.id);
    let all_failure = plugins
        .all
        .as_ref()
        .and_then(|all| all.failures.get(&e.id))
        .filter(|_| e.info.is_some() && e.can_update())
        .map(|f| SharedString::from(f.clone()));
    CardState {
        busy: plugins.pending.get(&e.id).map(|p| p.op),
        done: plugins.grid.done.get(&e.id).map(|(installed, _)| *installed),
        error: plugins.errors.get(&e.id).cloned().or(all_failure),
        status: super::trial::plugin_status(e, &live.machines.plugins, |note| {
            plugin::status_of(e, &machines, missing, note, e.info.is_some_and(web_unused))
        }),
        old_daemons: e.old_daemons_note(&live.machines.list),
        updating_all: plugins.updating_all(),
    }
}

fn tone(tone: Tone) -> gpui::Rgba {
    match tone {
        Tone::Error => rgb(RED_400),
        Tone::Warning => rgb(AMBER_400),
        Tone::Muted => MUTED_FG(),
    }
}

/// How many cards a row of the grid holds, `width` wide (`repeat(auto-fill,minmax(240px,1fr))`), and one on a narrow
/// window (`grid-cols-1`).
pub(super) fn columns(width: f32, desktop: bool) -> usize {
    if !desktop {
        return 1;
    }
    (((width + GAP) / (CARD_MIN + GAP)).floor() as usize).max(1)
}

pub(super) fn render(
    live: &Live,
    plugins: &Plugins,
    width: f32,
    layer: &Slots,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> impl IntoElement + use<> {
    let cards: Vec<AnyElement> = {
        let catalog = live.machines.catalog.as_ref();
        let entries = plugin::plugin_entries(&live.machines.plugins, catalog, &plugins.grid.removal.hidden());
        let query = plugins.search.read(cx).text().to_owned();
        plugin::filter_entries(
            &entries,
            plugins.grid.tab,
            plugins.grid.genre.as_deref(),
            &query,
            catalog,
        )
        .into_iter()
        .map(|e| plugin_card(e, catalog, card_state(e, live, plugins), &plugins.grid.stops, layer, cx))
        .collect()
    };
    if let Some(toast) = &plugins.grid.removal.toast {
        let beside = f32::from(super::touch::room(window).width) - width;
        toast.update(cx, |toast, cx| toast.set_beside(beside, cx));
    }
    let cx: &Context<Root> = cx;
    let grid = &plugins.grid;
    let online = matches!(live.link, Link::Online);
    let catalog = live.machines.catalog.as_ref();
    let entries = plugin::plugin_entries(&live.machines.plugins, catalog, &grid.removal.hidden());
    let counts = plugin::tab_counts(&entries);
    let targets = plugins.update_targets(live);
    let (all_label, running) = update_all_label(plugins, targets.len());
    let all_enabled = online && !running;
    let desktop = super::touch::room(window).width >= px(DESKTOP);
    // `max-w-[1080px] md:px-7`.
    let inner = width.min(1080.) - if desktop { 56. } else { 32. };
    let columns = columns(inner, desktop);
    let tab_at = PluginTab::ALL.iter().position(|t| *t == grid.tab).unwrap_or(1);
    let pick: Pick = {
        let listener = cx.listener(|this, &i: &usize, _, cx| this.grid_pick_tab(PluginTab::ALL[i], cx));
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(i, window, cx))
    };
    let tabs = PluginTab::ALL
        .iter()
        .zip(counts)
        .map(|(tab, count)| ListTab {
            label: tab.label().into(),
            count: Some(count),
            accent: *tab == PluginTab::Updates,
        })
        .collect();
    let genres = catalog.and_then(|c| c.genres.clone()).unwrap_or_default();
    let empty_text = empty_text(grid.tab, counts[tab_at], live.machines.received, catalog);
    div()
        .id("plugins")
        .relative()
        .size_full()
        .flex_1()
        .min_w_0()
        .scroll_down()
        .child(
            div()
                .w_full()
                .max_w(px(1080.))
                .mx_auto()
                .map(|b| if desktop { b.px(px(28.)).py_8() } else { b.p_4() })
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    row()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("プラグイン"))
                                .children(catalog_status(catalog)),
                        )
                        .child(
                            row()
                                .flex_none()
                                .gap_2()
                                .when(running || !targets.is_empty(), |b| {
                                    b.child(focusable(
                                        update_all_button(all_label, running, all_enabled, layer).when(
                                            all_enabled,
                                            |b| {
                                                b.on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_dialog(
                                                        Dialog::Plugin(super::dialogs::PluginConfirm::new(
                                                            PluginAsk::UpdateAll(targets.clone()),
                                                        )),
                                                        cx,
                                                    )
                                                }))
                                            },
                                        ),
                                        &grid.stops.get("update-all", cx),
                                    ))
                                })
                                .when_some(catalog, |b, catalog| {
                                    b.child(focusable(
                                        reload_button(catalog, online, layer, cx),
                                        &grid.stops.get("reload", cx),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .map(|b| if desktop { b.w(px(300.)) } else { b.w_full() })
                                // At the page's top right, it is lowered under the window's buttons.
                                .when(desktop && super::window_controls::shown(), |b| b.mt(px(SEARCH_LOWERED)))
                                .child(shaped_search_bar(
                                    "plugins-search",
                                    &plugins.search,
                                    BarShape::PLUGINS,
                                    {
                                        let search = plugins.search.clone();
                                        move |_, window, cx| {
                                            search.update(cx, |input, cx| input.set_text("", cx));
                                            window.focus(&search.read(cx).focus_handle(cx), cx);
                                        }
                                    },
                                )),
                        ),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap_3()
                        .child(animated_tab_list(
                            "plugins-tabs",
                            tabs,
                            tab_at,
                            pick,
                            grid.tab_focus.as_ref(),
                        ))
                        .when(!genres.is_empty(), |b| {
                            let all = std::iter::once((None, "すべて".to_owned()))
                                .chain(genres.iter().map(|g| (Some(g.id.clone()), g.name.clone())));
                            b.child(
                                row()
                                    .flex_wrap()
                                    .gap(px(6.))
                                    .children(all.enumerate().map(|(i, (id, name))| {
                                        focusable(
                                            genre_button(i, name, grid.genre == id, id, cx),
                                            &grid.stops.get(format!("genre-{i}"), cx),
                                        )
                                    })),
                            )
                        }),
                )
                .child(if cards.is_empty() {
                    empty_box(empty_text).p_8().text_center().into_any_element()
                } else {
                    grid_rows(cards, columns).into_any_element()
                }),
        )
        .children(grid.removal.toast.clone())
        .scrollbars()
}

/// The cards, `columns` to a row, each as wide as the others and as tall as the tallest of its row.
fn grid_rows(cards: Vec<AnyElement>, columns: usize) -> Div {
    let mut rows = Vec::new();
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let row_cards: Vec<AnyElement> = cards.by_ref().take(columns).collect();
        let fill = columns - row_cards.len();
        rows.push(
            div()
                .flex()
                .gap(px(GAP))
                .children(
                    row_cards
                        .into_iter()
                        .map(|c| div().flex().flex_1().flex_basis(px(0.)).min_w_0().child(c)),
                )
                .children((0..fill).map(|_| div().flex_1().flex_basis(px(0.)).min_w_0())),
        );
    }
    div().flex().flex_col().gap(px(GAP)).children(rows)
}

fn empty_text(tab: PluginTab, in_tab: usize, received: bool, catalog: Option<&PluginCatalog>) -> &'static str {
    if in_tab > 0 {
        return "当てはまるプラグインはありません。";
    }
    match tab {
        PluginTab::Updates => "更新できるプラグインはありません。",
        // Before the Gasho server's first snapshot, what is installed is not known yet.
        PluginTab::Installed if received => "まだプラグインは入っていません。",
        PluginTab::Installed => "読み込み中…",
        PluginTab::Find => match catalog {
            None => "GashoPlugins の一覧はありません。",
            Some(c) if c.loading => "一覧を読んでいます…",
            Some(c) if c.checked_at.is_some() => "GashoPlugins にプラグインはありません。",
            Some(_) => "一覧をまだ読めていません。",
        },
    }
}

/// 「再読み込み」 of the grid: `inline-flex h-10 items-center gap-1.5 rounded-full border border-border px-3.5 text-xs`.
fn reload_button(catalog: &PluginCatalog, online: bool, layer: &Slots, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    let enabled = online && !catalog.loading;
    let mark = if catalog.loading {
        anim::spinner("plugins-reload-spin", "refresh-cw", 14., FOREGROUND())
            .over(layer)
            .into_any_element()
    } else {
        icon("refresh-cw", 14., FOREGROUND()).into_any_element()
    };
    row()
        .id("plugins-reload")
        .h_10()
        .gap(px(6.))
        .px(px(14.))
        .rounded_full()
        .border_1()
        .border_color(border())
        .tw_text_xs()
        .whitespace_nowrap()
        .child(mark)
        .child("再読み込み")
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.request_catalog(true, cx)))
        })
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.border_color(border_hover()) } else { b })
}

/// A genre of the radio group: `h-[30px] rounded-full border px-3 text-xs`, its border muted while picked.
fn genre_button(
    i: usize,
    name: String,
    picked: bool,
    id: Option<String>,
    cx: &Context<Root>,
) -> Hovered<Stateful<Div>> {
    div()
        .id(("plugins-genre", i))
        .flex()
        .items_center()
        .h(px(30.))
        .px_3()
        .rounded_full()
        .border_1()
        .tw_text_xs()
        .cursor_pointer()
        .map(|b| {
            if picked {
                b.border_color(MUTED_FG()).text_color(FOREGROUND())
            } else {
                b.border_color(border()).text_color(MUTED_FG())
            }
        })
        .child(name)
        .on_click(cx.listener(move |this, _, _, cx| this.grid_pick_genre(id.clone(), cx)))
        .hover_now(move |b| {
            if picked {
                b
            } else {
                b.border_color(border_hover()).text_color(FOREGROUND())
            }
        })
}

/// The letters in place of an icon: 38 across (`rounded-[10px] text-[13px]`), or 56 in the detail (`rounded-[14px]
/// text-lg`).
fn tile(name: &str, large: bool) -> Div {
    let (size, radius, text) = if large { (56., 14., 18.) } else { (38., 10., 13.) };
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .border_1()
        .border_color(alpha_hsla(border_hover(), 0.6))
        .bg(SURFACE_RAISED())
        .text_size(px(text))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(FOREGROUND())
        .child(plugin::monogram(name))
}

/// `color` at `part` of its own alpha (`border-border-hover/60`).
fn alpha_hsla(color: gpui::Rgba, part: f32) -> Hsla {
    let color: Hsla = color.into();
    color.opacity(part)
}

fn permission_names(permissions: &[String]) -> Vec<String> {
    permissions
        .iter()
        .map(|p| plugin::permission_name(p).to_owned())
        .collect()
}

fn plugin_card(
    e: &PluginEntry,
    catalog: Option<&PluginCatalog>,
    state: CardState,
    stops: &Stops,
    layer: &Slots,
    cx: &mut Context<Root>,
) -> AnyElement {
    let genre = plugin::genre_name(catalog, e.genre.as_deref()).map(str::to_owned);
    let first = match &state.error {
        Some(error) => Some((error.to_string(), Tone::Error)),
        None => state.status.first().cloned(),
    };
    let id = e.id.clone();
    let open = cx.listener({
        let id = id.clone();
        move |this, _, window, cx| this.open_plugin_detail(&id, window, cx)
    });
    let top = div()
        .id(SharedString::from(format!("plugin-card-open-{}", e.id)))
        .flex()
        .flex_1()
        .flex_col()
        .gap(px(10.))
        .px_4()
        .pt_4()
        .pb_2()
        .cursor_pointer()
        .on_click(open);
    let top = focusable(
        top.child(
            row().min_w_0().gap_3().child(tile(&e.name, false)).child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(e.name.clone()),
                    )
                    .when_some(genre, |b, g| {
                        b.child(div().truncate().tw_text_xs().text_color(MUTED_FG()).child(g))
                    }),
            ),
        )
        .child(
            div()
                .min_h(px(39.))
                .text_size(px(13.))
                .line_height(px(19.5))
                .line_clamp(2)
                .text_ellipsis()
                .text_color(MUTED_FG())
                .child(e.description.clone().unwrap_or_default()),
        )
        .when_some(first, |b, (text, t)| {
            let id = SharedString::from(format!("plugin-card-status-{}", e.id));
            b.child(
                div()
                    .id(id.clone())
                    .debug_selector(move || id.to_string())
                    .truncate()
                    .tw_text_xs()
                    .text_color(rgb(tone(t)))
                    .tooltip(super::tooltip::text(text.clone()))
                    .child(text),
            )
        }),
        &stops.get(format!("card-{}", e.id), cx),
    );
    let permissions = permission_names(&e.permissions);
    let count = permissions.len();
    let peek = (count > 0).then(|| {
        let selector = SharedString::from(format!("plugin-card-peek-{}", e.id));
        let chip = row()
            .id(selector.clone())
            .debug_selector(move || selector.to_string())
            .h_6()
            .gap_1()
            .px_2()
            .rounded_full()
            .border_1()
            .border_color(border())
            .text_size(px(11.))
            .whitespace_nowrap()
            .text_color(MUTED_FG())
            .cursor_pointer()
            .child(icon("lock", 12., MUTED_FG()))
            .child(format!("操作 {count}"));
        let card = peek_card(SharedString::from(format!("plugin-peek-{}", e.id)), chip, move || {
            div()
                .child(
                    div()
                        .mb_1()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child("Gasho に頼む操作"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .text_size(px(13.))
                        .children(permissions.iter().map(|p| div().child(p.clone()))),
                )
                .into_any_element()
        });
        // egpui's keeps the focus of its button to itself: what is around it tells that it has the keys.
        let peeked = stops.stop(format!("card-peek-{}", e.id), cx);
        (peeked.around(div().id(SharedString::from(format!("plugin-card-peeked-{}", e.id)))))
            .flex()
            .rounded_full()
            .child(card)
            .focus_ring(Some(&peeked.focus))
            .around()
    });
    let bottom = row()
        .flex_wrap()
        .gap_2()
        .px_4()
        .pt_1()
        .pb(px(14.))
        .when_some(e.version.clone(), |b, v| {
            b.child(
                div()
                    .tw_text_xs()
                    .whitespace_nowrap()
                    .tabular_nums()
                    .text_color(MUTED_FG())
                    .child(format!("v{v}")),
            )
        })
        .children(peek)
        .child(focusable(
            card_button(e, &state, layer, cx),
            &stops.get(format!("card-button-{}", e.id), cx),
        ));
    spotlight_card(
        SharedString::from(format!("plugin-card-{id}")),
        div().flex().flex_1().flex_col().child(top).child(bottom),
    )
    .flex_1()
    .into_any_element()
}

/// The look of a card's button.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// `border-border text-muted-foreground hover:border-border-hover`.
    Plain,
    /// `border-emerald-400/45 bg-emerald-400/10 text-emerald-400 hover:bg-emerald-400/15`.
    Accent,
    /// `border-foreground bg-foreground text-background hover:opacity-90`.
    Primary,
}

/// What a card's button does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    Open,
    Install,
    Update,
}

/// 「入れる」 or 「更新」, and what they are doing and did (as EasyUI's Morphing Button changes its label in place);
/// 「入れている」 opens the detail. 「入れる」 and its states show only an icon, their name in the tooltip;
/// 「入れました」 is drawn as 「入れている」, so that nothing moves when its time is up.
fn card_button(e: &PluginEntry, state: &CardState, layer: &Slots, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    let installable = e.catalog.is_some_and(|c| plugin::api_supported(&c.api));
    // (key, label, look, press, enabled)
    let (key, label, look, press, enabled): (usize, &'static str, Look, Press, bool) = match state.busy {
        Some(Op::Put) => (0, "入れています", Look::Plain, Press::Install, false),
        Some(Op::Update) => (1, "更新しています", Look::Plain, Press::Update, false),
        _ if state.done == Some(true) => (2, "入れました", Look::Plain, Press::Open, true),
        _ if state.done == Some(false) => (3, "更新しました", Look::Plain, Press::Open, true),
        busy if e.info.is_some() && e.can_update() => (
            4,
            "更新",
            Look::Accent,
            Press::Update,
            busy != Some(Op::Enable) && !state.updating_all,
        ),
        _ if e.info.is_some() => (2, "入れている", Look::Plain, Press::Open, true),
        _ => (6, "入れる", Look::Primary, Press::Install, installable),
    };
    // Where nothing asks first, the detail tells of an old gasho-daemon before it goes on.
    let asks = press == Press::Install && e.catalog.is_some_and(|c| !c.asks().is_empty());
    let press = if state.old_daemons.is_some() && !asks {
        Press::Open
    } else {
        press
    };
    // 「入れる」 and its states: an icon alone.
    let icon_only = matches!(key, 0 | 2 | 6);
    let (edge, ground, text): (Hsla, Hsla, gpui::Rgba) = match look {
        Look::Plain => (border().into(), gpui::transparent_black(), MUTED_FG()),
        Look::Accent => (
            alpha(rgb(EMERALD_400), 115).into(),
            alpha(rgb(EMERALD_400), 0x1a).into(),
            rgb(EMERALD_400),
        ),
        Look::Primary => (FOREGROUND().into(), FOREGROUND().into(), BACKGROUND()),
    };
    let spin_id = SharedString::from(format!("plugin-card-spin-{}", e.id));
    let label_id = format!("plugin-card-label-{}", e.id);
    let layer = layer.clone();
    let snappy = Timing::Spring(Spring::SNAPPY);
    // `initial={{ opacity: 0, y: -6 }}`, `exit={{ opacity: 0, y: 6 }}`, springSnappy.
    let content = swap(
        SharedString::from(format!("plugin-card-label-{}", e.id)),
        key,
        (key, label),
        [
            Way {
                from: -6.,
                to: 0.,
                gone: 6.,
                enter: snappy,
                exit: snappy,
            },
            Way {
                from: 0.,
                to: 1.,
                gone: 0.,
                enter: snappy,
                exit: snappy,
            },
        ],
        move |&(key, label), [y, opacity]| {
            let mark = match key {
                0 | 1 => Some(
                    anim::spinner(
                        spin_id.clone(),
                        "loader-circle",
                        if key == 0 { 16. } else { 14. },
                        MUTED_FG(),
                    )
                    .over(&layer)
                    .into_any_element(),
                ),
                2 => Some(icon("check", 16., MUTED_FG()).into_any_element()),
                3 => Some(icon("check", 14., MUTED_FG()).into_any_element()),
                6 => Some(icon("plus", 16., BACKGROUND()).into_any_element()),
                _ => None,
            };
            row()
                .debug_selector({
                    let label_id = label_id.clone();
                    move || label_id
                })
                .relative()
                .top(px(y))
                .opacity(opacity)
                .gap(px(6.))
                .children(mark)
                .when(!matches!(key, 0 | 2 | 6), |b| b.child(label))
                .into_any_element()
        },
    );
    let id = e.id.clone();
    row()
        .id(SharedString::from(format!("plugin-card-button-{}", e.id)))
        .ml_auto()
        .flex_none()
        .h(px(30.))
        .justify_center()
        .overflow_hidden()
        .rounded_full()
        .border_1()
        .border_color(edge)
        .bg(ground)
        .tw_text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .text_color(rgb(text))
        .map(|b| if icon_only { b.w(px(30.)) } else { b.px_3() })
        .when(icon_only, |b| b.tooltip(super::tooltip::text(label)))
        .child(content)
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| match press {
                    Press::Open => this.open_plugin_detail(&id, window, cx),
                    Press::Install => this.grid_install(&id, false, true, cx),
                    Press::Update => this.update_plugin(&id, cx),
                }))
        })
        .when(!enabled, |b| b.cursor_not_allowed().opacity(0.6))
        .hover_now(move |b| match (enabled, look) {
            (false, _) => b,
            (true, Look::Plain) => b.border_color(border_hover()),
            (true, Look::Accent) => b.bg(alpha(EMERALD_400, 0x26)),
            (true, Look::Primary) => b.opacity(0.9),
        })
}

/// The detail of `id`, opened from its card: a dialog, or on a narrow window a sheet from the bottom.
pub(super) fn detail(live: &Live, plugins: &Plugins, id: &str, desktop: bool, cx: &Context<Root>) -> AnyElement {
    let catalog = live.machines.catalog.as_ref();
    let entries = plugin::plugin_entries(&live.machines.plugins, catalog, &plugins.grid.removal.hidden());
    let Some(e) = entries.iter().find(|e| e.id == id) else {
        return div().into_any_element();
    };
    let state = card_state(e, live, plugins);
    let settings = trial::plugin_settings(live, cx);
    let body = detail_body(
        e,
        catalog,
        &live.machines.list,
        &state,
        &plugins.grid.stops,
        settings,
        cx,
    );
    // Tab goes round the detail's controls alone, held by its focus.
    let body = match &plugins.grid.detail_focus {
        Some(focus) => body.track_focus(focus),
        None => body,
    };
    // At the priority of the menu of its split button, which holds 「外す」.
    if desktop {
        modal_at("plugin-detail", 560., body, None, PLUGIN_DETAIL_PRIORITY, cx)
    } else {
        let close = cx.weak_entity();
        sheet(
            "plugin-detail",
            div().p_5().child(body),
            PLUGIN_DETAIL_PRIORITY,
            Rc::new(move |_, cx| {
                close.update(cx, |this, cx| this.close_modal(cx)).ok();
            }),
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn detail_body(
    e: &PluginEntry,
    catalog: Option<&PluginCatalog>,
    machines: &[MachineInfo],
    state: &CardState,
    stops: &Stops,
    settings: Option<AnyElement>,
    cx: &Context<Root>,
) -> Div {
    let info = e.info;
    let genre = plugin::genre_name(catalog, e.genre.as_deref());
    let subtitle = [genre.map(str::to_owned), e.version.as_ref().map(|v| format!("v{v}"))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("・");
    // To the plugin's section of the settings: where the settings screen has one (gasho-web's dialog looks at the
    // manifest's settings alone, those a browser keeps among them, and not at Just Chat's own).
    let to_settings = info.is_some_and(|i| i.enabled && has_settings(i));
    let permissions = permission_names(&e.permissions);
    // Told of without them, it would be said to ask for nothing and to run in the screens alone.
    let told = !info.is_some_and(PluginInfo::told_without_parts);
    let in_app = info.is_some_and(|i| i.manifest.wasm.as_ref().is_some_and(|w| w.app.is_some()));
    // One of the old make is said not to run, whatever a gasho-hub from before does with its daemon.js.
    let states = info.filter(|i| e.daemon && !i.of_the_old_make());
    let id = e.id.clone();
    let mut lines: Vec<(String, gpui::Rgba)> = Vec::new();
    if let Some(error) = &state.error {
        lines.push((error.to_string(), rgb(RED_400)));
    }
    lines.extend(state.old_daemons.iter().map(|t| (t.clone(), tone(Tone::Warning))));
    lines.extend(state.status.iter().map(|(t, s)| (t.clone(), tone(*s))));
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            row()
                .gap(px(14.))
                .child(tile(&e.name, true))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .tw_text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(e.name.clone()),
                        )
                        .child(div().tw_text_xs().tabular_nums().text_color(MUTED_FG()).child(subtitle)),
                )
                .child(focusable(
                    div()
                        .id("plugin-detail-close")
                        .flex_none()
                        .size_10()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(RADIUS_LG))
                        .cursor_pointer()
                        .hover_now(|b| b.bg(SURFACE_RAISED()))
                        .child(icon("x", 18., MUTED_FG()))
                        .on_click(cx.listener(|this, _, _, cx| this.close_modal(cx))),
                    &stops.get("detail-close", cx),
                )),
        )
        .when_some(e.description.clone(), |b, d| {
            b.child(div().tw_text_sm().text_color(alpha_hsla(FOREGROUND(), 0.85)).child(d))
        })
        .when(!lines.is_empty(), |b| {
            b.child(
                div()
                    .debug_selector(|| "plugin-detail-status".into())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .tw_text_xs()
                    .children(lines.into_iter().map(|(t, c)| div().text_color(rgb(c)).child(t))),
            )
        })
        .when(told || states.is_some(), |b| {
            let asks = || {
                div()
                    .debug_selector(|| "plugin-detail-asks".into())
                    .px(px(14.))
                    .py(px(10.))
                    .child(
                        div()
                            .mb_1()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child("Gasho に頼む操作"),
                    )
                    .map(|b| {
                        if permissions.is_empty() {
                            b.child(
                                div()
                                    .text_color(MUTED_FG())
                                    .child("セッションや worktree を操作しません"),
                            )
                        } else {
                            b.children(permissions.into_iter().map(|p| div().child(p)))
                        }
                    })
            };
            let runs_on = || {
                div()
                    .debug_selector(|| "plugin-detail-runs-on".into())
                    .px(px(14.))
                    .py(px(10.))
                    .border_t_1()
                    .border_color(border())
                    .child(div().mb_0p5().tw_text_xs().text_color(MUTED_FG()).child("動く場所"))
                    .child(runs_on_text(e.runs_on, in_app))
            };
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .text_size(px(13.))
                    .children(told.then(asks))
                    .children(told.then(runs_on))
                    .children(states.map(|info| {
                        div()
                            .debug_selector(|| "plugin-detail-machines".into())
                            .child(machine_states(info, machines))
                    })),
            )
        })
        // What its own part draws of its settings (plugin API 2).
        .children(settings)
        .when(to_settings, |b| {
            let id = id.clone();
            b.child(focusable(
                row()
                    .id("plugin-detail-settings")
                    .debug_selector(|| "plugin-detail-settings".into())
                    .self_start()
                    .gap(px(6.))
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .cursor_pointer()
                    .hover_now(|b| b.text_color(FOREGROUND()).underline())
                    .child(icon("settings-2", 14., MUTED_FG()))
                    .child("このプラグインの設定を開く")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(live) = this.live_mut() {
                            live.dialog = None;
                        }
                        this.open_plugin_settings(&id, cx)
                    })),
                &stops.get("detail-settings", cx),
            ))
        })
        .child(row().flex_wrap().justify_end().gap_2().map(|b| match info {
            None => {
                let installing = state.busy == Some(Op::Put);
                let enabled = !installing && e.catalog.is_some_and(|c| plugin::api_supported(&c.api));
                b.child(
                    div()
                        .mr_auto()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child("入れると、すぐに有効になります。"),
                )
                .child(focusable(
                    row()
                        .id("plugin-detail-install")
                        .debug_selector(|| "plugin-detail-install".into())
                        .h_9()
                        .px_5()
                        .rounded_full()
                        .bg(PRIMARY())
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(PRIMARY_FG())
                        .child(if installing {
                            "入れています…"
                        } else {
                            "入れる"
                        })
                        .when(enabled, |b| {
                            let id = id.clone();
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.grid_install(&id, true, true, cx)))
                        })
                        .when(!enabled, |b| b.opacity(0.5))
                        .hover_now(move |b| if enabled { b.opacity(0.9) } else { b }),
                    &stops.get("detail-install", cx),
                ))
            }
            Some(info) => b.child(detail_actions(e, info, state, cx)),
        }))
}

/// The detail's one button: 「v… に更新」 when there is a newer version, else 「無効にする」「有効にする」; ▾ offers the other
/// one and 「外す」.
fn detail_actions(e: &PluginEntry, info: &PluginInfo, state: &CardState, cx: &Context<Root>) -> Div {
    let update = e.update.filter(|_| e.can_update());
    let toggle_label = if info.enabled {
        "無効にする"
    } else {
        "有効にする"
    };
    let label = match state.busy {
        Some(Op::Update) => "更新しています…".to_owned(),
        Some(Op::Enable) => "変えています…".to_owned(),
        _ => match update {
            Some(u) => format!("v{} に更新", u.version),
            None => toggle_label.to_owned(),
        },
    };
    let entity = cx.entity();
    let act = |f: RootAct| -> super::split_button::Act {
        let entity = entity.clone();
        Rc::new(move |window, cx| entity.update(cx, |this, cx| f(this, window, cx)))
    };
    let id = e.id.clone();
    let name = e.name.clone();
    let toggle = {
        let id = id.clone();
        act(Rc::new(move |this, _, cx| this.grid_toggle(&id, cx)))
    };
    let main = if update.is_some() {
        let id = id.clone();
        act(Rc::new(move |this, _, cx| this.update_plugin(&id, cx)))
    } else {
        toggle.clone()
    };
    let remove = act(Rc::new(move |this, _, cx| this.grid_remove(&id, &name, cx)));
    let mut options = Vec::new();
    if update.is_some() {
        options.push(SplitOption {
            label: toggle_label.into(),
            on_select: toggle,
            danger: false,
        });
    }
    options.push(SplitOption {
        label: if info.dev {
            "外す（リンクを消す）"
        } else {
            "外す"
        }
        .into(),
        on_select: remove,
        danger: true,
    });
    SplitButton {
        label: label.into(),
        on_click: main,
        options,
        look: if update.is_some() {
            SplitLook::Accent
        } else {
            SplitLook::Plain
        },
        enabled: state.busy.is_none() && !(update.is_some() && state.updating_all),
    }
    .render("plugin-detail-actions")
}

/// The detail's 「動く場所」, in gasho-web's words; and, of a plugin with a part that runs in Gasho Canary (`in_app`), that
/// it runs in the screens too.
fn runs_on_text(runs_on: RunsOn, in_app: bool) -> String {
    let parts = match runs_on {
        RunsOn::Screens => return "画面の中だけ".into(),
        RunsOn::Machines => "すべての working server",
        RunsOn::Hub => "Gasho サーバー",
        RunsOn::HubAndMachines => "Gasho サーバーと、すべての working server",
    };
    format!("{}{parts}", if in_app { "画面と、" } else { "" })
}

/// How the part on the working servers stands on each of them: it runs on every one while the plugin is enabled.
fn machine_states(info: &PluginInfo, machines: &[MachineInfo]) -> Div {
    let line = || div().px(px(14.)).py(px(10.)).border_t_1().border_color(border());
    if !info.enabled {
        return line()
            .text_color(MUTED_FG())
            .child("無効にしているので、どの working server でも動かしていません。");
    }
    if machines.is_empty() {
        return line()
            .text_color(MUTED_FG())
            .child("working server はまだ登録されていません。");
    }
    div().flex().flex_col().children(machines.iter().map(|m| {
        let d = info.daemon.get(&m.id);
        let (label, color, dot) = state_look(d.map(|d| d.state));
        line()
            .child(
                row()
                    .justify_between()
                    .gap_3()
                    .child(div().min_w_0().truncate().child(m.name.clone()))
                    .children(label.map(|l| {
                        row()
                            .flex_none()
                            .gap(px(6.))
                            .tw_text_xs()
                            .whitespace_nowrap()
                            .text_color(rgb(color))
                            .child(div().size(px(6.)).rounded_full().bg(dot))
                            .child(l)
                    })),
            )
            .when_some(d.and_then(|d| d.error.clone()), |b, error| {
                b.child(div().mt_0p5().tw_text_xs().text_color(rgb(RED_400)).child(error))
            })
    }))
}

// Linux only, as `ui::tests`, whose Root these use.
#[cfg(all(test, target_os = "linux"))]
mod key_tests;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::{NOT_CONNECTED, RESULT_LOST};
    use gpui::{TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::Route;
    use super::super::detail::layer_tests::Written;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// The plugins screen, 1400 wide: gasho-hub keeps the plugin a at 1.0.0, which the catalog has at 1.1.0.
    fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("", "", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.plugins = serde_json::from_value(json!([
                {"id": "a", "enabled": true, "manifest": {"name": "a", "version": "1.0.0"}}
            ]))
            .unwrap();
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "version": "1.1.0", "api": "1.0"}]}))
            .unwrap();
            root.go(Route::Plugins, cx);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn advance(root: &Entity<Root>, cx: &mut VisualTestContext, by: Duration) {
        cx.executor().advance_clock(by);
        redraw(root, cx);
    }

    // gasho-web's `PluginsGrid`: 「外す」 hides the plugin and offers 「元に戻す」 for 5 seconds (`UNDO_MS`), and only
    // then sends the removal; 「元に戻す」 within them sends nothing, and the toast says the plugin was kept for 1.4
    // seconds (`RESTORED_MS`).
    #[gpui::test]
    fn a_removal_waits_5_seconds_while_undo_is_offered(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        let ms = Duration::from_millis;
        // What waits to be removed, whether the toast is there, and why the plugin could not be removed.
        let state = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let removal = &root.plugins.grid.removal;
                (
                    removal.waiting.as_ref().map(|(id, _)| id.clone()),
                    removal.toast.is_some(),
                    root.plugins.errors.get("a").map(|e| e.to_string()),
                )
            })
        };
        root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
        redraw(&root, cx);
        advance(&root, cx, UNDO - ms(100));
        assert_eq!(state(cx), (Some("a".into()), true, None), "still offered");
        root.update(cx, |root, cx| root.grid_undo(cx));
        redraw(&root, cx);
        advance(&root, cx, ms(200));
        assert_eq!(state(cx), (None, true, None), "kept, and said so");
        advance(&root, cx, RESTORED);
        assert_eq!(state(cx), (None, false, None), "said for a while");

        // Left alone, it is removed once the 5 seconds are up (here the removal cannot be sent, which is said).
        root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
        redraw(&root, cx);
        advance(&root, cx, UNDO - ms(100));
        assert_eq!(state(cx).0.as_deref(), Some("a"), "still offered");
        advance(&root, cx, ms(200));
        let (waiting, toast, error) = state(cx);
        assert_eq!((waiting, toast), (None, false));
        assert_eq!(error.as_deref(), Some(NOT_CONNECTED), "sent");
        assert_eq!(
            root.read_with(cx, |root, _| on_installed_tab(root)),
            ["a"],
            "it is back"
        );
    }

    // Themes are picked in the settings (theme-setting, 4rtofl/Gasho.Epic#1255): the cards of the theme plugins, added or
    // not, say so first, and not which of two enabled is in use.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn the_cards_of_theme_plugins_say_where_themes_are_picked(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let theme = |id: &str, enabled: bool| {
                json!({"id": id, "enabled": enabled, "hash": "h", "manifest": {
                    "id": id, "name": id, "version": "1.0.0", "api": "1.6", "theme": {"background": "#10141c"}}})
            };
            live.machines.plugins = serde_json::from_value(json!([
                theme("ayu-dark", true),
                theme("mono", true),
                theme("off", false),
                {"id": "a", "enabled": true, "manifest": {"name": "a", "version": "1.0.0"}}
            ]))
            .unwrap();
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "ayu-dark", "version": "1.0.0", "api": "1.6"},
                {"id": "mono", "version": "1.0.0", "api": "1.6"},
                {"id": "off", "version": "1.0.0", "api": "1.6"},
                {"id": "a", "version": "1.0.0", "api": "1.0"},
                {"id": "vscode-dark-2026", "version": "1.0.4", "api": "1.6", "genre": "theme"}
            ]}))
            .unwrap();
        });
        let status = |id: &str| {
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let machines = &live.machines;
                let entries = plugin::plugin_entries(&machines.plugins, machines.catalog.as_ref(), &HashSet::new());
                let entry = entries.iter().find(|e| e.id == id).unwrap();
                card_state(entry, live, &root.plugins)
                    .status
                    .into_iter()
                    .map(|(text, _)| text)
                    .collect::<Vec<_>>()
            })
        };
        let picked = "テーマは設定の「表示」で選べます。";
        for id in ["ayu-dark", "mono", "vscode-dark-2026"] {
            assert_eq!(status(id), [picked], "{id}");
        }
        assert_eq!(status("off"), [picked, "無効にしています。"]);
        assert_eq!(status("a"), Vec::<String>::new());
    }

    fn live(root: &mut Root) -> &mut Live {
        match &mut root.screen {
            Screen::Connected(live) => live,
            _ => panic!("expected connected screen"),
        }
    }

    /// The plugins whose cards are on the tab 「入れているもの」.
    fn on_installed_tab(root: &Root) -> Vec<String> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let catalog = live.machines.catalog.as_ref();
        let entries = plugin::plugin_entries(&live.machines.plugins, catalog, &root.plugins.grid.removal.hidden());
        plugin::filter_entries(&entries, PluginTab::Installed, None, "", catalog)
            .into_iter()
            .map(|e| e.id.clone())
            .collect()
    }

    // 4rtofl/Gasho.Epic#1234 (6-1), as gasho-web's `InstallDialog`: 「入れる」 of a plugin that asks Gasho to do
    // something, in its parts of plugin API 2 (`wasm`) or not, first says what, and what the permission `process` may
    // run; one that asks for nothing is added at once. In Gasho and in Gasho Canary alike.
    #[gpui::test]
    fn what_a_plugin_asks_and_runs_is_said_before_it_is_added(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        let sent = root.update(cx, |root, cx| {
            live(root).machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "word", "name": "Word Meaning", "version": "1.1.0", "api": "1.0",
                    "wasm": {"api": "2.0", "permissions": ["process"], "commands": ["claude", "git"]}},
                {"id": "both", "name": "Both", "version": "1.0.0", "api": "1.0", "permissions": ["terminal"],
                    "wasm": {"api": "2.0", "permissions": ["terminal", "session.input"], "commands": ["unused"]}},
                {"id": "one", "name": "One", "version": "1.0.0", "api": "1.0", "permissions": ["session.launch"]},
                {"id": "newer", "name": "Newer", "version": "1.0.0", "api": "1.0", "wasm": {"api": "2.1",
                    "permissions": ["github.read", "github.write", "files.read", "session.read", "session.ask", "future"]}},
                {"id": "none", "name": "None", "version": "1.0.0", "api": "1.0",
                    "wasm": {"api": "2.0", "permissions": [], "commands": ["unused"]}}]}))
            .unwrap();
            super::super::sidebar::heading::tests::connect(root, "plugin.install", cx)
        });
        redraw(&root, cx);
        // Those of plugin API 2.1, and one this app does not know (4rtofl/Gasho.GPUI#838).
        let newer = [
            "github.read",
            "github.write",
            "files.read",
            "session.read",
            "session.ask",
            "future",
        ];
        let asks: [(&str, &[&str], &[&str]); 4] = [
            ("word", &["process"], &["claude", "git"]),
            ("both", &["terminal", "session.input"], &[]),
            ("one", &["session.launch"], &[]),
            ("newer", &newer, &[]),
        ];
        for (id, permissions, commands) in asks {
            root.update(cx, |root, cx| root.grid_install(id, false, false, cx));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id} asks first");
            let mut drawn = |kind: &str, name: &str| {
                cx.debug_bounds(format!("plugin-confirm-{kind}-{name}").leak())
                    .is_some()
            };
            for permission in ["process", "terminal", "session.input", "session.launch"]
                .into_iter()
                .chain(newer)
            {
                assert_eq!(
                    drawn("permission", permission),
                    permissions.contains(&permission),
                    "{id}: {permission}"
                );
            }
            for command in ["claude", "git", "unused"] {
                assert_eq!(
                    drawn("command", command),
                    commands.contains(&command),
                    "{id}: {command}"
                );
            }
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }

        // The first sent: those closed were not added.
        root.update(cx, |root, cx| root.grid_install("none", false, false, cx));
        redraw(&root, cx);
        assert!(!root.read_with(cx, |root, _| root.modal_open()), "nothing to say first");
        assert_eq!(sent().expect("it is added")["plugin"], "none");
    }

    // 4rtofl/Gasho.GPUI#866 (8), as gasho-web's: before a plugin is added, it is said what it can do; and whose rights its
    // commands have, of one that may run some; and where its part on the working servers runs, of one that has it.
    #[test]
    fn what_a_plugin_can_do_is_said_before_it_is_added() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        root.update(cx, |root, _| {
            live(root).machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "runs", "name": "Runs", "version": "1.0.0", "api": "1.0", "daemon": true,
                    "wasm": {"api": "2.0", "permissions": ["process"], "commands": ["git"]}},
                {"id": "asks", "name": "Asks", "version": "1.0.0", "api": "1.0", "daemon": false,
                    "wasm": {"api": "2.0", "permissions": ["session.input"], "commands": []}}]}))
            .unwrap();
        });
        redraw(&root, cx);
        let can = "入れると、すぐに有効になります。コマンド・リポジトリのファイル・GitHub・セッションについて、\
                   できるのは上に挙げたことだけです。セッションと worktree の一覧は、どのプラグインも読めます。";
        let commands = "コマンドは、working server を動かしている人の権限で動きます。";
        let machines =
            "working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。";
        for (id, said, other, daemon) in [
            ("runs", format!("{can}{commands}"), can.to_owned(), true),
            ("asks", can.to_owned(), format!("{can}{commands}"), false),
        ] {
            written.clear();
            root.update(cx, |root, cx| root.grid_install(id, false, false, cx));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id} asks first");
            assert!(written.drew(&said) && !written.drew(&other), "{id}");
            assert_eq!(written.drew(machines), daemon, "{id}");
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }
    }

    // 4rtofl/Gasho.GPUI#853 (6): the dialog before a plugin is added, and 「すべて更新」's, tell that a working server's
    // gasho-daemon is too old for it, and go on all the same. In Gasho and in Gasho Canary alike.
    #[test]
    fn an_old_gasho_daemon_is_told_of_before_a_plugin_is_added_or_updated() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        let sent = root.update(cx, |root, cx| {
            let machines = &mut live(root).machines;
            machines.plugins = serde_json::from_value(json!([
                {"id": "a", "enabled": true, "manifest": {"name": "Alpha", "version": "1.0.0"}}]))
            .unwrap();
            machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "name": "Alpha", "version": "2.0.0", "api": "2.2", "daemon": true, "wasm": {"api": "2.2"}},
                {"id": "b", "name": "Bravo", "version": "2.0.0", "api": "2.2", "daemon": true,
                    "wasm": {"api": "2.2", "permissions": ["session.input"]}}]}))
            .unwrap();
            super::super::sidebar::heading::tests::connect(root, "plugin.install", cx)
        });
        let one = "linux の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。";
        let all = "linux の gasho-daemon は古いので、次のプラグインの新しいバージョンは、そこでは動きません：Alpha。\
                   先に gasho-daemon を更新してください。";
        for (api, old) in [("2.0", true), ("2.2", false)] {
            root.update(cx, |root, cx| {
                live(root).machines.list =
                    serde_json::from_value(json!([{"id": "m1", "name": "linux", "connected": true, "wasmApi": api}]))
                        .unwrap();
                cx.notify();
            });
            written.clear();
            root.update(cx, |root, cx| root.grid_install("b", false, false, cx));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()));
            assert_eq!(written.drew(one), old, "{api}");
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);

            written.clear();
            root.update(cx, |root, cx| {
                let machines = &live(root).machines;
                let targets = plugin::update_targets(&machines.plugins, machines.catalog.as_ref());
                let ask = super::super::dialogs::PluginConfirm::new(PluginAsk::UpdateAll(targets));
                root.open_dialog(Dialog::Plugin(ask), cx);
            });
            redraw(&root, cx);
            assert_eq!(written.drew(all), old, "{api}");
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
            if old {
                root.update(cx, |root, cx| root.grid_install("b", false, false, cx));
                redraw(&root, cx);
                root.update(cx, |root, cx| root.confirm_plugin_dialog(cx));
                assert_eq!(sent().expect("it is added all the same")["plugin"], "b");
                root.update(cx, |root, _| root.plugins.connection_lost());
                redraw(&root, cx);
            }
        }
    }

    // 4rtofl/Gasho.GPUI#853 (6): where nothing asks before a plugin is added or updated, an old gasho-daemon is told of in
    // its detail, which its card's button then opens; the detail's goes on. With nothing to tell, the card's does at once.
    #[test]
    fn the_card_of_a_plugin_an_old_gasho_daemon_does_not_run_opens_its_detail_first() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        let sent = root.update(cx, |root, cx| {
            let machines = &mut live(root).machines;
            machines.plugins = serde_json::from_value(json!([
                {"id": "a", "enabled": true, "manifest": {"name": "Alpha", "version": "1.0.0"}},
                {"id": "off", "enabled": false, "manifest": {"name": "Off", "version": "1.0.0"}}]))
            .unwrap();
            let newer = |id: &str, name: &str| {
                json!({"id": id, "name": name, "version": "2.0.0", "api": "2.2", "daemon": true, "wasm": {"api": "2.2"}})
            };
            machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1,
                "plugins": [newer("a", "Alpha"), newer("b", "Bravo"), newer("off", "Off")]}))
            .unwrap();
            super::super::sidebar::heading::tests::connect_to(root, vec!["plugin.install", "plugin.update"], cx)
        });
        let daemon = |api: &str, cx: &mut VisualTestContext| {
            root.update(cx, |root, _| {
                live(root).machines.list =
                    serde_json::from_value(json!([{"id": "m1", "name": "linux", "connected": true, "wasmApi": api}]))
                        .unwrap();
                root.plugins.connection_lost();
                root.plugins.errors.clear();
            });
            redraw(&root, cx);
        };
        let press = |at: &'static str, cx: &mut VisualTestContext| {
            let at = cx.debug_bounds(at).expect("the button is drawn").center();
            cx.simulate_click(at, gpui::Modifiers::none());
            redraw(&root, cx);
        };
        let asked = || {
            sent()
                .map(|wire| (wire["type"].clone(), wire["plugin"].clone()))
                .expect("it is sent")
        };
        let note = "linux の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。";
        for (id, card, button, kind) in [
            ("a", "plugin-card-label-a", "plugin-detail-actions", "plugin.update"),
            ("b", "plugin-card-label-b", "plugin-detail-install", "plugin.install"),
        ] {
            daemon("2.0", cx);
            written.clear();
            press(card, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id}'s detail is open");
            assert!(written.drew(note), "{id}");
            let at = cx.debug_bounds(button).expect("the detail's button is drawn");
            cx.simulate_click(at.center(), gpui::Modifiers::none());
            assert_eq!(
                asked(),
                (json!(kind), json!(id)),
                "the detail's goes on: the first sent"
            );
            root.update(cx, |root, cx| root.close_modal(cx));

            daemon("2.2", cx);
            press(card, cx);
            assert!(
                !root.read_with(cx, |root, _| root.modal_open()),
                "{id}: nothing to say first"
            );
            assert_eq!(asked(), (json!(kind), json!(id)));
        }
        // Disabled, it runs nowhere: it is updated at once.
        daemon("2.0", cx);
        press("plugin-card-label-off", cx);
        assert!(!root.read_with(cx, |root, _| root.modal_open()));
        assert_eq!(asked(), (json!("plugin.update"), json!("off")));
    }

    // 4rtofl/Gasho.Epic#1234 (6-2), as gasho-web's `useRemoval` (`if (r.ok) return`): a removal sent that is not
    // answered, as the connection is lost or the time is up, shows the plugin as installed again, with why on its card.
    #[gpui::test]
    fn a_removal_not_answered_shows_the_plugin_installed_again_with_why(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        let sent = root.update(cx, |root, cx| {
            super::super::sidebar::heading::tests::connect(root, "plugin.remove", cx)
        });
        let why = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.plugins.errors.get("a").map(|e| e.to_string()))
        };
        let remove = |cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
            redraw(&root, cx);
            advance(&root, cx, UNDO + Duration::from_millis(100));
            assert_eq!(sent().expect("the removal is sent")["plugin"], "a");
            assert!(
                root.read_with(cx, |root, _| on_installed_tab(root).is_empty()),
                "being removed"
            );
            assert_eq!(why(cx), None);
        };

        remove(cx);
        // Longer than gasho-hub is waited for.
        advance(&root, cx, Duration::from_secs(60));
        assert_eq!(why(cx).as_deref(), Some("応答がありませんでした。"));
        assert_eq!(root.read_with(cx, |root, _| on_installed_tab(root)), ["a"]);

        remove(cx);
        root.update(cx, |root, _| root.plugins.connection_lost());
        assert_eq!(why(cx).as_deref(), Some(RESULT_LOST));
        assert_eq!(root.read_with(cx, |root, _| on_installed_tab(root)), ["a"]);
    }

    // 4rtofl/Gasho.Epic#1234 (6-6), as gasho-web's `updatable`, which is counted from the cards: a plugin being removed,
    // while 「元に戻す」 is offered and once the removal is sent, is not among those 「すべて更新」 updates.
    #[gpui::test]
    fn update_all_leaves_out_a_plugin_being_removed(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        // What 「すべて更新」 asks to update as it is pressed: nothing where it is not there, as with none to update.
        let targets = |cx: &mut VisualTestContext| -> Vec<String> {
            redraw(&root, cx);
            let Some(button) = cx.debug_bounds("plugins-update-all") else {
                return Vec::new();
            };
            cx.simulate_click(button.center(), gpui::Modifiers::none());
            redraw(&root, cx);
            let ids: Vec<String> = root.update(cx, |root, cx| {
                let Some(Dialog::Plugin(d)) = &live(root).dialog else {
                    panic!("no dialog is open");
                };
                let PluginAsk::UpdateAll(targets) = &d.ask else {
                    panic!("not 「すべて更新」's");
                };
                let ids = targets.iter().map(|t| t.id.clone()).collect();
                root.close_modal(cx);
                ids
            });
            redraw(&root, cx);
            ids
        };
        // The dialog goes at once, and leaves the button to be pressed again.
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        root.update(cx, |root, _| {
            let machines = &mut live(root).machines;
            machines.plugins = serde_json::from_value(json!([
                {"id": "a", "enabled": true, "manifest": {"name": "a", "version": "1.0.0"}},
                {"id": "b", "enabled": true, "manifest": {"name": "b", "version": "1.0.0"}}
            ]))
            .unwrap();
            machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "version": "1.1.0", "api": "1.0"}, {"id": "b", "version": "1.1.0", "api": "1.0"}]}))
            .unwrap();
        });
        redraw(&root, cx);
        assert_eq!(targets(cx), ["a", "b"]);

        root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
        redraw(&root, cx);
        assert_eq!(targets(cx), ["b"], "「元に戻す」 is offered");
        root.update(cx, |root, cx| root.grid_undo(cx));
        redraw(&root, cx);
        assert_eq!(targets(cx), ["a", "b"], "kept");

        // Its removal sent, and the other's undo offered: there is none left to update.
        root.update(cx, |root, _| {
            root.plugins.grid.removal.sent.insert("a".into());
        });
        redraw(&root, cx);
        assert_eq!(targets(cx), ["b"], "being removed");
        root.update(cx, |root, cx| root.grid_remove("b", "b", cx));
        redraw(&root, cx);
        assert!(targets(cx).is_empty());
    }

    // 4rtofl/Gasho.Epic#1239 (6-7), as gasho-web's buttons, which are pressed without a connection too: 「入れる」,
    // 「更新」 and 「無効にする」 say on the plugin's card why nothing was done.
    #[gpui::test]
    fn a_card_s_button_pressed_without_a_connection_says_why_nothing_was_done(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        // The dialog goes at once.
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        root.update(cx, |root, _| {
            let live = live(root);
            live.link = Link::Reconnecting;
            live.machines.plugins = serde_json::from_value(json!([
                {"id": "old", "enabled": true, "manifest": {"name": "old", "version": "1.0.0"}},
                {"id": "kept", "enabled": true, "manifest": {"name": "kept", "version": "1.0.0"}}
            ]))
            .unwrap();
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "old", "version": "1.1.0", "api": "1.0"}, {"id": "kept", "version": "1.0.0", "api": "1.0"},
                {"id": "new", "version": "1.0.0", "api": "1.0"}, {"id": "other", "version": "1.0.0", "api": "1.0"}]}))
            .unwrap();
        });
        redraw(&root, cx);
        for (id, line, detail, button) in [
            ("new", "plugin-card-status-new", false, "plugin-card-label-new"),
            ("old", "plugin-card-status-old", false, "plugin-card-label-old"),
            ("other", "plugin-card-status-other", true, "plugin-detail-install"),
            ("kept", "plugin-card-status-kept", true, "plugin-detail-actions"),
        ] {
            assert!(cx.debug_bounds(line).is_none(), "{id}: nothing to say yet");
            if detail {
                root.update(cx, |root, cx| root.open_dialog(Dialog::PluginDetail(id.to_owned()), cx));
                redraw(&root, cx);
            }
            let button = cx.debug_bounds(button).expect("the button is drawn");
            let at = match detail {
                // Left of the ▾ of 「無効にする」.
                true => gpui::point(button.left() + px(12.), button.center().y),
                false => button.center(),
            };
            cx.simulate_click(at, gpui::Modifiers::none());
            redraw(&root, cx);
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
            let why = root.read_with(cx, |root, _| root.plugins.errors.get(id).map(|e| e.to_string()));
            assert_eq!(why.as_deref(), Some(NOT_CONNECTED), "{id}");
            assert!(cx.debug_bounds(line).is_some(), "{id}: said on its card");
        }
        // 「外す」, once 「元に戻す」 is no longer offered.
        root.update(cx, |root, cx| root.grid_remove("kept", "kept", cx));
        redraw(&root, cx);
        advance(&root, cx, UNDO + Duration::from_millis(100));
        assert_eq!(root.read_with(cx, |root, _| on_installed_tab(root)), ["kept", "old"]);

        // Connected again, none of them is sent of itself.
        let sent = root.update(cx, |root, cx| {
            let kinds = vec!["plugin.install", "plugin.update", "plugin.enable", "plugin.remove"];
            let sent = super::super::sidebar::heading::tests::connect_to(root, kinds, cx);
            root.ws_event(gasho_gpui::ws::Event::Connected, cx);
            sent
        });
        advance(&root, cx, UNDO);
        assert_eq!(sent(), None);
    }

    // 4rtofl/Gasho.GPUI#846 (12): 「入れる」 of the detail goes as the plugin is added, with the focus the press gave it.
    // The detail keeps the keys: Esc closes it, and Tab goes on in it.
    #[gpui::test]
    fn the_detail_keeps_the_keys_once_its_plugin_is_added(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        root.update(cx, |root, _| {
            live(root).machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "version": "1.0.0", "api": "1.0"}, {"id": "new", "version": "1.0.0", "api": "1.0"}]}))
            .unwrap();
        });
        cx.update(|window, _| window.activate_window());
        root.update(cx, |root, cx| root.open_dialog(Dialog::PluginDetail("new".into()), cx));
        redraw(&root, cx);
        let button = cx.debug_bounds("plugin-detail-install").expect("「入れる」 is drawn");
        cx.simulate_click(button.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        let on =
            |cx: &mut VisualTestContext| cx.update(|window, cx| root.read(cx).plugins.grid.stops.focused_id(window));
        assert_eq!(on(cx).as_deref(), Some("detail-install"), "pressed, it has the focus");

        root.update(cx, |root, _| {
            let added = json!({"id": "new", "enabled": true, "manifest": {"name": "new", "version": "1.0.0"}});
            (live(root).machines.plugins).push(serde_json::from_value(added).unwrap());
        });
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(cx.debug_bounds("plugin-detail-install").is_none(), "added, it is gone");
        assert!(cx.debug_bounds("plugin-detail-actions").is_some());
        let detail = root.read_with(cx, |root, _| root.plugins.grid.detail_focus.clone().unwrap());
        assert!(
            cx.update(|window, cx| detail.contains_focused(window, cx)),
            "the detail has the keys"
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!root.read_with(cx, |root, _| root.modal_open()), "Esc closes it");
    }

    // 4rtofl/Gasho.Epic#1239 (6-8), as the `title` of the line in gasho-web's `PluginCard`: cut short on the card, all of
    // it shows once the pointer has rested on it.
    #[gpui::test]
    fn all_of_a_card_s_line_shows_once_the_pointer_rests_on_it(app: &mut TestAppContext) {
        const WHY: &str = "GashoPlugins の a-1.1.0.tgz を取れませんでした（404 Not Found）。";
        let (root, cx) = window(app);
        root.update(cx, |root, _| root.plugins.errors.insert("a".into(), WHY.into()));
        redraw(&root, cx);
        // The tests' fonts are 0.6em wide a character: at 12px.
        let whole = WHY.chars().count() as f32 * 12. * 0.6;
        let line = cx.debug_bounds("plugin-card-status-a").expect("the line is drawn");
        assert!(line.size.width < px(whole), "it is cut short: {line:?}");
        cx.simulate_mouse_move(line.center(), None, gpui::Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        let tooltip = cx.debug_bounds("tooltip").expect("it is said by the pointer");
        // `px-2`.
        let said = f32::from(tooltip.size.width) - 16.;
        assert!((said - whole).abs() <= 1., "all of it, {whole} wide: {tooltip:?}");
    }

    // 4rtofl/Gasho.Epic#1239 (V2), as the browser's `line-clamp-2` of a card's description in gasho-web.
    #[test]
    fn a_description_longer_than_two_lines_ends_with_an_ellipsis() {
        const SHORT: &str = "説明";
        let long = "返答の中で選んだ文を、前後の会話も見て説明します。".repeat(6);
        let lines = ["一つめの行", "二つめの行", "三つめの行"].join("\n");
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        root.update(cx, |root, _| {
            live(root).machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "short", "version": "1.0.0", "api": "1.0", "description": SHORT},
                {"id": "long", "version": "1.0.0", "api": "1.0", "description": long},
                {"id": "lines", "version": "1.0.0", "api": "1.0", "description": lines}]}))
            .unwrap();
        });
        redraw(&root, cx);
        assert!(written.cut(&long));
        assert!(written.cut("二つめの行"), "of lines of their own");
        assert!(!written.cut(SHORT), "it fits");
    }

    // 「このプラグインの設定を開く」 goes to the plugin's section of the settings, so it shows where the settings screen
    // has one (gasho-web's `usePluginsWithSettings` with what this app changes): Just Chat's own settings and those
    // kept by gasho-hub, not those kept by a browser alone, nor any of a plugin turned off.
    #[gpui::test]
    fn the_link_to_a_plugin_s_settings_shows_where_the_settings_screen_has_its_section(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let setting = |scope: &str| json!({"label": "件数", "scope": scope, "type": "number"});
            live.machines.plugins = serde_json::from_value(json!([
                {"id": "just-chat", "enabled": true, "manifest": {"name": "Just Chat", "version": "1.2.2"}},
                {"id": "kept", "enabled": true, "manifest": {"name": "kept", "settings": {"n": setting("server")}}},
                {"id": "browser", "enabled": true, "manifest": {"name": "browser", "settings": {"n": setting("browser")}}},
                {"id": "off", "enabled": false, "manifest": {"name": "off", "settings": {"n": setting("server")}}}
            ]))
            .unwrap();
        });
        for (id, linked) in [("just-chat", true), ("kept", true), ("browser", false), ("off", false)] {
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail(id, window, cx)));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id}'s detail is open");
            assert_eq!(cx.debug_bounds("plugin-detail-settings").is_some(), linked, "{id}");
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }
    }

    // gasho-web's `CardButton`: 「入れている」 shows its icon alone, its name in the tooltip, as 「入れました」 does
    // (`key.startsWith("install")`).
    #[gpui::test]
    fn an_installed_plugin_s_button_shows_its_icon_alone(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "a", "version": "1.0.0", "api": "1.0"}]}))
            .unwrap();
        });
        advance(&root, cx, Duration::from_secs(1));
        let label = cx.debug_bounds("plugin-card-label-a").expect("drawn");
        assert!(label.size.width <= px(16.), "the check alone, no words: {label:?}");
    }

    // gasho-web's 「入れました」「更新しました」 stay on a card's button for 2 seconds (`DONE_MS`).
    #[gpui::test]
    fn what_was_done_stays_on_a_card_2_seconds(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        let done = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.plugins.grid.done.contains_key("a"));
        root.update(cx, |root, cx| root.grid_done("a", false, cx));
        advance(&root, cx, DONE - Duration::from_millis(100));
        assert!(done(cx));
        advance(&root, cx, Duration::from_millis(200));
        assert!(!done(cx));
    }

    // gasho-web's label of a card's button (`AnimatePresence mode="wait"`): the one shown goes 6 down
    // (`exit={{ y: 6 }}`), and only then does the next come from 6 above (`initial={{ y: -6 }}`), both by
    // `springSnappy`.
    #[gpui::test]
    fn a_card_s_button_label_goes_down_and_the_next_comes_from_above_by_spring_snappy(app: &mut TestAppContext) {
        let (root, cx) = window(app);
        let ms = Duration::from_millis;
        let top = |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("plugin-card-label-a").expect("drawn").top());
        let near =
            |drawn: f32, want: f32, what: &str| assert!((drawn - want).abs() < 0.5, "{what}: {drawn}, not {want}");
        let rest = top(cx);
        // 「更新」 gives way to 「更新しました」 in the frame drawn now.
        root.update(cx, |root, cx| root.grid_done("a", false, cx));
        redraw(&root, cx);
        advance(&root, cx, ms(50));
        let going = Spring::SNAPPY.set_off(0., 6., 0.);
        near(top(cx) - rest, going.value(0.05), "going, 50ms in");
        let gone = going.duration().max(Spring::SNAPPY.set_off(1., 0., 0.).duration());
        // 1ms past the end of its going: at the end itself, egpui's course, which counts f32 seconds, can be on its last
        // frame.
        advance(&root, cx, gone - ms(49));
        let coming = top(cx);
        advance(&root, cx, ms(50));
        let coming_50 = top(cx);
        advance(&root, cx, ms(1000));
        let shown = top(cx);
        near(coming - shown, -6., "coming");
        near(
            coming_50 - shown,
            Spring::SNAPPY.set_off(-6., 0., 0.).value(0.05),
            "coming, 50ms in",
        );
    }

    // 4rtofl/Gasho.GPUI#809 (5, 6), 4rtofl/Gasho.GPUI#866 (8), as gasho-web's: 「動く場所」 says where a plugin's parts run.
    // An installed one's manifest tells: on the working servers its `daemon` or `wasm.daemon` (as gasho-hub's
    // `HasDaemonPart`), on gasho-hub its `wasm.hub`, and in the app besides them its `wasm.app`. The catalog says `daemon`
    // alone: one only it has, with parts of plugin API 2 (`wasm`) and no `daemon`, runs on gasho-hub.
    #[test]
    fn where_a_plugin_runs_is_said_by_its_parts() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        root.update(cx, |root, _| {
            let live = live(root);
            live.machines.plugins = serde_json::from_value(json!([
                {"id": "screen", "enabled": true, "manifest": {"name": "screen", "version": "1.0.0"}},
                {"id": "app", "enabled": true, "manifest": {"name": "app", "version": "1.0.0",
                    "wasm": {"api": "2.0", "app": "app.wasm"}}},
                {"id": "daemon", "enabled": true, "manifest": {"name": "daemon", "version": "1.0.0",
                    "daemon": {"entry": "daemon.js"}}},
                {"id": "wasm-daemon", "enabled": true, "manifest": {"name": "wasm-daemon", "version": "1.0.0",
                    "wasm": {"api": "2.0", "daemon": "daemon.wasm"}}},
                {"id": "hub", "enabled": true, "manifest": {"name": "hub", "version": "1.0.0",
                    "wasm": {"api": "2.0", "hub": "hub.wasm"}}},
                {"id": "app-daemon", "enabled": true, "manifest": {"name": "app-daemon", "version": "1.0.0",
                    "wasm": {"api": "2.0", "daemon": "daemon.wasm", "app": "app.wasm"}}},
                {"id": "app-hub", "enabled": true, "manifest": {"name": "app-hub", "version": "1.0.0",
                    "wasm": {"api": "2.0", "hub": "hub.wasm", "app": "app.wasm"}}},
                {"id": "app-both", "enabled": true, "manifest": {"name": "app-both", "version": "1.0.0",
                    "wasm": {"api": "2.0", "hub": "hub.wasm", "daemon": "daemon.wasm", "app": "app.wasm"}}},
                {"id": "both", "enabled": true, "manifest": {"name": "both", "version": "1.0.0",
                    "wasm": {"api": "2.0", "hub": "hub.wasm", "daemon": "daemon.wasm"}}}
            ]))
            .unwrap();
            live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                {"id": "listed", "version": "1.0.0", "api": "1.0"},
                {"id": "listed-daemon", "version": "1.0.0", "api": "1.0", "daemon": true},
                {"id": "listed-wasm", "version": "1.0.0", "api": "1.0", "daemon": false,
                    "wasm": {"api": "2.0", "permissions": [], "commands": []}}]}))
            .unwrap();
        });
        redraw(&root, cx);
        const SCREEN: &str = "画面の中だけ";
        for (id, said) in [
            ("screen", SCREEN),
            ("app", SCREEN),
            ("daemon", "すべての working server"),
            ("wasm-daemon", "すべての working server"),
            ("hub", "Gasho サーバー"),
            ("both", "Gasho サーバーと、すべての working server"),
            ("app-daemon", "画面と、すべての working server"),
            ("app-hub", "画面と、Gasho サーバー"),
            ("app-both", "画面と、Gasho サーバーと、すべての working server"),
            ("listed", SCREEN),
            ("listed-daemon", "すべての working server"),
            ("listed-wasm", "Gasho サーバー"),
        ] {
            written.clear();
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail(id, window, cx)));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id}'s detail is open");
            assert!(written.drew(said), "{id}: {said}");
            assert_eq!(written.drew(SCREEN), said == SCREEN, "{id}: {SCREEN}");
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }
    }

    // 4rtofl/Gasho.GPUI#866 (1, 2): the card of a plugin of the old make has a line that says why and 「更新」, and its
    // detail says it whole. Updated, neither says anything of it.
    #[test]
    fn a_plugin_of_the_old_make_is_told_to_be_updated_until_it_is() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        // Whether the card has a line, whether the detail has, whether that text is drawn, and whether the newer version
        // is offered.
        let shown = |version: &str, mut manifest: serde_json::Value, cx: &mut VisualTestContext| {
            manifest["name"] = json!("a");
            manifest["version"] = json!(version);
            root.update(cx, |root, _| {
                live(root).machines.plugins =
                    serde_json::from_value(json!([{"id": "a", "enabled": true, "manifest": manifest}])).unwrap();
            });
            written.clear();
            redraw(&root, cx);
            let card = cx.debug_bounds("plugin-card-status-a").is_some();
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
            redraw(&root, cx);
            let detail = cx.debug_bounds("plugin-detail-status").is_some();
            // Laid out once for both, which write it alike.
            let texts = [plugin::OLD_MAKE_NOTE, "v1.1.0 に更新"].map(|text| written.drew(text));
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
            (card, detail, texts)
        };
        let old = json!({"api": "1.0", "web": {"js": "web.js"}});
        assert_eq!(shown("1.0.0", old, cx), (true, true, [true, true]));
        let component = json!({"api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm"}});
        assert_eq!(shown("1.1.0", component, cx), (false, false, [false, false]));
    }

    // 4rtofl/Gasho.GPUI#866 (7): of a plugin gasho-hub does not run, whose manifest it tells with none of its parts and
    // permissions, the detail does not say what it asks of Gasho, nor where it runs. Of any other it does.
    #[test]
    fn the_detail_of_a_plugin_gasho_hub_stopped_does_not_say_what_it_does() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        for (id, hash, error, says) in [
            ("stopped", None, Some(plugin::OLD_MAKE_NOTE), false),
            ("runs", Some("a"), None, true),
            ("unsaid", None, None, true),
            ("kept", Some("a"), Some("読めません。"), true),
        ] {
            root.update(cx, |root, _| {
                live(root).machines.plugins = serde_json::from_value(json!([{"id": id, "enabled": true, "hash": hash,
                    "error": error, "manifest": {"name": id, "version": "1.0.0", "api": "1.7"}}]))
                .unwrap();
            });
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail(id, window, cx)));
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.modal_open()), "{id}'s detail is open");
            for row in ["plugin-detail-asks", "plugin-detail-runs-on"] {
                assert_eq!(cx.debug_bounds(row).is_some(), says, "{id}: {row}");
            }
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }
    }

    // 4rtofl/Gasho.GPUI#866 (9): of a plugin of the old make, said not to run, the detail does not say how it stands on the
    // working servers, whatever a gasho-hub from before tells. Of Just Chat, which goes on, and of any other it does.
    #[test]
    fn the_detail_of_the_old_make_does_not_say_how_it_stands_on_the_working_servers() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        let old = json!({"web": {"js": "web.js"}, "daemon": {"js": "daemon.js"},
            "wasm": {"api": "2.0", "daemon": "daemon.wasm"}});
        let component = json!({"wasm": {"api": "2.0", "daemon": "daemon.wasm"}});
        for (id, manifest, error, says) in [
            ("git", &old, None, false),
            ("git", &old, Some(plugin::OLD_MAKE_NOTE), false),
            ("just-chat", &old, None, true),
            ("git", &component, None, true),
        ] {
            let mut manifest = manifest.clone();
            manifest["name"] = json!(id);
            manifest["version"] = json!("1.0.0");
            manifest["api"] = json!("1.30");
            root.update(cx, |root, _| {
                live(root).machines.plugins = serde_json::from_value(json!([{"id": id, "enabled": true, "hash": "a",
                    "error": error, "manifest": manifest, "daemon": {"m1": {"state": "running"}}}]))
                .unwrap();
            });
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail(id, window, cx)));
            redraw(&root, cx);
            assert!(
                cx.debug_bounds("plugin-detail-runs-on").is_some(),
                "{id}'s detail is open"
            );
            assert_eq!(
                cx.debug_bounds("plugin-detail-machines").is_some(),
                says,
                "{id} {manifest}"
            );
            root.update(cx, |root, cx| root.close_modal(cx));
            redraw(&root, cx);
        }
    }

    // 4rtofl/Gasho.GPUI#809 (7), 4rtofl/Gasho.Epic#1546 (5): the detail's ▾ opens its menu over the dialog, where the
    // pointer presses 「外す」: the detail closes, and 「元に戻す」 is offered. A menu drawn under the dialog is not pressed:
    // the dialog's panel, drawn over it, takes the press.
    #[test]
    fn remove_in_the_detail_s_menu_is_pressed_over_the_dialog() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        // The menu comes at once.
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
        redraw(&root, cx);
        let button = cx.debug_bounds("plugin-detail-actions").expect("the button is drawn");
        // The ▾, at the button's right end.
        cx.simulate_click(
            gpui::point(button.right() - px(12.), button.center().y),
            gpui::Modifiers::none(),
        );
        redraw(&root, cx);
        assert!(
            root.read_with(cx, |root, _| root.modal_open()),
            "the ▾ leaves the detail open"
        );
        // a has an update: the menu, above the button with its right edge on the button's (`align="end"`,
        // `sideOffset={8}`), has 「無効にする」 and then 「外す」, each 32 high (`py-1.5`, 20 a line), in 6 of padding.
        let remove = gpui::point(button.right() - px(40.), button.top() - px(8. + 6. + 16.));
        written.clear();
        cx.simulate_click(remove, gpui::Modifiers::none());
        redraw(&root, cx);
        let (open, waiting) = root.read_with(cx, |root, _| {
            let waiting = root.plugins.grid.removal.waiting.as_ref().map(|(id, _)| id.clone());
            (root.modal_open(), waiting)
        });
        assert!(!open, "the detail closes");
        assert_eq!(waiting.as_deref(), Some("a"), "a waits to be removed");
        assert!(written.drew("元に戻す"), "「元に戻す」 is offered");
    }

    // 4rtofl/Gasho.GPUI#809 (7), by the keys as by Radix's menu: the menu the ▾ opened has the keys, though gpui counts
    // its focus in the detail only once it is drawn. Esc closes it alone; ↓ goes to 「無効にする」 and on to 「外す」, and
    // Enter picks it: the detail closes, and 「元に戻す」 is offered.
    #[test]
    fn remove_in_the_detail_s_menu_is_picked_by_the_keys() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|window, _| window.activate_window());
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
        redraw(&root, cx);
        let button = cx.debug_bounds("plugin-detail-actions").expect("the button is drawn");
        let open_menu = |cx: &mut VisualTestContext| {
            cx.simulate_click(
                gpui::point(button.right() - px(12.), button.center().y),
                gpui::Modifiers::none(),
            );
            redraw(&root, cx);
        };
        // Esc closes the menu alone: the detail stays.
        open_menu(cx);
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(
            root.read_with(cx, |root, _| root.modal_open()),
            "Esc leaves the detail open"
        );
        open_menu(cx);
        written.clear();
        for key in ["down", "down", "enter"] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
        }
        let (open, waiting) = root.read_with(cx, |root, _| {
            let waiting = root.plugins.grid.removal.waiting.as_ref().map(|(id, _)| id.clone());
            (root.modal_open(), waiting)
        });
        assert!(!open, "the detail closes");
        assert_eq!(waiting.as_deref(), Some("a"), "a waits to be removed");
        assert!(written.drew("元に戻す"), "「元に戻す」 is offered");
    }

    // 4rtofl/Gasho.GPUI#809 (7), by the keys alone: Tab comes to the ▾ after the main action, Enter opens the menu on its
    // first row, which has the keys though it is not drawn yet, ↓ goes on to 「外す」, and Enter picks it.
    #[test]
    fn remove_in_the_detail_s_menu_is_reached_by_tab() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window(&mut app);
        cx.update(|window, _| window.activate_window());
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
        redraw(&root, cx);
        let main = cx
            .update(|_, cx| super::super::split_button::main_focus("plugin-detail-actions", cx))
            .expect("the button is drawn");
        for _ in 0..6 {
            if cx.update(|window, _| main.is_focused(window)) {
                break;
            }
            cx.simulate_keystrokes("tab");
            redraw(&root, cx);
        }
        assert!(
            cx.update(|window, _| main.is_focused(window)),
            "Tab comes to the main action"
        );
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        // gpui clicks the ▾ as Enter is let go.
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        redraw(&root, cx);
        assert!(
            root.read_with(cx, |root, _| root.modal_open()),
            "the ▾ leaves the detail open"
        );
        written.clear();
        for key in ["down", "enter"] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
        }
        let (open, waiting) = root.read_with(cx, |root, _| {
            let waiting = root.plugins.grid.removal.waiting.as_ref().map(|(id, _)| id.clone());
            (root.modal_open(), waiting)
        });
        assert!(!open, "the detail closes");
        assert_eq!(waiting.as_deref(), Some("a"), "a waits to be removed");
        assert!(written.drew("元に戻す"), "「元に戻す」 is offered");
    }
}

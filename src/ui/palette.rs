// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The command palette (Ctrl+K / ⌘K), as gasho-web's `command-palette.tsx`: a search box over the pages, the
//! worktrees, the sessions and what can be done, ↑↓ to pick a row and Enter to run it. It is drawn of egpui's parts of
//! EasyUI's Spotlight Search. Its one highlight glides to the row picked, by framer-motion's spring 520/40/0.6
//! ([`highlight`]); a row that cannot be used now is dimmed, with why under it.
//!
//! Only the rows in view are made. Where each row lies follows from what it shows, as gasho-web's CSS lays it out
//! ([`Rows`]): the highlight goes there, and ↑↓ scroll the list there, without the rows out of view being made.

use std::rc::Rc;

use egpui::motion::Spring;
use egpui::{
    SpotlightSearchBar, SpotlightSearchHeading, SpotlightSearchHighlight, SpotlightSearchKeys, SpotlightSearchRow,
    SpotlightSearchSpot,
};
use gasho_gpui::i18n;
use gasho_gpui::selectable_list::{Key, Outcome, SelectableList, Start};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, ListAlignment, ListOffset, ListState, MouseButton, Pixels,
    SharedString, Size, Window, deferred, div, prelude::*, px, rgba,
};

use super::anim::{Slots, motion_reduced};
use super::dialogs::{BACKDROP, MENU_PRIORITY};
use super::enter;
use super::icons::icon;
use super::input::TextInput;
use super::scrollbar::{ListScroll, list_scrollbars};
use super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, RADIUS_2XL, RADIUS_LG, SURFACE, TwShadow, TwText, border,
    selected_bg, selected_fg, status_dot,
};
use super::{PALETTE, PaletteEntry, Root};

/// The priority the palette is deferred at: over the menus, and over the dialogs.
pub(super) const PRIORITY: usize = MENU_PRIORITY + 1;

/// `w-[min(36rem,calc(100vw-2rem))]`.
const WIDTH: f32 = 576.;
/// The list's `max-h-[26rem]`.
const MAX_HEIGHT: f32 = 416.;
/// The list's `p-1.5` around its rows, which the highlight keeps from its sides too (`inset-x-1.5`).
const PADDING: f32 = 6.;
/// A group's heading: `pt-2 pb-1`, a line of `text-xs`.
const HEADING: f32 = 28.;
/// A row: `py-2`, a line of `text-sm`, and one of `text-xs` under it when it has a second line.
const ROW: f32 = 36.;
const ROW_WITH_LINE: f32 = 52.;
/// Under each group but the last (`pb-1 last:pb-0`).
const GROUP_END: f32 = 4.;
/// How far from the list's edge ↑↓ leave the row they scroll to (`offsetTop - 4`).
const KEPT_IN: f32 = 4.;

pub(super) fn scroll() -> ListState {
    ListState::new(0, ListAlignment::Top, px(96.))
}

/// The keys of a shortcut, each a chip of its own, as gasho-web's `shortcutKeys` gives them: with Alt (⌥) or not.
pub(super) fn shortcut_keys(alt: bool, key: &'static str) -> Vec<&'static str> {
    match (cfg!(target_os = "macos"), alt) {
        (true, true) => vec!["⌥", "⌘", key],
        (true, false) => vec!["⌘", key],
        (false, true) => vec!["Ctrl", "Alt", key],
        (false, false) => vec!["Ctrl", key],
    }
}

/// The rows the palette shows, `shown` of `entries`, and where each of them lies, as gasho-web lays them out: a row
/// is laid out in the list with the heading of its group over it when it is the group's first, and the room under it
/// when it ends a group, or the list.
#[derive(Clone, Copy)]
struct Rows<'a> {
    entries: &'a [PaletteEntry],
    shown: &'a [usize],
}

impl<'a> Rows<'a> {
    fn len(self) -> usize {
        self.shown.len()
    }

    fn group(self, row: usize) -> &'a str {
        &self.entries[self.shown[row]].item.group
    }

    /// Whether the row is its group's first: its heading is over it.
    fn heading(self, row: usize) -> bool {
        row == 0 || self.group(row - 1) != self.group(row)
    }

    /// The row's own top in what it is laid out in, and its height.
    fn row(self, row: usize) -> (f32, f32) {
        let mut top = 0.;
        if row == 0 {
            top += PADDING;
        }
        if self.heading(row) {
            top += HEADING;
        }
        let height = if description(&self.entries[self.shown[row]]).is_empty() {
            ROW
        } else {
            ROW_WITH_LINE
        };
        (top, height)
    }

    /// The room under the row: its group's end, or the list's.
    fn after(self, row: usize) -> f32 {
        if row + 1 == self.len() {
            PADDING
        } else if self.group(row + 1) != self.group(row) {
            GROUP_END
        } else {
            0.
        }
    }

    /// The height of what the row is laid out in: its heading, the row and the room under it.
    fn item(self, row: usize) -> f32 {
        let (top, height) = self.row(row);
        top + height + self.after(row)
    }

    /// Where what the row is laid out in starts in the list.
    fn top(self, row: usize) -> f32 {
        (0..row.min(self.len())).map(|r| self.item(r)).sum()
    }

    /// The row's own top in the list, and its height.
    fn bounds(self, row: usize) -> (f32, f32) {
        let (top, height) = self.row(row);
        (self.top(row) + top, height)
    }

    /// How far the list is scrolled at `offset`.
    fn scrolled(self, offset: ListOffset) -> f32 {
        self.top(offset.item_ix) + f32::from(offset.offset_in_item)
    }

    /// The offset of the list scrolled `y` down: in the row it falls in.
    fn offset(self, y: f32) -> ListOffset {
        let mut top = 0.;
        for row in 0..self.len() {
            let item = self.item(row);
            if y < top + item {
                return ListOffset {
                    item_ix: row,
                    offset_in_item: px(y - top),
                };
            }
            top += item;
        }
        ListOffset {
            item_ix: self.len(),
            offset_in_item: px(0.),
        }
    }

    /// Scrolls `scroll`, showing `view` px of the list, as little as brings `row` into view `KEPT_IN` px from its
    /// edge, as gasho-web's palette scrolls to the row ↑↓ go to.
    fn reveal(self, row: usize, scroll: &ListState, view: f32) {
        let total = self.top(self.len());
        let scrolled = self.scrolled(scroll.logical_scroll_top());
        let (top, height) = self.bounds(row);
        let to = if top < scrolled {
            top - KEPT_IN
        } else if top + height > scrolled + view {
            top + height + KEPT_IN - view
        } else {
            return;
        };
        scroll.scroll_to(self.offset(to.clamp(0., (total - view).max(0.))));
    }
}

/// The highlight of the palettes' lists (`bg-surface-raised`, no border, its corners `radius`), egpui's: it goes to the
/// row picked by framer-motion's spring 520/40/0.6, there at once with less motion.
pub(super) fn highlight(id: &'static str, list: impl IntoElement, radius: f32, cx: &App) -> SpotlightSearchHighlight {
    SpotlightSearchHighlight::new(id, list)
        .spring(Spring::new(520., 40., 0.6))
        .animated(!motion_reduced(cx))
        .colors(|c| {
            c.background = selected_bg(HIGHLIGHT()).into();
            c.border = None;
        })
        .metrics(move |m| m.radius = px(radius))
}

/// The pointer moved over the row `row` of `list`: whether the highlight went there.
pub(super) fn point_at<Q: Clone + PartialEq>(list: &mut SelectableList<Q>, row: usize) -> bool {
    let before = list.highlighted();
    list.point_at(row);
    list.highlighted() != before
}

impl Root {
    pub(super) fn hover_palette(&self, row: usize, cx: &mut Context<Self>) {
        self.overlay.update(cx, |overlay, cx| {
            if overlay.palette.as_mut().is_some_and(|list| point_at(list, row)) {
                cx.notify();
            }
        });
    }

    /// ↑↓ in the open palette.
    pub(super) fn step_palette(&self, key: Key, cx: &mut Context<Self>) {
        let (query, rows) = self.palette_searched(cx);
        let mut overlay = self.overlay.as_mut(cx);
        let Some(list) = overlay.palette_shows(query.clone(), rows) else {
            return;
        };
        match list.press(key) {
            Outcome::Moved(_) => overlay.palette_follow = true,
            // No row is found. A new list, as in the old one the rows that come back would have the highlight where it
            // was: it goes to the first of them.
            _ => *list = SelectableList::new(Start::First, query, rows),
        }
    }

    /// Enter in the open palette: does what the row picked does.
    pub(super) fn enter_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (query, rows) = self.palette_searched(cx);
        let picked = (self.overlay.as_mut(cx))
            .palette_shows(query, rows)
            .map(|list| list.press(Key::Enter));
        if let Some(Outcome::Picked(row)) = picked {
            self.run_palette_row(row, window, cx);
        }
    }

    /// What is searched for in the palette, and how many rows it finds.
    fn palette_searched(&self, cx: &App) -> (String, usize) {
        let query = self.field(PALETTE, cx).read(cx).text().to_owned();
        (query, self.palette_rows(cx, |_, rows| rows.len()))
    }
}

/// The palette, its rows' moving parts laid out `over` the layer deferred after it, in a window `viewport` in size.
#[allow(clippy::too_many_arguments)]
pub fn render(
    entries: Rc<Vec<PaletteEntry>>,
    shown: Rc<Vec<usize>>,
    active: usize,
    input: Entity<TextInput>,
    scroll: &ListState,
    follow: bool,
    viewport: Size<Pixels>,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    if scroll.item_count() != shown.len() {
        let top = scroll.logical_scroll_top();
        scroll.reset_with_uniform_height(shown.len(), px(ROW_WITH_LINE));
        scroll.scroll_to(top);
    }
    let rows = Rows {
        entries: &entries,
        shown: &shown,
    };
    let list = if shown.is_empty() {
        div()
            .px_3()
            .py_8()
            .m(px(PADDING))
            .flex()
            .justify_center()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text_with(
                "app-palette-none",
                [("query", input.read(cx).text().trim().into())],
            ))
            .into_any_element()
    } else {
        // What the list shows, short of its height cap: so many rows are not made to be measured.
        let mut height = 0.;
        for row in 0..rows.len() {
            height += rows.item(row);
            if height >= MAX_HEIGHT {
                break;
            }
        }
        let height = height.min(MAX_HEIGHT);
        if follow {
            let view = f32::from(scroll.viewport_bounds().size.height);
            rows.reveal(active, scroll, if view > 0. { view } else { height });
        }
        let (at, row_height) = rows.bounds(active);
        let over = over.clone();
        let list = gpui::list(
            scroll.clone(),
            cx.processor({
                let (entries, shown) = (entries.clone(), shown.clone());
                move |_, row: usize, _, cx| {
                    let rows = Rows {
                        entries: &entries,
                        shown: &shown,
                    };
                    // The padding is the rows', so that it scrolls with them. A flex row right in a list would be
                    // only as wide as its contents.
                    div()
                        .px(px(PADDING))
                        .when(row == 0, |b| b.pt(px(PADDING)))
                        .pb(px(rows.after(row)))
                        .when(rows.heading(row), |b| b.child(heading(rows.group(row).to_owned())))
                        .child(render_row(&entries[shown[row]], row, row == active, &over, cx))
                        .into_any_element()
                }
            }),
        )
        .h(px(height))
        .min_h_0()
        .w_full();
        let scrolled = Scrolled {
            scroll: scroll.clone(),
            entries: entries.clone(),
            shown: shown.clone(),
        };
        let highlighted = highlight("palette-highlight", list, RADIUS_LG, cx).spot({
            let scrolled = scrolled.clone();
            // It is asked once the list is laid out, which puts its scroll where it can be.
            move |_, _| {
                let spot = SpotlightSearchSpot::new(px(at), px(row_height));
                Some(spot.inset(px(PADDING)).scrolled(px(scrolled.scrolled())))
            }
        });
        // The list scrolls inside the frame (`overflow-y-auto`), which the bar is on.
        let frame = div().min_h_0().w_full().flex().flex_col().child(highlighted);
        list_scrollbars("palette-scrollbar", frame, scrolled).into_any_element()
    };
    let root = cx.entity().downgrade();
    let search = SpotlightSearchBar::new("palette-esc", input)
        .close_label("esc")
        .on_close(move |_, cx| {
            root.update(cx, |this, cx| this.close_palette(cx)).ok();
        })
        .colors(|c| {
            c.icon = MUTED_FG().into();
            c.close_background = None;
            c.close_text = MUTED_FG().into();
        })
        .metrics(|m| {
            // The field without its own box (`h-12`): the palette's top is the box.
            m.padding_y = px(0.);
            m.field_height = Some(px(48.));
            m.close_mono = false;
            m.close_pointer = false;
        });
    let card = div()
        .id("palette")
        .debug_selector(|| "palette".into())
        .occlude()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .text_color(FOREGROUND())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .debug_selector(|| "palette-search".into())
                .flex_none()
                .child(search),
        )
        .child(list)
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_4()
                .px_4()
                .py_2()
                .border_t_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(keycaps(["↑", "↓"]).label(i18n::text("app-palette-move")))
                .child(keycaps(["↵"]).label(i18n::text("app-palette-run")))
                .child(div().flex_1())
                .child(keycaps(shortcut_keys(false, "K")).label(i18n::text("app-palette-toggle"))),
        );
    let width = f32::from(viewport.width);
    let overlay = div()
        .id("palette-overlay")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .items_start()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_palette(cx)))
        .child(enter::panel(
            "palette-enter",
            // `top-[calc(var(--safe-top)+3rem)] sm:top-24`, `max-h-[calc(100dvh-var(--safe-top)-4rem)]`.
            div()
                .debug_selector(|| "palette-frame".into())
                .w(px(WIDTH.min(width - 32.)))
                .mt(px(if width >= 640. { 96. } else { 48. }))
                .max_h(viewport.height - px(64.))
                .flex()
                .flex_col(),
            div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .shadow(TwShadow::Xl2.layers()),
            card,
        ));
    deferred(enter::backdrop(
        "palette-backdrop",
        super::touch::to_edges(overlay, px(0.)),
        rgba(BACKDROP),
    ))
    .with_priority(PRIORITY)
}

fn heading(group: String) -> impl IntoElement {
    SpotlightSearchHeading::new(group).colors(|c| c.text = MUTED_FG().into())
}

fn description(entry: &PaletteEntry) -> &str {
    entry.unavailable.as_deref().unwrap_or(&entry.item.description)
}

fn render_row(entry: &PaletteEntry, row: usize, active: bool, over: &Slots, cx: &Context<Root>) -> AnyElement {
    let mark = match &entry.dot {
        Some((key, dot)) => status_dot(SharedString::from(format!("palette-ping-{key}")), *dot, 10., Some(over)),
        None => icon(entry.icon, 16., MUTED_FG()).into_any_element(),
    };
    let description = description(entry);
    let root = cx.entity().downgrade();
    let title = div()
        .truncate()
        .when(active && entry.unavailable.is_none(), |b| {
            b.text_color(selected_fg(FOREGROUND()))
        })
        .child(entry.item.label.clone());
    let mut line = SpotlightSearchRow::new(("palette-row", row), title)
        .leading(mark)
        // Its mark and its text are dimmed; the keys stay as they are.
        .disabled(entry.unavailable.is_some())
        .on_click(move |window, cx| {
            root.update(cx, |this, cx| this.run_palette_row(row, window, cx)).ok();
        })
        .colors(|c| {
            c.title = FOREGROUND().into();
            c.title_selected = FOREGROUND().into();
            c.description = MUTED_ON_GRAY().into();
        })
        .metrics(|m| {
            m.padding_x = px(10.);
            m.padding_y = px(8.);
            m.title_weight = FontWeight::NORMAL;
        });
    if !description.is_empty() {
        // Cut at the palette's width, and told in full under the pointer (gasho-web's `title`).
        line = line.description(
            div()
                .id(("palette-note", row))
                .debug_selector(move || format!("palette-note-{row}"))
                .w_full()
                .truncate()
                .tooltip(super::tooltip::text(description.to_owned()))
                .child(description.to_owned()),
        );
    }
    if !entry.keys.is_empty() {
        line = line.trailing(keycaps(entry.keys.iter().copied()));
    }
    div()
        .debug_selector(move || format!("palette-row-{row}"))
        .on_mouse_move(cx.listener(move |this, _, _, cx| this.hover_palette(row, cx)))
        .child(line)
        .into_any_element()
}

/// gasho-web's `Keys`: each key a chip.
fn keycaps(keys: impl IntoIterator<Item = &'static str>) -> SpotlightSearchKeys {
    SpotlightSearchKeys::new(keys).colors(|c| c.text = MUTED_FG().into())
}

/// The list `scroll` of the rows `shown` of `entries`, scrolled in px of its rows as they lie ([`Rows`]).
#[derive(Clone)]
struct Scrolled {
    scroll: ListState,
    entries: Rc<Vec<PaletteEntry>>,
    shown: Rc<Vec<usize>>,
}

impl Scrolled {
    fn rows(&self) -> Rows<'_> {
        Rows {
            entries: &self.entries,
            shown: &self.shown,
        }
    }
}

impl ListScroll for Scrolled {
    fn height(&self) -> f32 {
        let rows = self.rows();
        rows.top(rows.len())
    }

    fn scrolled(&self) -> f32 {
        self.rows().scrolled(self.scroll.logical_scroll_top())
    }

    fn scroll_to(&self, to: f32) {
        self.scroll.scroll_to(self.rows().offset(to));
    }
}

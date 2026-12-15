// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The command palette (Ctrl+K / ⌘K), as gasho-web's `command-palette.tsx`: a search box over the pages, the
//! worktrees, the sessions and what can be done, ↑↓ to pick a row and Enter to run it. Its one highlight glides to the
//! row picked, by framer-motion's spring 520/40/0.6 ([`Spring::GLIDE`]); a row that cannot be used now is dimmed, with
//! why under it.
//!
//! Only the rows in view are made. Where each row lies follows from what it shows, as gasho-web's CSS lays it out
//! ([`Rows`]): the highlight goes there, and ↑↓ scroll the list there, without the rows out of view being made.

use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, Element, ElementId, Entity, GlobalElementId, InspectorElementId,
    LayoutId, ListAlignment, ListOffset, ListState, MouseButton, Pixels, SharedString, Size, Window, deferred, div,
    fill, point, prelude::*, px, rgba, size,
};

use super::anim::{Course, HoverColors, HoverColorsExt, Slots, Timing, motion_reduced};
use super::dialogs::BACKDROP;
use super::enter;
use super::icons::icon;
use super::input::TextInput;
use super::scrollbar::{ListScroll, list_scrollbars};
use super::theme::{
    BACKGROUND, FOREGROUND, MUTED_FG, RADIUS_2XL, RADIUS_LG, SURFACE, SURFACE_RAISED, TwShadow, TwText, border,
    status_dot,
};
use super::{PaletteEntry, Root};

/// The priority the palette is deferred at: over the menus, and over the dialogs.
pub(super) const PRIORITY: usize = 4;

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
            .child(format!("「{}」に合うものがありません", input.read(cx).text().trim()))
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
        let highlight = rows.bounds(active);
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
                        .child(render_row(&entries[shown[row]], row, &over, cx))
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
        let highlighted = Highlighted {
            list: list.into_any_element(),
            scrolled: scrolled.clone(),
            to: [highlight.0, highlight.1],
            reduced: motion_reduced(cx),
        };
        // The list scrolls inside the frame (`overflow-y-auto`), which the bar is on.
        let frame = div().min_h_0().w_full().flex().flex_col().child(highlighted);
        list_scrollbars("palette-scrollbar", frame, scrolled).into_any_element()
    };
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
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .border_b_1()
                .border_color(border())
                .child(icon("search", 16., MUTED_FG()))
                .child(
                    // The field without its own box (`h-12`): the palette's top is the box.
                    div().flex_1().min_w_0().h(px(48.)).flex().items_center().child(input),
                )
                .child(close_button(cx)),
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
                .child(hint(&["↑", "↓"], "移動"))
                .child(hint(&["↵"], "実行"))
                .child(div().flex_1())
                .child(hint(&shortcut_keys(false, "K"), "開く・閉じる")),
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
    deferred(enter::backdrop("palette-backdrop", overlay, rgba(BACKDROP))).with_priority(PRIORITY)
}

/// 「esc」, which closes the palette (Radix's `Dialog.Close`): `text-[10px]` in a box of the borders' colour, lit under
/// the pointer.
fn close_button(cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .id("palette-esc")
        .debug_selector(|| "palette-esc".into())
        .flex_none()
        .px(px(6.))
        .py(px(2.))
        .rounded(px(4.))
        .border_1()
        .border_color(border())
        .text_size(px(10.))
        .line_height(px(15.))
        .text_color(MUTED_FG())
        .hover_colors(HoverColors::default().text(MUTED_FG(), FOREGROUND()))
        .on_click(cx.listener(|this, _, _, cx| this.close_palette(cx)))
        .child("esc")
}

/// What a line of keys under the list says: `keys`, then `label`.
fn hint(keys: &[&'static str], label: &'static str) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(keycaps(keys))
        .child(label)
}

fn heading(group: String) -> impl IntoElement {
    div()
        .px(px(10.))
        .pt_2()
        .pb_1()
        .tw_text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .child(group)
}

fn description(entry: &PaletteEntry) -> &str {
    entry.unavailable.as_deref().unwrap_or(&entry.item.description)
}

fn render_row(entry: &PaletteEntry, row: usize, over: &Slots, cx: &Context<Root>) -> AnyElement {
    let mark = match &entry.dot {
        Some((key, dot)) => status_dot(SharedString::from(format!("palette-ping-{key}")), *dot, 10., Some(over)),
        None => icon(entry.icon, 16., MUTED_FG()).into_any_element(),
    };
    let description = description(entry);
    let usable = entry.unavailable.is_none();
    div()
        .id(("palette-row", row))
        .debug_selector(move || format!("palette-row-{row}"))
        .flex()
        .items_center()
        .gap_3()
        .px(px(10.))
        .py_2()
        .when(usable, |b| b.cursor_pointer())
        .on_mouse_move(cx.listener(move |this, _, _, cx| this.hover_palette(row, cx)))
        .when(usable, |b| {
            b.on_click(cx.listener(move |this, _, window, cx| this.run_palette_row(row, window, cx)))
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                // The keys stay as they are.
                .when(!usable, |b| b.opacity(0.5))
                .child(
                    div()
                        .size(px(20.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(mark),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().tw_text_sm().child(entry.item.label.clone()))
                        .when(!description.is_empty(), |b| {
                            b.child(
                                div()
                                    .truncate()
                                    .tw_text_xs()
                                    .text_color(MUTED_FG())
                                    .child(description.to_owned()),
                            )
                        }),
                ),
        )
        .when(!entry.keys.is_empty(), |b| b.child(keycaps(&entry.keys)))
        .into_any_element()
}

/// gasho-web's `Keys`: each key a chip.
fn keycaps(keys: &[&'static str]) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .children(keys.iter().map(|&key| {
            div()
                .h(px(20.))
                .min_w(px(20.))
                .px_1()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .text_size(px(11.))
                .line_height(px(11.))
                .text_color(MUTED_FG())
                .child(key)
        }))
}

/// The list, with its one highlight (`rounded-lg bg-surface-raised`, `inset-x-1.5`) under its rows: its top and its
/// height go to the active row's `to` by [`Spring::GLIDE`], from where they are and as fast as they go, there at once
/// as it is first drawn (`initial={false}`) or with less motion. They are kept where they are in the list, which
/// scrolls under them, as gasho-web's highlight lies in the list it scrolls with.
struct Highlighted {
    list: AnyElement,
    scrolled: Scrolled,
    to: [f32; 2],
    reduced: bool,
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

/// The highlight's top and height as the active row lies at `to`, by `timing` from where they were going: there at
/// once as it is first drawn.
fn glide(was: Option<[Course; 2]>, to: [f32; 2], timing: Timing, now: Instant) -> [Course; 2] {
    match was {
        Some(mut courses) => {
            for (course, to) in courses.iter_mut().zip(to) {
                course.set(to, timing, now);
            }
            courses
        }
        None => to.map(Course::at),
    }
}

impl Element for Highlighted {
    type RequestLayoutState = ();
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        Some("palette-highlight".into())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.list.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Bounds<Pixels> {
        // The list puts its scroll where it can be as it lays its rows out.
        self.list.prepaint(window, cx);
        let scrolled = self.scrolled.scrolled();
        let now = cx.background_executor().now();
        let timing: Timing = if self.reduced {
            Tween::TRANSITION.lasting(0).into()
        } else {
            Spring::GLIDE.into()
        };
        let [y, height] = window.with_element_state(id.expect("the highlight has an id"), |was, _| {
            let courses = glide(was, self.to, timing, now);
            (courses, courses)
        });
        if y.moving(now) || height.moving(now) {
            window.request_animation_frame();
        }
        Bounds::new(
            point(bounds.left() + px(PADDING), bounds.top() + px(y.value(now) - scrolled)),
            size(bounds.size.width - px(2. * PADDING), px(height.value(now))),
        )
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        highlight: &mut Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        #[cfg(test)]
        tests::HIGHLIGHT.set(Some(*highlight));
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            window.paint_quad(fill(*highlight, SURFACE_RAISED()).corner_radii(px(RADIUS_LG)));
        });
        self.list.paint(window, cx);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::Cell;

    use gpui::Bounds;

    thread_local! {
        /// The highlight as painted last.
        pub(in crate::ui) static HIGHLIGHT: Cell<Option<Bounds<gpui::Pixels>>> = const { Cell::new(None) };
    }
}

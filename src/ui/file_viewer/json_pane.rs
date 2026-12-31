// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A JSON or a JSONL drawn as a tree, in the Viewer and in the file panel: a row for each value, which opens and closes
//! what holds others as it is pressed, and has, under the pointer, what copies the way to it and the value. What is
//! searched for is brought into view, also from inside what is closed. Only the rows in view are made each frame.
//!
//! Tab comes to one of the rows, that pressed or found last, and to what copies it: there may be many. The arrows, Home,
//! End and the page keys go from it to the others.

use std::ops::Range;
use std::sync::Arc;

use gasho_gpui::i18n;
use gpui::{
    AnyElement, AnyView, App, Bounds, ClipboardItem, Context, Entity, Focusable, KeyDownEvent, MouseButton, Pixels,
    Render, ScrollEvent, ScrollHandle, SharedString, Subscription, Task, Window, div, point, prelude::*, px, relative,
    size,
};

use super::super::anim::{GroupHoverExt, HoverColorsExt};
use super::super::dock_panel::panel_button;
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE};
use super::super::focus_ring::{FocusRingExt, focus_visible, watch_pointer};
use super::super::fonts::{mono_text, sans};
use super::super::icons::icon;
use super::super::input::{InputEvent, TextInput};
use super::super::lazy_rows::lazy_rows;
use super::super::markdown_view::COPIED_FOR;
use super::super::scrollbar::{ScrollbarsExt, vertical_bar_room};
use super::super::search_bar::search_bar;
use super::super::tab_stops::{self, BUTTON_KEYS, KeyedExt, Stops};
use super::super::theme::{
    AMBER, AMBER_300, EMERALD_300, FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, MUTED_ON_GRAY, RADIUS_SM, RED_400, SKY_300,
    SURFACE, TwText, VIOLET_300, border, border_hover, rgb, soft,
};
use super::super::tooltip;
use super::super::touch::ScrollsDown as _;
use super::json::{Found, Kind, Tree, is_cut, width};

const ROW_HEIGHT: f32 = 24.;
/// Above the first row and under the last.
const PADDING: f32 = 6.;
const INDENT: f32 = 16.;
/// What more values hold is indented no further, to keep room for what it says.
const MAX_INDENT: usize = 12;
/// How much of a row's width is left of what it says at most, which what copies the row does not cover then.
const MOST_INDENT: f32 = 0.4;
/// How much of the rest a name takes at most.
const MOST_NAME: f32 = 0.6;
const MARK: f32 = 14.;
const GAP: f32 = 6.;
/// At the ends of a row.
const ROW_PADDING: f32 = 12.;
/// The width of what copies a row, over the end of it: the value alone, and the way to it too.
const COPIES: [f32; 2] = [90., 168.];

// The parts the keys come to, by their ids among the stops of where the tree is.
const SEARCH: &str = "json-search";
const PREVIOUS: &str = "json-previous";
const NEXT: &str = "json-next";
const ROW: &str = "json-row";
const COPY_PATH: &str = "json-copy-path";
const COPY_VALUE: &str = "json-copy-value";
const PARTS: [&str; 6] = [SEARCH, PREVIOUS, NEXT, ROW, COPY_PATH, COPY_VALUE];

/// The id of what is said of a line of JSONL that is no JSON.
const BROKEN: &str = "viewer-json-line-broken";

/// The id of what the search says while nothing is typed.
const FIND: &str = "viewer-json-search";

/// Where a tree is shown: in the Viewer or in the file panel.
pub(super) struct Place {
    /// The parts the keys come to there.
    pub(super) stops: Stops,
    /// What the file panel scrolls by; none in the Viewer.
    pub(super) within: Option<ScrollHandle>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Path,
    Value,
}

/// What the row of the value found shows in place of its name and of what it says, for what is found to be seen.
#[derive(Default)]
struct Shown {
    found: Option<Found>,
    /// The width of the row it is for.
    row: f32,
    name: Option<String>,
    value: Option<String>,
}

pub(super) struct JsonPane {
    place: Place,
    tree: Arc<Tree>,
    /// Whether each value is open, by its place in the tree.
    open: Vec<bool>,
    /// The values that have a row: those in what is open.
    rows: Vec<usize>,
    search: Entity<TextInput>,
    _typed: Subscription,
    looking: Option<Task<()>>,
    /// The values found, once something is searched for, and which of them is shown.
    found: Option<Vec<usize>>,
    at: usize,
    shown: Shown,
    locating: Option<Task<()>>,
    /// The row to bring into view once the tree is as high as its rows now need.
    showing: Option<usize>,
    /// What was opened to show what is found, not by the person.
    opened: Vec<usize>,
    /// The value whose row the keys come to.
    current: usize,
    /// The part of that row that had the keys as it was drawn last.
    had_keys: Option<&'static str>,
    /// What was copied last, said so for a while.
    copied: Option<(usize, Part)>,
    forgetting: Option<Task<()>>,
    scroll: ScrollHandle,
}

impl JsonPane {
    pub(super) fn new(tree: Tree, place: Place, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(false, "", i18n::text(FIND), cx).search().pass_tab());
        let typed = cx.subscribe(&search, |this, _, event, cx| match event {
            InputEvent::Edited => this.look(cx),
            InputEvent::Submit => this.step(1, cx),
            _ => {}
        });
        let open = tree.open_at_first();
        Self {
            place,
            current: tree.first(),
            rows: tree.rows(&open),
            open,
            tree: Arc::new(tree),
            search,
            _typed: typed,
            looking: None,
            found: None,
            at: 0,
            shown: Shown::default(),
            locating: None,
            showing: None,
            opened: Vec::new(),
            had_keys: None,
            copied: None,
            forgetting: None,
            scroll: ScrollHandle::new(),
        }
    }

    pub(super) fn search(&self) -> &Entity<TextInput> {
        &self.search
    }

    pub(super) fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// Draws `tree`, of the same file read again: what was open, searched for and in view of the one before stays so.
    pub(super) fn read_again(&mut self, tree: Tree, cx: &mut Context<Self>) {
        let shown = self.found_value();
        let also: Vec<usize> = std::iter::once(self.current).chain(shown).collect();
        let places = self.tree.places_in(&tree, &also);
        let mut open = tree.open_at_first();
        for (&before, &now) in &places {
            open[now] = self.open[before];
        }
        self.current = std::iter::once(self.current)
            .chain(self.tree.holders(self.current))
            .find_map(|value| places.get(&value).copied())
            .unwrap_or_else(|| tree.first());
        self.rows = tree.rows(&open);
        self.open = open;
        self.opened = (self.opened.iter())
            .filter_map(|value| places.get(value).copied())
            .collect();
        self.copied = None;
        // What is being looked for in the tree before is not found in this one.
        self.looking = None;
        let query = self.search.read(cx).text().to_owned();
        self.found = (!query.is_empty()).then(|| tree.find(&query));
        self.tree = Arc::new(tree);
        let shown = shown.and_then(|value| self.found.as_ref()?.binary_search(places.get(&value)?).ok());
        if let Some(at) = shown {
            self.at = at;
            self.see_found(cx);
            cx.notify();
        } else {
            self.at = self.at.min(self.found.as_ref().map_or(0, Vec::len).saturating_sub(1));
            self.show_found(cx);
        }
    }

    /// Looks for what is typed, away from the window: a large file takes longer than a frame.
    fn look(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().to_owned();
        if query.is_empty() {
            self.looking = None;
            self.found = None;
            // What was found last stays open, to be read.
            self.opened.clear();
            self.see_found(cx);
            cx.notify();
            return;
        }
        let tree = self.tree.clone();
        let found = cx.background_executor().spawn(async move { tree.find(&query) });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                for holder in this.opened.drain(..) {
                    this.open[holder] = false;
                }
                this.rows = this.tree.rows(&this.open);
                this.found = Some(found);
                this.at = 0;
                this.show_found(cx);
            })
            .ok();
        }));
    }

    /// Takes back what is searched for. What goes through those found is gone with it, and the field takes the keys.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_text("", cx));
        self.look(cx);
        window.focus(&self.search.read(cx).focus_handle(cx), cx);
    }

    /// Goes `by` values on among those found, and around.
    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.found.as_ref().map_or(0, Vec::len);
        if count > 0 {
            self.at = (self.at as isize + by).rem_euclid(count as isize) as usize;
            self.show_found(cx);
        }
    }

    /// The value found that is shown.
    fn found_value(&self) -> Option<usize> {
        self.found.as_ref()?.get(self.at).copied()
    }

    /// Opens all that holds the value found, and scrolls to it.
    fn show_found(&mut self, cx: &mut Context<Self>) {
        self.see_found(cx);
        cx.notify();
        let Some(value) = self.found_value() else {
            return;
        };
        for holder in self.tree.holders(value) {
            if !self.open[holder] {
                self.open[holder] = true;
                self.opened.push(holder);
            }
        }
        self.rows = self.tree.rows(&self.open);
        self.current = value;
        // In the order of the text, as their places are.
        let Ok(row) = self.rows.binary_search(&value) else {
            return;
        };
        self.showing = Some(row);
        let top = px(PADDING + row as f32 * ROW_HEIGHT);
        let height = self.scroll.bounds().size.height;
        let offset = self.scroll.offset();
        if top + offset.y < px(0.) || top + px(ROW_HEIGHT) + offset.y > height {
            // Under some of what is before it.
            let content = px(self.rows.len() as f32 * ROW_HEIGHT + 2. * PADDING);
            let above = (top - height * 0.3).min(content - height).max(px(0.));
            self.scroll_to(row, -above);
        } else {
            self.scroll_to(row, offset.y);
        }
    }

    /// Has the row of the value found show what is found, where that is past what the row has room for.
    fn see_found(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().to_owned();
        self.shown.found = None;
        self.locating = None;
        if let Some(value) = self.found_value() {
            let tree = self.tree.clone();
            if tree.is_long(value) {
                let found = cx
                    .background_executor()
                    .spawn(async move { tree.locate(value, &query) });
                self.locating = Some(cx.spawn(async move |this, cx| {
                    let found = found.await;
                    this.update(cx, |this, cx| {
                        this.shown.found = found;
                        this.fit_found(this.row_width());
                        cx.notify();
                    })
                    .ok();
                }));
            } else {
                self.shown.found = tree.locate(value, &query);
            }
        }
        self.fit_found(self.row_width());
    }

    /// As [`JsonPane::see_found`], in a row `row` wide.
    fn fit_found(&mut self, row: f32) {
        let seen = (self.found_value().zip(self.shown.found.as_ref())).map(|(value, found)| {
            let label = self.label(value).unwrap_or_default();
            let room = if found.in_name {
                self.name_room(value, row)
            } else {
                self.value_room(value, &label, row)
            };
            (found.in_name, found.seen_in(room))
        });
        self.shown.row = row;
        (self.shown.name, self.shown.value) = match seen {
            Some((true, name)) => (name, None),
            Some((false, value)) => (None, value),
            None => (None, None),
        };
    }

    /// How wide a row is: as it was drawn last, or as in a narrow panel before that.
    fn row_width(&self) -> f32 {
        let width = f32::from(self.scroll.bounds().size.width) - vertical_bar_room(&self.scroll);
        if width > 0. { width } else { 320. }
    }

    fn indent(&self, value: usize, row: f32) -> f32 {
        (8. + INDENT * self.tree.indent(value).min(MAX_INDENT) as f32).min(row * MOST_INDENT)
    }

    /// What a row has before its value: the name, or else the number.
    fn label(&self, value: usize) -> Option<String> {
        (self.tree.drawn_name(value)).or_else(|| self.tree.number(value).map(|number| number.to_string()))
    }

    /// The width a name has at most in a row `row` wide, in the size of its letters.
    fn name_room(&self, value: usize, row: f32) -> f32 {
        (row - self.indent(value, row) - ROW_PADDING) * MOST_NAME / TEXT_SIZE
    }

    /// What is left of the row for the value after `label` and what is said of the value.
    fn value_room(&self, value: usize, label: &str, row: f32) -> f32 {
        let name = width(label.chars()).min(self.name_room(value, row));
        let said = match self.tree.kind(value) {
            Kind::Broken => width(i18n::text(BROKEN).chars()),
            _ => width(self.tree.drawn_count(value).unwrap_or_default().chars()),
        };
        (row - self.indent(value, row) - ROW_PADDING - MARK - 3. * GAP) / TEXT_SIZE - name - said
    }

    /// The width of what copies the row, which is over the end of it.
    fn copies(&self, value: usize) -> f32 {
        COPIES[usize::from(self.tree.holders(value).next().is_some())]
    }

    /// Whether `drawn` is the tree still. The mouse presses what the last frame drew: the file may have been read again
    /// since, and its values be others.
    fn is_still(&self, drawn: &Arc<Tree>) -> bool {
        Arc::ptr_eq(&self.tree, drawn)
    }

    /// Opens or closes what holds others.
    fn press(&mut self, value: usize, cx: &mut Context<Self>) {
        self.current = value;
        if self.tree.holds(value) {
            self.open[value] = !self.open[value];
            self.opened.retain(|&opened| opened != value);
            self.rows = self.tree.rows(&self.open);
        }
        cx.notify();
    }

    /// The row the keys come to: that of what holds the value, once it is closed.
    fn current_row(&self) -> Option<usize> {
        std::iter::once(self.current)
            .chain(self.tree.holders(self.current))
            .find_map(|value| self.rows.binary_search(&value).ok())
            .or((!self.rows.is_empty()).then_some(0))
    }

    /// The part the mouse pressed takes the keys from what had them, as the window has once the mouse is pressed in the
    /// Viewer. The search keeps them, for more to be typed.
    fn take_keys(&self, part: &'static str, window: &mut Window, cx: &mut App) {
        if (self.place.stops.focused_id(window)).is_none_or(|id| id.as_str() != SEARCH) {
            window.focus(&self.place.stops.get(part, cx), cx);
        }
    }

    /// The part of that row that has the keys.
    fn part_with_keys(&self, window: &Window, cx: &App) -> Option<&'static str> {
        [ROW, COPY_PATH, COPY_VALUE]
            .into_iter()
            .find(|&part| self.place.stops.get(part, cx).is_focused(window))
    }

    /// Goes from the row that has the keys to another.
    fn row_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let Some(row) = self.current_row().filter(|_| !keystroke.modifiers.modified()) else {
            return;
        };
        let page = (f32::from(self.scroll.bounds().size.height) / ROW_HEIGHT) as usize;
        let page = page.saturating_sub(1).max(1);
        let to = match keystroke.key.as_str() {
            "up" => row.saturating_sub(1),
            "down" => row + 1,
            "home" => 0,
            "end" => self.rows.len(),
            "pageup" => row.saturating_sub(page),
            "pagedown" => row + page,
            _ => return,
        };
        let to = to.min(self.rows.len() - 1);
        self.current = self.rows[to];
        self.reveal(to);
        // What copies the row before may have them, and goes with that.
        window.focus(&self.place.stops.get(ROW, cx), cx);
        cx.stop_propagation();
        cx.notify();
    }

    /// Scrolls as little as brings the row into view.
    fn reveal(&self, row: usize) {
        let top = px(row as f32 * ROW_HEIGHT);
        let bottom = top + px(ROW_HEIGHT + 2. * PADDING);
        let height = self.scroll.bounds().size.height;
        let offset = self.scroll.offset();
        let y = if top + offset.y < px(0.) {
            -top
        } else if bottom + offset.y > height {
            height - bottom
        } else {
            offset.y
        };
        self.scroll_to(row, y);
    }

    /// Scrolls the tree to `y`, and the file panel as little as brings the row into view then: a low window has no room
    /// for all of the tree.
    fn scroll_to(&self, row: usize, y: Pixels) {
        let view = self.scroll.bounds();
        self.scroll.set_offset(point(self.scroll.offset().x, y));
        let top = view.top() + px(PADDING + row as f32 * ROW_HEIGHT) + y;
        let row = Bounds::new(point(view.left(), top), size(view.size.width, px(ROW_HEIGHT)));
        tab_stops::reveal(row, &self.place.within);
    }

    fn copy(&mut self, value: usize, part: Part, cx: &mut Context<Self>) {
        let text = match part {
            Part::Path => self.tree.path(value),
            Part::Value => self.tree.copied(value),
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied = Some((value, part));
        self.forgetting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn render_search(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let found = self.found.as_ref().map(|found| {
            let said = if found.is_empty() {
                i18n::text("viewer-json-not-found").into_owned()
            } else {
                format!("{} / {}", self.at + 1, found.len())
            };
            let selector = format!("json-found {said}");
            div().debug_selector(move || selector).flex_none().child(said)
        });
        let steps = self.found.as_ref().is_some_and(|found| !found.is_empty());
        let step = |id: &'static str, name: &'static str, label: &'static str, by: isize| {
            panel_button(id, steps)
                .debug_selector(move || id.into())
                .tooltip(self.tip(move || i18n::text(label).into()))
                .child(icon(name, 14., MUTED_FG()))
                .when(steps, |b| {
                    b.on_click(cx.listener(move |this, _, window, cx| {
                        this.step(by, cx);
                        this.take_keys(id, window, cx);
                    }))
                })
                .keyed_if(
                    &self.place.stops.stop(id, cx),
                    steps.then(|| act(cx, move |this, cx| this.step(by, cx))),
                )
        };
        let on_clear = cx.listener(|this, _: &(), window, cx| this.clear(window, cx));
        let field = self.search.read(cx).focus_handle(cx);
        let stop = (self.place.stops).keep(SEARCH, field, self.place.within.as_ref(), cx);
        stop.drawn(div().id("json-search-bar"))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .p_2()
            .border_b_1()
            .border_color(border())
            .tw_text_xs()
            .tabular_nums()
            .text_color(MUTED_FG())
            // Esc clears what is typed first, and then does what it does elsewhere.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let search = this.search.read(cx);
                if event.keystroke.key == "escape" && !search.is_composing() && !search.text().is_empty() {
                    this.clear(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(360.))
                    .child(search_bar(SEARCH, &self.search, on_clear)),
            )
            .children(found)
            .child(step(PREVIOUS, "chevron-up", "viewer-json-previous", -1))
            .child(step(NEXT, "chevron-down", "viewer-json-next", 1))
    }

    fn render_rows(&self, rows: Range<usize>, window: &Window, cx: &Context<Self>) -> Vec<AnyElement> {
        let current = self.current_row();
        rows.filter_map(|row| Some(self.render_row(*self.rows.get(row)?, current == Some(row), window, cx)))
            .collect()
    }

    /// The row of a value; `current`: the one the keys come to.
    fn render_row(&self, value: usize, current: bool, window: &Window, cx: &Context<Self>) -> AnyElement {
        let tree = &self.tree;
        let stops = &self.place.stops;
        let stop = current.then(|| stops.stop(ROW, cx));
        // Those the mouse gave it leave the end of the row to be read, and Tab still goes on to what copies it.
        let keyed = self.part_with_keys(window, cx).filter(|_| current);
        let by_mouse = keyed.is_some_and(|part| !focus_visible(&stops.get(part, cx), window, cx));
        let found = self.found_value() == Some(value);
        let holds = tree.holds(value);
        let open = holds && self.open[value];
        let marked = tree.clone();
        let mark = div()
            .debug_selector(move || format!("json-mark {}", marked.known_place(value)))
            .flex_none()
            .size(px(MARK))
            .when(holds, |b| {
                let name = if open { "chevron-down" } else { "chevron-right" };
                b.child(icon(name, MARK, MUTED_FG()))
            });
        let width_now = self.row_width();
        let label = self.label(value);
        // Of each, what the copy buttons are over is for the tooltip to say too.
        let copies = self.copies(value);
        let value_room = self.value_room(value, label.as_deref().unwrap_or_default(), width_now)
            - (copies - ROW_PADDING) / TEXT_SIZE;
        let name_room = (width_now - self.indent(value, width_now) - MARK - GAP - copies) / TEXT_SIZE;
        let name = label.map(|label| {
            let cut = is_cut(&label, self.name_room(value, width_now).min(name_room));
            let color = if tree.number(value).is_some() {
                MUTED_ON_GRAY()
            } else {
                rgb(SKY_300)
            };
            let label = self.shown.name.clone().filter(|_| found).unwrap_or(label);
            let told = tree.clone();
            let named = tree.clone();
            div()
                .id("json-name")
                .debug_selector(move || format!("json-name {}", named.known_place(value)))
                .flex_none()
                .max_w(relative(MOST_NAME))
                .truncate()
                .text_color(color)
                .child(mono_text(label))
                .when(cut, |b| {
                    b.tooltip(self.tip(move || {
                        let number = || told.number(value).map(|number| number.to_string());
                        told.told_name(value).or_else(number).unwrap_or_default().into()
                    }))
                })
        });
        let kind = tree.kind(value);
        let color = match kind {
            Kind::Text => rgb(EMERALD_300),
            Kind::Number => rgb(AMBER_300),
            Kind::Word => rgb(VIOLET_300),
            Kind::Object | Kind::List | Kind::Broken => MUTED_ON_GRAY(),
        };
        let said = (!open).then(|| {
            let said = tree.drawn_value(value);
            let cut = is_cut(&said, value_room);
            let shown = self.shown.value.clone().filter(|_| found);
            let selector = shown.clone();
            let told = tree.clone();
            div()
                .id("json-value")
                .debug_selector(move || format!("json-shown {}", selector.unwrap_or_default()))
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(color)
                .child(mono_text(shown.unwrap_or(said)))
                .when(cut, |b| b.tooltip(self.tip(move || told.told_value(value).into())))
        });
        let row = SharedString::from(format!("json-row-{value}"));
        let known = tree.clone();
        let drawn = tree.clone();
        div()
            .id(("json-row", value))
            .debug_selector(move || format!("json-row {}", known.known(value)))
            .relative()
            .w_full()
            .h(px(ROW_HEIGHT))
            .pl(px(self.indent(value, width_now)))
            .pr(px(ROW_PADDING))
            .flex()
            .items_center()
            .gap(px(GAP))
            .when(found, |b| b.bg(soft(AMBER)))
            .when(holds, |b| b.cursor_pointer())
            .on_click(cx.listener(move |this, _, window, cx| {
                if this.is_still(&drawn) {
                    this.press(value, cx);
                    this.take_keys(ROW, window, cx);
                }
            }))
            .hover_group(row.clone())
            .hover_now(|b| b.bg(HIGHLIGHT()))
            // Before what copies the row, which Tab goes on to.
            .children(
                (stop.as_ref()).map(|stop| stop.holder(BUTTON_KEYS, act(cx, move |this, cx| this.press(value, cx)))),
            )
            .child(mark)
            .children(name)
            .children(
                tree.drawn_count(value)
                    .map(|count| div().flex_none().text_color(MUTED_ON_GRAY()).child(count)),
            )
            .when(kind == Kind::Broken, |b| {
                b.child(
                    div()
                        .flex_none()
                        .text_color(rgb(RED_400))
                        .child(mono_text(i18n::text(BROKEN))),
                )
            })
            .children(said)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_1()
                    .bg(HIGHLIGHT())
                    .when(keyed.is_none(), |b| b.invisible())
                    .when(by_mouse, |b| b.opacity(0.))
                    .group_hover_now(row, |b| b.visible().opacity(1.))
                    // A value that no other holds has no way to it.
                    .when(tree.holders(value).next().is_some(), |b| {
                        b.child(self.render_copy(value, Part::Path, current, cx))
                    })
                    .child(self.render_copy(value, Part::Value, current, cx)),
            )
            .focus_ring(stop.as_ref().map(|stop| &stop.focus))
            .inset()
            .into_any_element()
    }

    fn render_copy(&self, value: usize, part: Part, current: bool, cx: &Context<Self>) -> AnyElement {
        let (id, label) = match part {
            Part::Path => (COPY_PATH, "viewer-json-copy-path"),
            Part::Value => (COPY_VALUE, "viewer-json-copy-value"),
        };
        let copied = self.copied == Some((value, part));
        let tree = self.tree.clone();
        let drawn = tree.clone();
        let button = div()
            .id(id)
            .debug_selector(move || format!("{id} {}", tree.known_place(value)))
            .flex_none()
            .px(px(6.))
            .rounded(px(RADIUS_SM))
            .border_1()
            .border_color(border())
            .bg(SURFACE())
            .font_family(sans())
            .tw_text_xs()
            .text_color(FOREGROUND())
            .cursor_pointer()
            .hover_now(|b| b.border_color(border_hover()))
            .child(SharedString::from(i18n::text(if copied {
                "viewer-json-copied"
            } else {
                label
            })))
            .on_click(cx.listener(move |this, _, window, cx| {
                // Not the row's press too, which opens it.
                cx.stop_propagation();
                if this.is_still(&drawn) {
                    this.current = value;
                    this.copy(value, part, cx);
                    this.take_keys(id, window, cx);
                }
            }));
        if !current {
            return button.into_any_element();
        }
        button
            .keyed(
                &self.place.stops.stop(id, cx),
                act(cx, move |this, cx| this.copy(value, part, cx)),
            )
            .into_any_element()
    }

    /// `label` by the pointer, over the Viewer too when the tree is in it.
    fn tip<F: Fn() -> SharedString + 'static>(
        &self,
        label: F,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static + use<F> {
        let on_viewer = self.place.within.is_none();
        move |window, cx| tooltip::said(label(), on_viewer)(window, cx)
    }
}

/// `f` on the tree, as what a key does.
fn act(
    cx: &Context<JsonPane>,
    f: impl Fn(&mut JsonPane, &mut Context<JsonPane>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let listener = cx.listener(move |pane, _: &(), _, cx| f(pane, cx));
    move |window, cx| listener(&(), window, cx)
}

impl Render for JsonPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The language may have been picked anew in the settings, which open over the file panel.
        self.search
            .update(cx, |input, cx| input.set_placeholder(i18n::text(FIND), cx));
        let row = self.current_row();
        let mut has_keys = self.part_with_keys(window, cx);
        // The row may be another now, one with no way to copy.
        let has_way = row.is_some_and(|row| self.tree.holders(self.rows[row]).next().is_some());
        if has_keys == Some(COPY_PATH) && !has_way {
            window.focus(&self.place.stops.get(ROW, cx), cx);
            has_keys = Some(ROW);
        }
        // Tab brings the keys to the row wherever the tree was scrolled to. The mouse leaves the row it presses there.
        let had_keys = std::mem::replace(&mut self.had_keys, has_keys);
        let by_key = has_keys.is_some_and(|part| focus_visible(&self.place.stops.get(part, cx), window, cx));
        if let Some(row) = row.filter(|_| by_key && has_keys != had_keys) {
            self.reveal(row);
        }
        if let Some(row) = self.showing.take() {
            cx.on_next_frame(window, move |this, _, cx| {
                this.reveal(row);
                cx.notify();
            });
        }
        let rows = cx.processor(|this: &mut Self, rows: Range<usize>, window, cx| {
            let row = this.row_width();
            if this.shown.row != row {
                this.fit_found(row);
            }
            this.render_rows(rows, window, cx)
        });
        // The panel over the conversation keeps the mouse from the window's own.
        watch_pointer(div())
            .debug_selector(|| "json-tree".into())
            .flex_initial()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            // They do nothing here, nor in the conversation by the panel, which would go to another page.
            .on_key_down(|event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if !keystroke.modifiers.modified() && matches!(keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                }
            })
            // The keys stay in the tree, which the file panel would take from it.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, _| {
                    let keyed = this.place.stops.focused_id(window);
                    if keyed.is_some_and(|id| PARTS.contains(&id.as_str())) {
                        window.prevent_default();
                    }
                }),
            )
            .child(self.render_search(cx))
            .child(
                div()
                    .id("json-rows")
                    .flex_initial()
                    .min_h_0()
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .py(px(PADDING))
                    .font_family(MONO)
                    .text_size(px(TEXT_SIZE))
                    .line_height(px(LINE_HEIGHT))
                    .on_key_down(cx.listener(Self::row_key))
                    // In a low window the panel scrolls too: not with the tree, but once that is at its end. The tree
                    // has been moved by this already, past its end where there is less left.
                    .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                        let by = event.delta.pixel_delta(px(LINE_HEIGHT)).y;
                        let before = this.scroll.offset().y - by;
                        let from_end = if by > px(0.) {
                            before > px(-0.5)
                        } else {
                            before < px(0.5) - this.scroll.max_offset().y
                        };
                        if !from_end {
                            cx.stop_propagation();
                        }
                    }))
                    .child(lazy_rows(self.rows.len(), rows).focused_from(move |_, _| row))
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

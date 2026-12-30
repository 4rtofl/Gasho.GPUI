// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The list of a `<select>` of the page: Chromium draws it in a window of its own, which no frame has, so the app draws
//! it as a menu by the `<select>`. While it is open, the mouse and the keys are the menu's and not the page's.

use std::ops::Range;
use std::rc::Rc;

use gasho_gpui::browser::{Request, Select, SelectList};
use gasho_gpui::i18n;
use gpui::{AnyElement, Context, FontWeight, KeyDownEvent, ScrollHandle, SharedString, div, point, prelude::*, px};

use super::super::anchored_list::{AnchoredList, Side};
use super::super::icons::icon;
use super::super::lazy_rows::lazy_rows;
use super::super::theme::*;
use super::Browser;

/// How high each row is, for only those in view to be made.
const ROW: f32 = 32.;
/// The list's widths, at the least and at the most.
const WIDTHS: Range<f32> = 160. ..480.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Row {
    /// The name of the group of the option `usize`, before the first of its options.
    Group(usize),
    Option(usize),
    /// There are more options than the list has.
    More,
}

fn more(list: &SelectList) -> String {
    i18n::text_with("browser-options-cut", [("count", list.options.len().into())])
}

/// The list open.
pub(super) struct Menu {
    id: String,
    tab: String,
    list: Rc<SelectList>,
    rows: Rc<Vec<Row>>,
    width: f32,
    /// The options selected, by their numbers, in their order.
    chosen: Vec<usize>,
    /// The option the keys and the pointer are at.
    at: Option<usize>,
    scroll: ScrollHandle,
}

impl Menu {
    fn new(id: String, tab: String, list: SelectList) -> Self {
        let mut rows = Vec::with_capacity(list.options.len() + 1);
        let mut group = None;
        for (i, option) in list.options.iter().enumerate() {
            if option.group.is_some() && option.group != group {
                rows.push(Row::Group(i));
            }
            group.clone_from(&option.group);
            rows.push(Row::Option(i));
        }
        if list.truncated {
            rows.push(Row::More);
        }
        // About as wide as the longest text: a letter of a script written wide takes twice another's.
        let wide = |text: &str| text.chars().map(|c| if c.is_ascii() { 7.5 } else { 14. }).sum::<f32>();
        let more = list.truncated.then(|| more(&list));
        let longest = (list.options.iter().map(|option| option.label.as_str()))
            .chain(more.as_deref())
            .map(wide)
            .fold(0., f32::max);
        let mut chosen = list.selected.clone();
        chosen.retain(|&i| i < list.options.len());
        chosen.sort_unstable();
        chosen.dedup();
        let at = (chosen.first().copied()).or_else(|| list.options.iter().position(|option| !option.disabled));
        let menu = Self {
            id,
            tab,
            width: (longest + 60.).clamp(WIDTHS.start, WIDTHS.end),
            rows: Rc::new(rows),
            list: Rc::new(list),
            chosen,
            at,
            scroll: ScrollHandle::new(),
        };
        menu.reveal();
        menu
    }

    /// Whether it is the menu of `list`. A row stays in the window until it is drawn again, and what is done to it
    /// meanwhile is no doing in the list that took its list's place.
    fn is_of(&self, list: &Rc<SelectList>) -> bool {
        Rc::ptr_eq(&self.list, list)
    }

    /// The next option that can be picked from the one the keys are at, `down` or up.
    fn step(&self, down: bool) -> Option<usize> {
        let can = |i: &usize| self.list.options.get(*i).is_some_and(|option| !option.disabled);
        match (self.at, down) {
            (None, true) => (0..self.list.options.len()).find(can),
            (Some(at), true) => (at + 1..self.list.options.len()).find(can),
            (None, false) => (0..self.list.options.len()).rev().find(can),
            (Some(at), false) => (0..at).rev().find(can),
        }
    }

    /// Scrolls as little as brings the option the keys are at into view. Before the list is drawn, its height is taken
    /// for the least one it has.
    fn reveal(&self) {
        let Some(row) = (self.at).and_then(|at| self.rows.iter().position(|row| *row == Row::Option(at))) else {
            return;
        };
        let top = row as f32 * ROW;
        let height = f32::from(self.scroll.bounds().size.height).max(ROW * 3.);
        let mut offset = self.scroll.offset();
        let shown = -f32::from(offset.y);
        // The room around the rows.
        let to = if top < shown {
            top
        } else if top + ROW + 12. > shown + height {
            top + ROW + 12. - height
        } else {
            return;
        };
        offset = point(offset.x, px(-to));
        self.scroll.set_offset(offset);
    }
}

impl Browser {
    pub(super) fn select(&mut self, select: Select, cx: &mut Context<Self>) {
        let Some(open) = self.view_mut(&select.view) else {
            return;
        };
        match select.list {
            // While an element is picked, the keys and the mouse are not the list's: it is given up at once.
            Some(_) if open.pick.is_some() => {
                let view = open.id.clone();
                let given_up = Request::SelectChoose {
                    view,
                    tab: select.tab,
                    id: select.id,
                    selected: None,
                };
                self.send(given_up, cx);
                return;
            }
            Some(list) => open.select = Some(Menu::new(select.id, select.tab, list)),
            None => {
                if open.select.take_if(|menu| menu.id == select.id).is_none() {
                    return;
                }
            }
        }
        cx.notify();
    }

    pub(super) fn select_open(&self) -> bool {
        self.open().is_some_and(|open| open.select.is_some())
    }

    /// Closes the list: with what is `chosen` of it, or without, as it was given up.
    fn end_select(&mut self, chosen: bool, cx: &mut Context<Self>) {
        self.answer_select(chosen, cx);
        cx.notify();
    }

    /// [`Self::end_select`] without the panel told to be drawn again: as it is drawn, it cannot be.
    pub(super) fn answer_select(&mut self, chosen: bool, cx: &mut Context<Self>) {
        let Some(open) = self.open_mut() else { return };
        let Some(menu) = open.select.take() else { return };
        // One alone is chosen where no more can be.
        let chosen = chosen && (menu.list.multiple || menu.chosen.len() == 1);
        let view = open.id.clone();
        let choose = Request::SelectChoose {
            view,
            tab: menu.tab,
            id: menu.id,
            selected: chosen.then_some(menu.chosen),
        };
        self.send(choose, cx);
    }

    /// The option `i` is picked: the list closes with it, but where any number can be.
    fn pick_option(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(menu) = self.open_mut().and_then(|open| open.select.as_mut()) else {
            return;
        };
        if menu.list.options.get(i).is_none_or(|option| option.disabled) {
            return;
        }
        menu.at = Some(i);
        if !menu.list.multiple {
            menu.chosen = vec![i];
            self.end_select(true, cx);
            return;
        }
        match menu.chosen.binary_search(&i) {
            Ok(found) => {
                menu.chosen.remove(found);
            }
            Err(place) => menu.chosen.insert(place, i),
        }
        cx.notify();
    }

    /// A key while the list is open.
    pub(super) fn select_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(menu) = self.open_mut().and_then(|open| open.select.as_mut()) else {
            return;
        };
        let to = match event.keystroke.key.as_str() {
            "up" => menu.step(false),
            "down" => menu.step(true),
            "home" => {
                menu.at = None;
                menu.step(true)
            }
            "end" => {
                menu.at = None;
                menu.step(false)
            }
            "space" => {
                if let Some(at) = menu.at {
                    self.pick_option(at, cx);
                }
                return;
            }
            "enter" => {
                match menu.at.filter(|_| !menu.list.multiple) {
                    Some(at) => self.pick_option(at, cx),
                    None => self.end_select(true, cx),
                }
                return;
            }
            "escape" | "tab" => {
                self.end_select(false, cx);
                return;
            }
            _ => return,
        };
        if to.is_some() {
            menu.at = to;
            menu.reveal();
            cx.notify();
        }
    }
}

/// The list by its `<select>`, over the page.
pub(super) fn render(browser: &Browser, cx: &Context<Browser>) -> Option<AnyElement> {
    let menu = browser.open()?.select.as_ref()?;
    let (area, _) = browser.area?;
    let place = browser.space()?.rect_to_window(menu.list.rect);
    let rows = menu.rows.clone();
    let drawn = lazy_rows(
        rows.len(),
        cx.processor(move |browser: &mut Browser, shown: Range<usize>, _, cx| {
            let Some(menu) = browser.open().and_then(|open| open.select.as_ref()) else {
                return Vec::new();
            };
            // It may be another list's by now.
            let shown = shown.start.min(menu.rows.len())..shown.end.min(menu.rows.len());
            menu.rows[shown].iter().map(|row| render_row(menu, *row, cx)).collect()
        }),
    );
    Some(
        div()
            .absolute()
            .left(px(place.x) - area.left())
            .top(px(place.y) - area.top())
            .w(px(place.width))
            .h(px(place.height))
            .child(
                AnchoredList::new(
                    "browser-select",
                    Side::Roomier,
                    menu.width.max(place.width),
                    &menu.scroll,
                    vec![drawn.into_any_element()],
                )
                // The press that closes it is no press in what lies under it.
                .on_mouse_down_out(cx.listener(|browser, _, _, cx| {
                    let multiple = (browser.open())
                        .and_then(|open| open.select.as_ref())
                        .is_some_and(|menu| menu.list.multiple);
                    browser.end_select(multiple, cx);
                    cx.stop_propagation();
                })),
            )
            .into_any_element(),
    )
}

fn render_row(menu: &Menu, row: Row, cx: &Context<Browser>) -> AnyElement {
    let face = || {
        div()
            .w_full()
            .h(px(ROW))
            .px(px(10.))
            .flex()
            .items_center()
            .gap_2()
            .text_size(px(13.5))
            .line_height(px(20.))
    };
    let note = |text: SharedString| {
        face()
            .text_size(px(12.))
            .text_color(MUTED_FG())
            .child(div().min_w_0().truncate().child(text))
            .into_any_element()
    };
    match row {
        Row::Group(i) => note(menu.list.options[i].group.clone().unwrap_or_default().into()),
        Row::More => note(more(&menu.list).into()),
        Row::Option(i) => {
            let option = &menu.list.options[i];
            let picked = menu.chosen.binary_search(&i).is_ok();
            let grouped = option.group.is_some();
            face()
                .id(("browser-option", i))
                .debug_selector(move || format!("browser-option-{i}"))
                .rounded(px(10.))
                .when(grouped, |b| b.pl(px(20.)))
                .font_weight(FontWeight::MEDIUM)
                .when(menu.at == Some(i) && !option.disabled, |b| b.bg(SURFACE_HOVER()))
                .child(div().flex_1().min_w_0().truncate().child(option.label.clone()))
                .when(picked, |b| b.child(icon("check", 16., FOREGROUND())))
                .map(|b| {
                    if option.disabled {
                        return b.opacity(0.4);
                    }
                    let (pointed, pressed) = (menu.list.clone(), menu.list.clone());
                    b.cursor_pointer()
                        .on_mouse_move(cx.listener(move |browser, _, _, cx| {
                            let menu = browser.open_mut().and_then(|open| open.select.as_mut());
                            if let Some(menu) = menu.filter(|menu| menu.is_of(&pointed) && menu.at != Some(i)) {
                                menu.at = Some(i);
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |browser, _, _, cx| {
                            let menu = browser.open().and_then(|open| open.select.as_ref());
                            if menu.is_some_and(|menu| menu.is_of(&pressed)) {
                                browser.pick_option(i, cx);
                            }
                        }))
                })
                .into_any_element()
        }
    }
}

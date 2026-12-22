// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A JSON or a JSONL drawn as a tree, in the Viewer and in the file panel: a row for each value, which opens and closes
//! what holds others as it is pressed, and has, under the pointer, what copies the way to it and the value. What is
//! searched for is brought into view, also from inside what is closed. Only the rows in view are made each frame.

use std::ops::Range;
use std::sync::Arc;

use gpui::{
    AnyElement, ClipboardItem, Context, Entity, Focusable, KeyDownEvent, Render, ScrollHandle, SharedString,
    Subscription, Task, Window, div, point, prelude::*, px, relative,
};

use super::super::anim::{GroupHoverExt, HoverColorsExt};
use super::super::dock_panel::panel_button;
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE};
use super::super::fonts::{mono_text, sans};
use super::super::icons::icon;
use super::super::input::{InputEvent, TextInput};
use super::super::lazy_rows::lazy_rows;
use super::super::markdown_view::COPIED_FOR;
use super::super::scrollbar::ScrollbarsExt;
use super::super::search_bar::search_bar;
use super::super::theme::{
    AMBER, AMBER_300, EMERALD_300, FOREGROUND, MONO, MUTED_FG, RADIUS_SM, RED_400, SKY_300, SURFACE, SURFACE_RAISED,
    TwText, VIOLET_300, border, border_hover, rgb, soft,
};
use super::super::tooltip;
use super::json::{Kind, Tree};

const ROW_HEIGHT: f32 = 24.;
/// Above the first row and under the last.
const PADDING: f32 = 6.;
const INDENT: f32 = 16.;
/// What more values hold is indented no further, to keep room for what it says.
const MAX_INDENT: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Path,
    Value,
}

pub(super) struct JsonPane {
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
    /// What was copied last, said so for a while.
    copied: Option<(usize, Part)>,
    forgetting: Option<Task<()>>,
    scroll: ScrollHandle,
}

impl JsonPane {
    pub(super) fn new(tree: Tree, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(false, "", "名前と値を検索", cx).search());
        let typed = cx.subscribe(&search, |this, _, event, cx| match event {
            InputEvent::Edited => this.look(cx),
            InputEvent::Submit => this.step(1, cx),
            _ => {}
        });
        let open = tree.open_at_first();
        Self {
            rows: tree.rows(&open),
            open,
            tree: Arc::new(tree),
            search,
            _typed: typed,
            looking: None,
            found: None,
            at: 0,
            copied: None,
            forgetting: None,
            scroll: ScrollHandle::new(),
        }
    }

    pub(super) fn search(&self) -> &Entity<TextInput> {
        &self.search
    }

    /// Looks for what is typed, away from the window: a large file takes longer than a frame.
    fn look(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().to_owned();
        if query.is_empty() {
            self.looking = None;
            self.found = None;
            cx.notify();
            return;
        }
        let tree = self.tree.clone();
        let found = cx.background_executor().spawn(async move { tree.find(&query) });
        self.looking = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                this.found = Some(found);
                this.at = 0;
                this.show_found(cx);
            })
            .ok();
        }));
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| search.set_text("", cx));
        self.look(cx);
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
        cx.notify();
        let Some(value) = self.found_value() else {
            return;
        };
        for holder in self.tree.holders(value) {
            self.open[holder] = true;
        }
        self.rows = self.tree.rows(&self.open);
        // In the order of the text, as their places are.
        let Ok(row) = self.rows.binary_search(&value) else {
            return;
        };
        let top = px(PADDING + row as f32 * ROW_HEIGHT);
        let height = self.scroll.bounds().size.height;
        let offset = self.scroll.offset();
        if top + offset.y < px(0.) || top + px(ROW_HEIGHT) + offset.y > height {
            // Under some of what is before it.
            let above = (top - height * 0.3).max(px(0.));
            self.scroll.set_offset(point(offset.x, -above));
        }
    }

    fn toggle(&mut self, value: usize, cx: &mut Context<Self>) {
        self.open[value] = !self.open[value];
        self.rows = self.tree.rows(&self.open);
        cx.notify();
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
                "見つかりません".to_owned()
            } else {
                format!("{} / {}", self.at + 1, found.len())
            };
            let selector = format!("json-found {said}");
            div().debug_selector(move || selector).flex_none().child(said)
        });
        let steps = self.found.as_ref().is_some_and(|found| found.len() > 1);
        let step = |id: &'static str, name: &'static str, label: &'static str, by: isize| {
            panel_button(id, steps)
                .debug_selector(move || id.into())
                .tooltip(tooltip::text(label))
                .child(icon(name, 14., MUTED_FG()))
                .when(steps, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| this.step(by, cx)))
                })
        };
        let on_clear = cx.listener(|this, _: &(), window, cx| {
            this.clear(cx);
            window.focus(&this.search.read(cx).focus_handle(cx), cx);
        });
        div()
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let search = this.search.read(cx);
                if event.keystroke.key == "escape" && !search.is_composing() && !search.text().is_empty() {
                    this.clear(cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .max_w(px(360.))
                    .child(search_bar("json-search", &self.search, on_clear)),
            )
            .children(found)
            .child(step("json-previous", "chevron-up", "前へ", -1))
            .child(step("json-next", "chevron-down", "次へ", 1))
    }

    fn render_rows(&self, rows: Range<usize>, cx: &Context<Self>) -> Vec<AnyElement> {
        rows.filter_map(|row| self.rows.get(row))
            .map(|&value| self.render_row(value, cx))
            .collect()
    }

    fn render_row(&self, value: usize, cx: &Context<Self>) -> AnyElement {
        let tree = &self.tree;
        let holds = tree.holds(value);
        let open = holds && self.open[value];
        let mark = div().flex_none().size(px(14.)).when(holds, |b| {
            let name = if open { "chevron-down" } else { "chevron-right" };
            b.child(icon(name, 14., MUTED_FG()))
        });
        let name = match tree.drawn_name(value) {
            Some(name) => Some((name, rgb(SKY_300))),
            None => tree.number(value).map(|number| (number.to_string(), MUTED_FG())),
        };
        let kind = tree.kind(value);
        let color = match kind {
            Kind::Text => rgb(EMERALD_300),
            Kind::Number => rgb(AMBER_300),
            Kind::Word => rgb(VIOLET_300),
            Kind::Object | Kind::List | Kind::Broken => MUTED_FG(),
        };
        let row = SharedString::from(format!("json-row-{value}"));
        let known = tree.clone();
        div()
            .id(("json-row", value))
            .debug_selector(move || format!("json-row {}", known.known(value)))
            .relative()
            .w_full()
            .h(px(ROW_HEIGHT))
            .pl(px(8. + INDENT * tree.indent(value).min(MAX_INDENT) as f32))
            .pr_3()
            .flex()
            .items_center()
            .gap(px(6.))
            .when(self.found_value() == Some(value), |b| b.bg(soft(AMBER)))
            .when(holds, |b| {
                b.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(value, cx)))
            })
            .hover_group(row.clone())
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            .child(mark)
            .children(name.map(|(name, color)| {
                div()
                    .flex_none()
                    .max_w(relative(0.6))
                    .truncate()
                    .text_color(color)
                    .child(mono_text(name))
            }))
            .children(
                tree.drawn_count(value)
                    .map(|count| div().flex_none().text_color(MUTED_FG()).child(count)),
            )
            .when(kind == Kind::Broken, |b| {
                b.child(
                    div()
                        .flex_none()
                        .text_color(rgb(RED_400))
                        .child(mono_text("JSON として読めません")),
                )
            })
            .when(!open, |b| {
                b.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(color)
                        .child(mono_text(tree.drawn_value(value))),
                )
            })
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
                    .bg(SURFACE_RAISED())
                    .invisible()
                    .group_hover_now(row, |b| b.visible())
                    // A value that no other holds has no way to it.
                    .when(tree.holders(value).next().is_some(), |b| {
                        b.child(self.render_copy(value, Part::Path, cx))
                    })
                    .child(self.render_copy(value, Part::Value, cx)),
            )
            .into_any_element()
    }

    fn render_copy(&self, value: usize, part: Part, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (id, label) = match part {
            Part::Path => ("json-copy-path", "道をコピー"),
            Part::Value => ("json-copy-value", "値をコピー"),
        };
        let copied = self.copied == Some((value, part));
        let tree = self.tree.clone();
        div()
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
            .child(if copied { "コピーしました" } else { label })
            .on_click(cx.listener(move |this, _, _, cx| {
                // Not the row's press too, which opens it.
                cx.stop_propagation();
                this.copy(value, part, cx);
            }))
    }
}

impl Render for JsonPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = cx.processor(|this: &mut Self, rows: Range<usize>, _, cx| this.render_rows(rows, cx));
        div()
            .debug_selector(|| "json-tree".into())
            .flex_initial()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            .child(self.render_search(cx))
            .child(
                div()
                    .id("json-rows")
                    .flex_initial()
                    .min_h_0()
                    .overflow_y_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .py(px(PADDING))
                    .font_family(MONO)
                    .text_size(px(TEXT_SIZE))
                    .line_height(px(LINE_HEIGHT))
                    .child(lazy_rows(self.rows.len(), rows))
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The lists of a plugin's view: rows, tables, and the groups of a sidebar's list. Of a long one
//! only what is in view is made ([`super::long`]).

use std::rc::Rc;

use gasho_gpui::plugin_tree::{Align, Column, Dropped, Part, TextStyle, Tree};
use gpui::{AnyElement, App, Div, FontWeight, MouseButton, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::markdown_view::sideways_only;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::ScrollsAcross as _;
use super::long::{LONG, Long};
use super::{Act, Drawing, NodeId, icon_color, plugin_icon};

/// The room at each side of a table's cell.
const CELL_X: f32 = 8.;
/// How narrow a table's column gets, and how wide by its texts, which go on on the next line past it.
const NARROWEST: f32 = 40.;
const WIDEST: f32 = 280.;

/// How wide `text` is about, `size` high: its longest line.
fn wide(text: &str, size: f32) -> f32 {
    let line = |line: &str| -> f32 { line.chars().map(|c| if c < '\u{1100}' { 0.56 } else { 1. }).sum() };
    text.split('\n').map(line).fold(0., f32::max) * size
}

/// How wide the node `id` of a table is about, its text `scale` times the standard size ([`Drawing::scale`]), to share the
/// table's room among its columns by.
fn extent(tree: &Tree, id: NodeId, scale: f32) -> f32 {
    let all = |ids: &[NodeId]| ids.iter().map(|&id| extent(tree, id, scale)).collect::<Vec<_>>();
    let read = |text: &str, size: f32| wide(text, size * scale);
    match &tree.nodes[id].part {
        Part::Text { text, style, .. } => read(
            text,
            match style {
                TextStyle::Small => 12.,
                TextStyle::Heading => 16.,
                _ => 14.,
            },
        ),
        Part::Markdown { text, .. } | Part::Code { text, .. } => read(text, 14.),
        Part::Badge { label, icon, .. } => read(label, 11.) + 12. + if icon.is_some() { 16. } else { 0. },
        Part::Button { label, icon, .. } => wide(label, 14.) + 22. + if icon.is_some() { 20. } else { 0. },
        Part::Menu { label, .. } => wide(label, 14.) + 42.,
        Part::Link { label, .. } => read(label, 14.),
        Part::Checkbox { label, .. } => wide(label, 14.) + 44.,
        Part::Time { .. } => 72. * scale,
        Part::Icon(_) => 16.,
        Part::Image { max_width, .. } => max_width.map_or(WIDEST, |width| width as f32),
        Part::Stack {
            row: true, children, ..
        } => all(children).into_iter().map(|width| width + 8.).sum(),
        part => all(&part.children()).into_iter().fold(NARROWEST, f32::max),
    }
}

/// How wide the columns of a table are at least, its text `scale` times the standard size: as their widest cell, within
/// limits. What is over is shared among them.
fn widths(tree: &Tree, columns: &[Column], rows: &[Vec<NodeId>], scale: f32) -> Vec<f32> {
    let mut widest: Vec<f32> = (columns.iter())
        .map(|column| wide(&column.label, 12. * scale))
        .collect();
    for row in rows {
        for (width, &cell) in widest.iter_mut().zip(row) {
            *width = width.max(extent(tree, cell, scale));
        }
    }
    (widest.into_iter())
        .map(|width| (width.ceil() + 2. * CELL_X).clamp(NARROWEST, WIDEST))
        .collect()
}

/// A cell of a column `width` wide at least.
fn cell(width: f32, numeric: bool) -> Div {
    div()
        .flex_grow(1.)
        .flex_shrink_0()
        .flex_basis(px(width))
        .w(px(width))
        .min_w(px(width))
        .px(px(CELL_X))
        .py(px(6.))
        .when(numeric, |cell| cell.flex().justify_end())
}

fn table_row(drawing: &Rc<Drawing>, cells: &[NodeId], columns: &[Column], widths: &[f32], cx: &App) -> AnyElement {
    div()
        .w_full()
        .flex()
        .map(|row| {
            if drawing.tree.revision >= 2 {
                row.items_center()
            } else {
                row.items_start()
            }
        })
        .border_b_1()
        .border_color(border_60())
        .children((columns.iter().zip(widths).enumerate()).map(|(i, (column, &width))| {
            cell(width, column.numeric).children(cells.get(i).map(|&id| drawing.node(id, cx)))
        }))
        .into_any_element()
}

impl Drawing {
    pub(super) fn list_part(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        match part {
            Part::Rows(children) => self.column(id, children, 0., Align::Stretch, cx),
            Part::Row { .. } => self.row(id, part, cx),
            Part::Table { columns, rows } => self.table(id, columns, rows, cx),
            Part::Board { columns, on_move } => self.board(id, columns, on_move.is_some(), cx),
            // Its 「＋」 is for the sidebar's lists alone.
            Part::Group {
                title,
                subtitle,
                tooltip: says,
                icon: named,
                children,
                on_drop,
                ..
            } => {
                let open = self.state.is_open(&self.tree, id);
                let named_by = format!("plugin-group-{}", self.tree.state_key(id));
                let heading = div()
                    .id(self.id("group", id))
                    .debug_selector(move || named_by)
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(4.))
                    .cursor_pointer()
                    .tw_text_xs_by(self.scale)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(MUTED_FG())
                    .hover_now(|s| s.text_color(FOREGROUND()))
                    .child(icon(
                        if open { "chevron-down" } else { "chevron-right" },
                        14.,
                        MUTED_FG(),
                    ))
                    .children(
                        (named.as_ref())
                            .and_then(|named| plugin_icon(self.icon_name(&named.name), 14., icon_color(named.tone))),
                    )
                    .child(div().min_w_0().truncate().child(title.clone()))
                    .children(subtitle.clone().map(|subtitle| {
                        div()
                            .min_w_0()
                            .flex_shrink(2.)
                            .truncate()
                            .font_weight(FontWeight::NORMAL)
                            .text_color(SUBTLE_FG())
                            .child(subtitle)
                    }))
                    .when_some(says.clone(), |heading, says| heading.tooltip(tooltip::text(says)));
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .child(self.changes(heading, ("group", id), move || Act::Toggle(id), cx))
                    .when(open, |b| b.child(self.column(id, children, 0., Align::Stretch, cx)))
                    .when(on_drop.is_some() && !self.waits(id), |b| {
                        let act = self.act.clone();
                        b.rounded(px(RADIUS_LG))
                            .drag_over::<Dropped>(|over, _, _, _| over.bg(SURFACE_RAISED()))
                            .on_drop::<Dropped>(move |dropped: &Dropped, _, cx| {
                                act(Act::Drop(id, dropped.clone()), cx);
                            })
                    })
                    .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    fn row(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Row {
            icon: named,
            title,
            wrap,
            subtitle,
            meta,
            trailing,
            children,
            press,
            menu,
            selected,
            tooltip: says,
        } = part
        else {
            return div().into_any_element();
        };
        let opens = menu.filter(|&menu| self.is_usable(menu));
        let does = press.as_ref().filter(|press| menu.is_none() && press.does());
        let pressed = opens.is_some() || does.is_some();
        let on = *selected || press.as_ref().is_some_and(|press| self.leads_here(press, cx));
        let line = |line: Div| if *wrap { line } else { line.truncate() };
        let words = div()
            .id(self.id("words", id))
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                line(div().tw_text_sm_by(self.scale).text_color(if on {
                    selected_fg(FOREGROUND())
                } else {
                    FOREGROUND()
                }))
                .child(title.clone()),
            )
            .children(
                (subtitle.clone())
                    .map(|subtitle| line(div().tw_text_xs_by(self.scale).text_color(MUTED_ON_GRAY())).child(subtitle)),
            )
            .when_some(says.clone(), |words, says| words.tooltip(tooltip::text(says)));
        let in_line = || div().min_w_0().flex().items_center().gap(px(8.));
        let padded = |head: Div| head.px(px(8.)).py(px(6.));
        let named_words = in_line()
            .children(named.as_ref().and_then(|icon| self.tone_icon(id, icon, 16.)))
            .child(words);
        let end = (!trailing.is_empty()).then(|| {
            // A button in the row is pressed alone, and not the row with it.
            self.at_the_end(trailing, cx).when(pressed, |end| {
                end.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
        });
        let head = if self.tree.revision >= 2 {
            // The room over and under the title is not that of what is at its right, which leaves the row as high.
            (in_line().w_full().child(padded(named_words).flex_1())).children(end.map(|end| end.pr(px(8.))))
        } else {
            padded(in_line()).w_full().child(named_words.flex_1()).children(end)
        };
        // What is under the title starts where that does.
        let left = px(if named.is_some() { 32. } else { 8. });
        let under = |ids: &[NodeId]| {
            (!ids.is_empty()).then(|| {
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .gap(px(6.))
                    .pl(left)
                    .pr(px(8.))
                    .pb(px(6.))
                    .children(self.children(ids, cx))
            })
        };
        let row = div()
            .id(self.id("row", id))
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_LG))
            .when(on, |row| row.bg(selected_bg(SURFACE_RAISED())))
            .child(head)
            .children(under(meta).map(|meta| meta.flex_wrap().items_center()))
            .children(under(children).map(|children| children.flex_col()))
            .when(pressed && !self.waits(id), |row| row.cursor_pointer())
            .hover_now(move |s| {
                if pressed {
                    // Rows can also sit on a raised bubble or inside a selected row.
                    s.bg(if on {
                        selected_bg(SURFACE_HOVER())
                    } else {
                        SURFACE_HOVER()
                    })
                } else {
                    s
                }
            });
        match (opens, does) {
            (Some(menu), _) => self.opened_by(row, ("row", id), menu, cx),
            (None, Some(press)) => self.pressing(row, ("row", id), press, cx),
            (None, None) => row.into_any_element(),
        }
    }

    fn table(self: &Rc<Self>, id: NodeId, columns: &[Column], rows: &[Vec<NodeId>], cx: &App) -> AnyElement {
        let key = self.tree.state_key(id);
        let widths = self
            .kept
            .widths_of(key, || widths(&self.tree, columns, rows, self.scale));
        let scroll = self.kept.scroll_of(key, 0);
        let heads = (columns.iter().zip(widths.iter()))
            .map(|(column, &width)| cell(width, column.numeric).child(column.label.clone()));
        let table = div()
            .min_w(px(widths.iter().sum()))
            .w_full()
            .flex()
            .flex_col()
            .tw_text_sm_by(self.scale)
            .child(
                div()
                    .w_full()
                    .flex()
                    .border_b_1()
                    .border_color(border())
                    .tw_text_xs_by(self.scale)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(MUTED_FG())
                    .children(heads),
            );
        let table = if rows.len() <= LONG {
            table.children(rows.iter().map(|row| table_row(self, row, columns, &widths, cx)))
        } else {
            // Each kept by its first cell: one with none draws nothing.
            let firsts: Rc<[NodeId]> = rows.iter().filter_map(|row| row.first().copied()).collect();
            let at: Rc<[usize]> = (rows.iter().enumerate())
                .filter(|(_, row)| !row.is_empty())
                .map(|(i, _)| i)
                .collect();
            table.child(Long::new(self, id, firsts, 0., move |drawing, i, cx| {
                match &drawing.tree.nodes[id].part {
                    Part::Table { columns, rows } => table_row(drawing, &rows[at[i]], columns, &widths, cx),
                    _ => div().into_any_element(),
                }
            }))
        };
        div()
            .id(self.id("table", id))
            .min_w_0()
            .w_full()
            .scroll_across()
            .track_scroll(&scroll)
            .map(sideways_only)
            .child(table)
            .scrollbars()
            .handle(&scroll)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn a_table_s_columns_are_as_wide_as_what_is_in_them_within_limits() {
        let text = |text: &str| -> Value {
            json!({"key": null, "part": {"tag": "text", "val": {"text": text, "style": "normal", "tone": "neutral",
                "maxLines": null, "selectable": false}}})
        };
        let tree = Tree::from_json(&json!({"nodes": [
            text("1"), text("短い名前"), text(&"長い説明".repeat(40)),
            {"key": null, "part": {"tag": "table", "val": {"columns": [{"label": "#", "numeric": true},
                {"label": "名前", "numeric": false}, {"label": "説明", "numeric": false}], "rows": [[0, 1, 2]]}}},
        ]}))
        .unwrap();
        let Part::Table { columns, rows } = &tree.nodes[3].part else {
            panic!("a table");
        };
        for (scale, name) in [(1., 14.), (20. / 14., 20.)] {
            assert_eq!(
                widths(&tree, columns, rows, scale),
                [NARROWEST, 4. * name + 2. * CELL_X, WIDEST]
            );
        }
    }
}

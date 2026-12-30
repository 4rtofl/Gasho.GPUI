// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A long column of a plugin's view (the comments of a pull request, 3,000 rows): only what is in view of it, and a
//! little around that, is made each frame. Unlike [`lazy_rows`](super::super::lazy_rows), each of its rows is as high as
//! it comes out; one not made yet is taken to be as high as those made first, and what is in view stays where it is as
//! one above it turns out higher or lower.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gasho_gpui::plugin_tree::{NodeId, Part};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    Style, Window, point, px, relative, size,
};

use super::Drawing;

/// A column of more than these is made as it comes into view.
pub(super) const LONG: usize = 40;
/// How far around what is in view rows are made.
const AROUND: f32 = 200.;
/// How high a row is taken to be before any was made.
const GUESS: f32 = 44.;

/// How high the rows of a column came out, by their node.
#[derive(Default)]
pub(in crate::ui) struct Heights {
    of: HashMap<String, Pixels>,
    guess: Option<Pixels>,
}

impl Heights {
    /// Of how many rows it is.
    pub(super) fn count(&self) -> usize {
        self.of.len()
    }

    /// Only the rows that are `there` are kept.
    pub(super) fn retain(&mut self, there: impl Fn(&str) -> bool) {
        self.of.retain(|row, _| there(row));
    }
}

type MakeRow = dyn Fn(&Rc<Drawing>, usize, &App) -> AnyElement;

pub(super) struct Long {
    drawing: Rc<Drawing>,
    /// The node whose column it is.
    holder: NodeId,
    /// A node of each row, by which its height is kept.
    rows: Rc<[NodeId]>,
    gap: Pixels,
    make: Box<MakeRow>,
    heights: Rc<RefCell<Heights>>,
}

impl Long {
    pub(super) fn new(
        drawing: &Rc<Drawing>,
        holder: NodeId,
        rows: Rc<[NodeId]>,
        gap: f32,
        make: impl Fn(&Rc<Drawing>, usize, &App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            drawing: drawing.clone(),
            holder,
            rows,
            gap: px(gap),
            make: Box::new(make),
            heights: drawing.kept.heights_of(drawing.tree.state_key(holder)),
        }
    }

    /// How high each row is, as far as it is known.
    fn known(&self) -> Vec<Pixels> {
        let heights = self.heights.borrow();
        let guess = heights.guess.unwrap_or(px(GUESS));
        let of = |&row: &NodeId| heights.of.get(self.drawing.tree.state_key(row)).copied();
        self.rows.iter().map(|row| of(row).unwrap_or(guess)).collect()
    }

    fn total(&self, heights: &[Pixels]) -> Pixels {
        let gaps = self.gap * heights.len().saturating_sub(1) as f32;
        heights.iter().fold(gaps, |all, &height| all + height)
    }

    /// The row the control with the focus is in.
    fn focused(&self) -> Option<usize> {
        let tree = &self.drawing.tree;
        let child = tree.child_with(self.holder, self.drawing.focused?)?;
        match &tree.nodes[self.holder].part {
            // A row of a table is kept by its first cell.
            Part::Table { rows, .. } => (rows.iter())
                .filter(|cells| !cells.is_empty())
                .position(|cells| cells.contains(&child)),
            _ => self.rows.iter().position(|&row| row == child),
        }
    }
}

/// The row at the top of what is in view (from `top` down), the start of which stays where it is: the one that reaches
/// over that top, which may have been pressed in, or, where how high it is is only guessed, the first that starts in
/// view. `rows`: where each starts, how high it is, and whether that is known.
fn anchor(rows: impl Iterator<Item = (Pixels, Pixels, bool)>, top: Pixels) -> usize {
    let mut last = 0;
    for (row, (at, height, known)) in rows.enumerate() {
        if at >= top || (known && at + height > top) {
            return row;
        }
        last = row;
    }
    last
}

impl Element for Long {
    type RequestLayoutState = Vec<Pixels>;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<Pixels>) {
        let known = self.known();
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.width = relative(1.).into();
        style.size.height = self.total(&known).into();
        (window.request_layout(style, [], cx), known)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        known: &mut Vec<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let count = known.len();
        if count == 0 {
            return Vec::new();
        }
        let mut tops = Vec::with_capacity(count);
        let mut at = px(0.);
        for &height in known.iter() {
            tops.push(at);
            at += height + self.gap;
        }
        let view = window.content_mask().bounds;
        let (top, bottom) = (view.top() - bounds.top(), view.bottom() - bounds.top());
        let space = size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MaxContent);
        let mut made: Vec<(usize, Pixels, AnyElement)> = Vec::new();
        let (drawing, make) = (&self.drawing, &self.make);
        let mut heights = known.clone();
        let mut lay = |row: usize, window: &mut Window, cx: &mut App| {
            #[cfg(test)]
            drawing.kept.made.set(drawing.kept.made.get() + 1);
            let mut element = make(drawing, row, cx);
            let height = element.layout_as_root(space, window, cx).height;
            heights[row] = height;
            (element, height)
        };
        let first = {
            let kept = self.heights.borrow();
            let is_known = |row: usize| kept.of.contains_key(drawing.tree.state_key(self.rows[row]));
            anchor((0..count).map(|row| (tops[row], known[row], is_known(row))), top)
        };
        let mut after = tops[first];
        let mut end = first;
        while end < count && after < bottom + px(AROUND) {
            let (element, height) = lay(end, window, cx);
            made.push((end, after, element));
            after += height + self.gap;
            end += 1;
        }
        let mut before = tops[first];
        let mut start = first;
        while start > 0 && before > top - px(AROUND) {
            start -= 1;
            let (element, height) = lay(start, window, cx);
            before -= height + self.gap;
            made.push((start, before, element));
        }
        // Tab comes to the first and the last from around the column, and goes on from the one with the focus.
        let around = self.focused().map(|row| row.saturating_sub(1)..(row + 2).min(count));
        let mut reached: HashSet<usize> = [0, count - 1].into_iter().chain(around.into_iter().flatten()).collect();
        reached.retain(|row| !(start..end).contains(row));
        for row in reached {
            let (element, height) = lay(row, window, cx);
            let shift = if row < start {
                before - tops[start] - height + known[row]
            } else {
                after - tops.get(end).copied().unwrap_or(after)
            };
            made.push((row, tops[row] + shift, element));
        }
        made.sort_by_key(|(row, ..)| *row);

        {
            let mut kept = self.heights.borrow_mut();
            for (row, ..) in &made {
                let key = self.drawing.tree.state_key(self.rows[*row]);
                kept.of.insert(key.to_owned(), heights[*row]);
            }
            if kept.guess.is_none() && !made.is_empty() {
                let all = made.iter().fold(px(0.), |all, (row, ..)| all + heights[*row]);
                kept.guess = Some(all / made.len() as f32);
            }
        }
        let now = self.known();
        // By how much the row that stays where it is is lower now: scrolled as much further, it does.
        let above = |heights: &[Pixels]| heights[..first].iter().fold(px(0.), |all, &height| all + height);
        let moved = above(&now) - above(known);
        if moved != px(0.) || self.total(&now) != self.total(known) {
            let scroll = (drawing.kept.scrolls_around(&drawing.tree, self.holder).into_iter()).next();
            let view = window.current_view();
            window.defer(cx, move |_, cx| {
                if let Some(scroll) = scroll.filter(|_| moved != px(0.)) {
                    let offset = scroll.offset();
                    scroll.set_offset(point(offset.x, (offset.y - moved).min(px(0.))));
                }
                cx.notify(view);
            });
        }
        (made.into_iter())
            .map(|(_, top, mut element)| {
                element.prepaint_at(point(bounds.left(), bounds.top() + top), window, cx);
                element
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<Pixels>,
        rows: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in rows {
            row.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gasho_gpui::plugin_tree::Tree;
    use serde_json::json;

    use super::super::Kept;
    use super::*;

    #[test]
    fn the_first_row_that_starts_in_view_stays_where_it_is() {
        let rows = |known: bool| [0., 50., 100.].map(|at| (px(at), px(50.), known)).into_iter();
        assert_eq!(anchor(rows(false), px(-20.)), 0);
        assert_eq!(anchor(rows(false), px(10.)), 1);
        assert_eq!(anchor(rows(false), px(50.)), 1);
        assert_eq!(anchor(rows(false), px(400.)), 2);
    }

    /// 4rtofl/Gasho.GPUI#840: what is pressed in a row that starts over the view opens under the press.
    #[test]
    fn a_row_measured_that_reaches_over_the_top_of_the_view_stays_where_it_is() {
        let rows = |known: bool| [0., 50., 100.].map(|at| (px(at), px(50.), known)).into_iter();
        assert_eq!(anchor(rows(true), px(10.)), 0);
        assert_eq!(anchor(rows(true), px(99.)), 1);
        assert_eq!(anchor(rows(true), px(100.)), 2, "the one before it ends there");
    }

    /// 4rtofl/Gasho.GPUI#851 (11): the heights of the rows of a column that is gone are there as it comes back, until there
    /// are too many of them.
    #[test]
    fn the_heights_of_a_column_gone_stay_until_there_are_many() {
        let tree = |key: &str| {
            let val = json!({"direction": "column", "gap": "none", "align": "stretch", "spread": false,
                "children": []});
            Tree::read(
                &json!({"nodes": [{"key": key, "part": {"tag": "stack", "val": val}}], "fill": false}),
                2,
            )
            .unwrap()
        };
        let (list, detail) = (tree("list"), tree("detail"));
        let kept = Kept::default();
        let count = || kept.heights_of(list.state_key(0)).borrow().of.len();
        let came_out = |rows: std::ops::Range<usize>| {
            let heights = kept.heights_of(list.state_key(0));
            (heights.borrow_mut().of).extend(rows.map(|row| (format!("r{row}"), px(54.))));
        };
        came_out(0..100);
        kept.follow(&detail);
        assert_eq!(count(), 100);
        came_out(100..20_001);
        kept.follow(&detail);
        assert_eq!(count(), 0);
    }
}

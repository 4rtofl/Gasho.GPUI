//! Rows of one height inside a box that scrolls with what is above and below them, as the files and the Git graph of
//! the panel show them: only the rows in view are made each frame.
//!
//! Not `gpui::uniform_list`: it picks the rows in view within its own height, so it must scroll by itself, and the
//! panel would then scroll its rows apart from the header above them, unlike gasho-web.

use std::ops::Range;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Size, Style, Window, point, px, relative, size,
};

/// `count` rows, each made by `rows` while it is in view. They are as high as the first row, and as wide as the box.
pub(super) fn lazy_rows(
    count: usize,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
) -> LazyRows {
    LazyRows {
        count,
        rows: Box::new(rows),
        widest: None,
    }
}

type MakeRows = dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement>;
type Widest = dyn Fn(&mut Window, &mut App) -> usize;

pub(super) struct LazyRows {
    count: usize,
    rows: Box<MakeRows>,
    widest: Option<Box<Widest>>,
}

impl LazyRows {
    /// The rows are as wide as the row `widest` gives when it is wider than the box, for a box that scrolls sideways.
    pub(super) fn width_from(mut self, widest: impl Fn(&mut Window, &mut App) -> usize + 'static) -> Self {
        self.widest = Some(Box::new(widest));
        self
    }

    fn measure(&self, row: usize, window: &mut Window, cx: &mut App) -> Size<Pixels> {
        let Some(mut row) = (self.rows)(row..row + 1, window, cx).pop() else {
            return Size::default();
        };
        row.layout_as_root(size(AvailableSpace::MinContent, AvailableSpace::MinContent), window, cx)
    }
}

/// The rows from `top` to `bottom` (from the top of the first row) of rows `height` high, `count` in all.
fn rows_between(top: Pixels, bottom: Pixels, height: Pixels, count: usize) -> Range<usize> {
    if height <= px(0.) || bottom <= top {
        return 0..0;
    }
    let first = (top.max(px(0.)) / height).floor() as usize;
    let end = ((bottom / height).ceil() as usize).min(count);
    first.min(end)..end
}

impl IntoElement for LazyRows {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for LazyRows {
    /// How high a row is.
    type RequestLayoutState = Pixels;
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
    ) -> (LayoutId, Pixels) {
        let height = if self.count == 0 {
            px(0.)
        } else {
            self.measure(0, window, cx).height
        };
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.height = (height * self.count as f32).into();
        style.min_size.width = relative(1.).into();
        style.size.width = match &self.widest {
            Some(widest) if self.count > 0 => {
                let row = widest(window, cx).min(self.count - 1);
                self.measure(row, window, cx).width.into()
            }
            _ => relative(1.).into(),
        };
        (window.request_layout(style, [], cx), height)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        height: &mut Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let view = window.content_mask().bounds;
        let shown = rows_between(
            view.top() - bounds.top(),
            view.bottom() - bounds.top(),
            *height,
            self.count,
        );
        let first = shown.start;
        let mut rows = (self.rows)(shown, window, cx);
        let space = size(
            AvailableSpace::Definite(bounds.size.width),
            AvailableSpace::Definite(*height),
        );
        for (i, row) in rows.iter_mut().enumerate() {
            row.layout_as_root(space, window, cx);
            row.prepaint_at(
                point(bounds.left(), bounds.top() + *height * (first + i) as f32),
                window,
                cx,
            );
        }
        rows
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Pixels,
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
    use super::*;

    #[test]
    fn only_the_rows_in_view_are_made() {
        // Rows 20 high, the box's top scrolled 50 above the view, which is 100 high.
        assert_eq!(rows_between(px(50.), px(150.), px(20.), 1000), 2..8);
        // A row partly in view at either end is made.
        assert_eq!(rows_between(px(55.), px(145.), px(20.), 1000), 2..8);
        // The box's top below the view's top: from the first row.
        assert_eq!(rows_between(px(-30.), px(70.), px(20.), 1000), 0..4);
        // The last rows in view, the view going on past them.
        assert_eq!(rows_between(px(150.), px(400.), px(20.), 10), 7..10);
    }

    #[test]
    fn no_row_is_made_out_of_view() {
        // The box is below the view, or above it.
        assert_eq!(rows_between(px(-200.), px(-100.), px(20.), 10), 0..0);
        assert_eq!(rows_between(px(300.), px(400.), px(20.), 10), 10..10);
        assert_eq!(rows_between(px(0.), px(100.), px(20.), 0), 0..0);
    }
}

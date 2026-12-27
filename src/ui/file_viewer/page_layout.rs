// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the pages of a file are in the Viewer, one under another, each in the middle, or one slide alone; which of them
//! is the one being read; and which parts of them are to be drawn. In the window's pixels, from the top left corner of
//! all the pages.

use super::pages::{MAX_SIDE, PageSize, Part};

/// The space between the pages, and around them.
const GAP: f32 = 12.;
/// How many pixels a point takes at 100 %.
const POINT: f32 = 96. / 72.;
/// The steps of 「拡大」 and 「縮小」.
const ZOOMS: [f32; 17] = [
    0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 2.5, 3., 4., 5.,
];
pub(super) const MIN_ZOOM: f32 = ZOOMS[0];
pub(super) const MAX_ZOOM: f32 = ZOOMS[ZOOMS.len() - 1];

/// The step above `zoom`, or under it.
pub(super) fn next_zoom(zoom: f32, larger: bool) -> f32 {
    // What is shown as a step is on it.
    if larger {
        ZOOMS.into_iter().find(|step| *step > zoom + 0.005).unwrap_or(MAX_ZOOM)
    } else {
        ZOOMS
            .into_iter()
            .rev()
            .find(|step| *step < zoom - 0.005)
            .unwrap_or(MIN_ZOOM)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Spot {
    pub(super) x: f32,
    pub(super) y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rect {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Rect {
    /// What of it is in `other`.
    pub(super) fn within(self, other: Self) -> Self {
        let side = |start: f32, long: f32, from: f32, room: f32| {
            let first = start.clamp(from, from + room);
            (first, (start + long).clamp(first, from + room) - first)
        };
        let (x, width) = side(self.x, self.width, other.x, other.width);
        let (y, height) = side(self.y, self.height, other.y, other.height);
        Self { x, y, width, height }
    }
}

/// How far what is `long` from `start` is from the box that has `room` from `from`, in such boxes: 0 in it.
fn away(start: f32, long: f32, from: f32, room: f32) -> f32 {
    (from - (start + long)).max(start - (from + room)).max(0.) / room
}

/// The pages of a file, by their size.
pub(super) struct Sheets {
    sizes: Vec<PageSize>,
    /// How high the pages above each are together, in points.
    above: Vec<f64>,
    widest: f32,
    highest: f32,
    /// The slide shown, of slides, which are shown one at a time.
    alone: Option<usize>,
}

impl Sheets {
    pub(super) fn new(sizes: Vec<PageSize>) -> Self {
        let above = sizes
            .iter()
            .scan(0., |above, size| {
                let top = *above;
                *above += f64::from(size.height);
                Some(top)
            })
            .collect();
        let widest = sizes.iter().map(|size| size.width).fold(1., f32::max);
        let highest = sizes.iter().map(|size| size.height).fold(1., f32::max);
        Self {
            sizes,
            above,
            widest,
            highest,
            alone: None,
        }
    }

    /// The first of slides.
    pub(super) fn slides(sizes: Vec<PageSize>) -> Self {
        Self {
            alone: Some(0),
            ..Self::new(sizes)
        }
    }

    pub(super) fn are_slides(&self) -> bool {
        self.alone.is_some()
    }

    /// Shows the slide `by` after the one shown, or before it, as far as the first and the last: whether that is another.
    pub(super) fn step(&mut self, by: isize) -> bool {
        let last = self.sizes.len() - 1;
        let Some(shown) = &mut self.alone else {
            return false;
        };
        let to = shown.saturating_add_signed(by).min(last);
        std::mem::replace(shown, to) != to
    }

    pub(super) fn count(&self) -> usize {
        self.sizes.len()
    }

    /// The zoom at which the widest page is as wide as a view `width` wide leaves it.
    pub(super) fn zoom_to_width(&self, width: f32) -> f32 {
        (width - 2. * GAP) / (self.widest * POINT)
    }

    /// The zoom at which a whole slide is as large as a view of `width` and `height` leaves it.
    pub(super) fn zoom_to_whole(&self, width: f32, height: f32) -> f32 {
        self.zoom_to_width(width)
            .min((height - 2. * GAP) / (self.highest * POINT))
    }
}

/// The pages at `zoom` in a box of `width` and `height`.
#[derive(Clone, Copy)]
pub(super) struct Layout<'a> {
    pub(super) sheets: &'a Sheets,
    pub(super) zoom: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Layout<'_> {
    /// How many pixels a point takes.
    fn point(&self) -> f32 {
        self.zoom * POINT
    }

    /// How wide and high all the pages are together, or the slide shown: no less than the box.
    pub(super) fn content(&self) -> (f32, f32) {
        let last = self.page(self.sheets.alone.unwrap_or(self.sheets.count() - 1));
        (
            self.width.max(self.sheets.widest * self.point() + 2. * GAP),
            self.height.max(last.y + last.height + GAP),
        )
    }

    /// Where `page` is. A slide is in the middle of the box, whichever is shown.
    pub(super) fn page(&self, page: usize) -> Rect {
        let size = self.sheets.sizes[page];
        let (width, height) = (size.width * self.point(), size.height * self.point());
        let across = self.width.max(self.sheets.widest * self.point() + 2. * GAP);
        let y = if self.sheets.are_slides() {
            ((self.height - height) / 2.).max(GAP)
        } else {
            (self.sheets.above[page] * f64::from(self.point())) as f32 + GAP * (page + 1) as f32
        };
        Rect {
            x: (across - width) / 2.,
            y,
            width,
            height,
        }
    }

    /// The page `y` is on, or right above; the first above it, and the last under all of them. Of slides, the one shown.
    fn page_at(&self, y: f32) -> usize {
        if let Some(shown) = self.sheets.alone {
            return shown;
        }
        let (mut from, mut to) = (0, self.sheets.count());
        while to - from > 1 {
            let middle = usize::midpoint(from, to);
            if self.page(middle).y <= y {
                from = middle;
            } else {
                to = middle;
            }
        }
        from
    }

    /// The page being read, scrolled `down`: the one under a line that goes from the top of the box, at the first page,
    /// to its bottom, at the last. So each page has its turn, also the last ones where many fit in the box.
    pub(super) fn current(&self, down: f32) -> usize {
        let most = self.content().1 - self.height;
        let along = if most > 0. { (down / most).clamp(0., 1.) } else { 0. };
        self.page_at(down + self.height * along)
    }

    /// Scrolled by `scrolled` in `before`, how far to scroll here for what was at `at` in the box to stay there.
    pub(super) fn scrolled_from(&self, before: &Self, scrolled: Spot, at: Spot) -> Spot {
        let grown = self.point() / before.point();
        let y = scrolled.y + at.y;
        let page = before.page_at(y);
        let (was, is) = (before.page(page), self.page(page));
        // The space between the pages does not grow with them.
        let down = y - was.y;
        let on_page = down.clamp(0., was.height);
        let y = is.y + on_page * grown + (down - on_page);
        let from_middle = scrolled.x + at.x - before.content().0 / 2.;
        let x = self.content().0 / 2. + from_middle * grown;
        self.held(Spot {
            x: x - at.x,
            y: y - at.y,
        })
    }

    /// `scrolled`, but no further than the pages go.
    pub(super) fn held(&self, scrolled: Spot) -> Spot {
        let (across, high) = self.content();
        Spot {
            x: scrolled.x.clamp(0., across - self.width),
            y: scrolled.y.clamp(0., high - self.height),
        }
    }

    /// The pages in the box scrolled by `scrolled`, and within `margin` of its height above and below it.
    pub(super) fn pages(&self, scrolled: f32, margin: f32) -> std::ops::RangeInclusive<usize> {
        let margin = self.height * margin;
        self.page_at(scrolled - margin)..=self.page_at(scrolled + self.height + margin)
    }

    /// How many of the screen's pixels a point takes, where the window's take `device` of them.
    pub(super) fn scale(&self, device: f32) -> f32 {
        self.point() * device
    }

    /// Where `part` is on its page: one drawn for another zoom too.
    pub(super) fn on_page(&self, part: &Part) -> Rect {
        let grown = self.point() / part.scale;
        Rect {
            x: part.x as f32 * grown,
            y: part.y as f32 * grown,
            width: part.width as f32 * grown,
            height: part.height as f32 * grown,
        }
    }

    /// What of `page` is in the box scrolled by `scrolled`, from the page's top left corner.
    pub(super) fn seen(&self, page: usize, scrolled: Spot) -> Rect {
        let sheet = self.page(page);
        let in_box = Rect {
            x: scrolled.x - sheet.x,
            y: scrolled.y - sheet.y,
            width: self.width,
            height: self.height,
        };
        in_box.within(Rect { x: 0., y: 0., ..sheet })
    }

    /// Whether `over` shows all that `part` does of their page, but for what two zooms round otherwise.
    fn covers(&self, over: &Part, part: &Part) -> bool {
        let edges = |part: &Part| {
            let (page, on_page) = (self.page(part.page), self.on_page(part));
            let (right, bottom) = (on_page.x + on_page.width, on_page.y + on_page.height);
            [-on_page.x, -on_page.y, right.min(page.width), bottom.min(page.height)]
        };
        over.page == part.page && std::iter::zip(edges(over), edges(part)).all(|(over, part)| over >= part - 2.)
    }

    /// Whether what is `drawn` for one zoom shows all of `area` of `page`, but for what two zooms round otherwise.
    pub(super) fn shows(&self, drawn: &[Part], page: usize, area: Rect) -> bool {
        drawn.iter().any(|one| {
            // They are side by side.
            let shown: f32 = drawn
                .iter()
                .filter(|part| part.page == page && part.scale == one.scale)
                .map(|part| self.on_page(part).within(area))
                .map(|part| part.width * part.height)
                .sum();
            area.width * area.height - shown <= 2. * (area.width + area.height)
        })
    }

    /// Whether the pages are wider than the box, and higher: not by what a width that fits it is rounded by.
    pub(super) fn overflows(&self) -> (bool, bool) {
        let (width, height) = self.content();
        (width > self.width + 0.5, height > self.height + 0.5)
    }

    /// Which of `drawn`, in the order they were drawn, are of use with the pages scrolled by `scrolled`: those within
    /// `margin` of the box. One drawn for another zoom is until there is what replaces it: one drawn after it that shows
    /// as much, or what is `wanted` of its page.
    pub(super) fn of_use(
        &self,
        drawn: &[Part],
        wanted: &[Part],
        scrolled: Spot,
        margin: f32,
        device: f32,
    ) -> Vec<bool> {
        let scale = self.scale(device);
        let near = self.drawn(scrolled, margin);
        let is_near = |part: &Part| {
            let page = near.iter().find(|(page, _)| *page == part.page);
            page.is_some_and(|(_, scrolled)| self.away(part, *scrolled) <= margin)
        };
        let replaced = |k: usize, part: &Part| {
            drawn[k + 1..].iter().any(|later| self.covers(later, part))
                || wanted
                    .iter()
                    .filter(|wanted| wanted.page == part.page)
                    .all(|wanted| drawn.contains(wanted))
        };
        drawn
            .iter()
            .enumerate()
            .map(|(k, part)| is_near(part) && (part.scale == scale || !replaced(k, part)))
            .collect()
    }

    /// The pages within `margin` of the box, each with how far the box is scrolled as it is shown. Around the slide shown
    /// are the next one and then the one before it, which are shown from their top.
    fn drawn(&self, scrolled: Spot, margin: f32) -> Vec<(usize, Spot)> {
        let Some(shown) = self.sheets.alone else {
            return self.pages(scrolled.y, margin).map(|page| (page, scrolled)).collect();
        };
        let beside = [Some(shown + 1), shown.checked_sub(1)].into_iter().flatten();
        let beside = beside.filter(|page| margin > 0. && *page < self.sheets.count());
        std::iter::once((shown, scrolled))
            .chain(beside.map(|page| (page, Spot { y: 0., ..scrolled })))
            .collect()
    }

    /// How far `part` is from the box scrolled by `scrolled`, in boxes.
    fn away(&self, part: &Part, scrolled: Spot) -> f32 {
        let (sheet, on_page) = (self.page(part.page), self.on_page(part));
        let across = away(sheet.x + on_page.x, on_page.width, scrolled.x, self.width);
        let down = away(sheet.y + on_page.y, on_page.height, scrolled.y, self.height);
        across.max(down)
    }

    /// The parts of the pages in the box scrolled by `scrolled`, and within `margin` of its size around it, for a screen
    /// of `device` pixels to the window's: those in the box first, then the closest to it. Those of a slide that is not
    /// shown yet come after all of the one that is.
    pub(super) fn parts(&self, scrolled: Spot, margin: f32, device: f32) -> Vec<Part> {
        let scale = self.scale(device);
        let mut parts = Vec::new();
        for (turn, (page, scrolled)) in self.drawn(scrolled, margin).into_iter().enumerate() {
            let turn = if self.sheets.are_slides() { turn } else { 0 };
            let sheet = self.page(page);
            let size = self.sheets.sizes[page];
            let (width, height) = ((size.width * scale).ceil() as u32, (size.height * scale).ceil() as u32);
            let (columns, rows) = (width.div_ceil(MAX_SIDE), height.div_ceil(MAX_SIDE));
            for row in 0..rows {
                let (y, end) = (height * row / rows, height * (row + 1) / rows);
                let (top, high) = (sheet.y + y as f32 / device, (end - y) as f32 / device);
                if away(top, high, scrolled.y, self.height) > margin {
                    continue;
                }
                for column in 0..columns {
                    let x = width * column / columns;
                    let part = Part {
                        page,
                        scale,
                        x,
                        y,
                        width: width * (column + 1) / columns - x,
                        height: end - y,
                    };
                    let away = self.away(&part, scrolled);
                    if away <= margin {
                        parts.push((turn, away, part));
                    }
                }
            }
        }
        parts.sort_by(|(turn, away, _), (its_turn, its, _)| turn.cmp(its_turn).then(away.total_cmp(its)));
        parts.into_iter().map(|(.., part)| part).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A4: PageSize = PageSize {
        width: 595.,
        height: 842.,
    };

    fn at(sheets: &Sheets, zoom: f32) -> Layout<'_> {
        Layout {
            sheets,
            zoom,
            width: 1000.,
            height: 600.,
        }
    }

    // Condition 1 of 4rtofl/Gasho.GPUI#708.
    #[test]
    fn each_page_has_its_turn_as_the_one_being_read_from_the_first_to_the_last() {
        // Also where the last ones are all in the box at the bottom, or all of them always are.
        for (sheets, zoom, last) in [
            (Sheets::new(vec![A4; 3]), 1., 2),
            (Sheets::new(vec![A4; 20]), MIN_ZOOM, 19),
            (Sheets::new(vec![A4; 2]), MIN_ZOOM, 0),
        ] {
            let layout = at(&sheets, zoom);
            let most = layout.content().1 - layout.height;
            let mut turns: Vec<usize> = (0..=1000).map(|k| layout.current(most * k as f32 / 1000.)).collect();
            assert!(turns.is_sorted(), "{turns:?}");
            turns.dedup();
            assert_eq!(turns, (0..=last).collect::<Vec<_>>());
        }
    }

    // Condition 3.
    #[test]
    fn only_what_is_near_the_box_is_drawn_and_what_is_in_it_first() {
        let sheets = Sheets::new(vec![A4; 500]);
        let layout = at(&sheets, 1.);
        let scrolled = Spot {
            x: 0.,
            y: layout.page(249).y + 100.,
        };
        let pages = |parts: Vec<Part>| parts.iter().map(|part| part.page).collect::<Vec<_>>();
        assert_eq!(pages(layout.parts(scrolled, 0.5, 2.)), [249, 248]);
        assert_eq!(pages(layout.parts(Spot::default(), 0.5, 2.)), [0]);
    }

    // Condition 2.
    #[test]
    fn a_page_too_large_to_be_drawn_at_once_is_drawn_in_parts_that_make_all_of_it() {
        let sheets = Sheets::new(vec![A4; 2]);
        let layout = Layout {
            width: 10_000.,
            height: 20_000.,
            ..at(&sheets, 5.)
        };
        let parts = layout.parts(Spot::default(), 0., 2.);
        let (width, height) = (7934, 11227);
        for page in 0..2 {
            let parts: Vec<_> = parts.iter().filter(|part| part.page == page).collect();
            assert!(
                parts
                    .iter()
                    .all(|part| part.width <= MAX_SIDE && part.height <= MAX_SIDE)
            );
            let area: u32 = parts.iter().map(|part| part.width * part.height).sum();
            assert_eq!(area, width * height);
            assert_eq!(parts.iter().map(|part| part.x + part.width).max(), Some(width));
            assert_eq!(parts.iter().map(|part| part.y + part.height).max(), Some(height));
        }
        // In a smaller box, only those in it.
        assert!(at(&sheets, 5.).parts(Spot::default(), 0., 2.).len() < parts.len() / 2);
    }

    /// The part of all of `page` at `zoom`, small enough to be drawn at once.
    fn whole(sheets: &Sheets, page: usize, zoom: f32) -> Part {
        let layout = Layout {
            width: 10_000.,
            height: 100_000.,
            ..at(sheets, zoom)
        };
        let parts = layout.parts(Spot::default(), 0., 1.);
        let of_page: Vec<_> = parts.into_iter().filter(|part| part.page == page).collect();
        assert_eq!(of_page.len(), 1);
        of_page[0]
    }

    // While it goes on being zoomed, none is there at the zoom it has.
    #[test]
    fn of_what_was_drawn_for_other_zooms_the_last_is_kept_until_the_page_is_drawn_again() {
        let sheets = Sheets::new(vec![A4; 9]);
        let layout = at(&sheets, 0.5);
        let of_use = |drawn: &[Part]| {
            let wanted = layout.parts(Spot::default(), 0.5, 1.);
            layout.of_use(drawn, &wanted, Spot::default(), 1., 1.)
        };
        let [first, second, third, now] = [0.33, 0.4, 0.45, 0.5].map(|zoom| whole(&sheets, 0, zoom));
        assert_eq!(of_use(&[first]), [true]);
        assert_eq!(of_use(&[first, second, third]), [false, false, true]);
        assert_eq!(of_use(&[third, now]), [false, true]);
        // One of another page does not take its place, nor a part of it the whole.
        assert_eq!(of_use(&[first, whole(&sheets, 1, 0.4)]), [true, true]);
        let corner = Part { height: 100, ..second };
        assert_eq!(of_use(&[first, corner]), [true, true]);
        assert_eq!(of_use(&[corner, third]), [false, true]);
        // Away from the box, neither is.
        assert_eq!(
            of_use(&[whole(&sheets, 8, 0.4), whole(&sheets, 8, 0.5)]),
            [false, false]
        );
    }

    #[test]
    fn what_is_seen_of_a_page_is_what_of_it_is_in_the_box() {
        let sheets = Sheets::new(vec![A4; 3]);
        let layout = at(&sheets, 2.);
        let page = layout.page(1);
        let scrolled = Spot {
            x: page.x + 300.,
            y: page.y + 700.,
        };
        let seen = |layout: &Layout, page: usize, scrolled: Spot| {
            let Rect { x, y, width, height } = layout.seen(page, scrolled);
            [x, y, width, height].map(f32::round)
        };
        assert_eq!(seen(&layout, 1, scrolled), [300., 700., 1000., 600.]);
        assert_eq!(seen(&layout, 0, scrolled)[3], 0.);
        assert_eq!(seen(&layout, 2, scrolled)[3], 0.);
        // All of one that fits in it: a quarter of 793 by 1123.
        assert_eq!(seen(&at(&sheets, MIN_ZOOM), 0, Spot::default()), [0., 0., 198., 281.]);
    }

    #[test]
    fn the_pages_are_scrolled_no_further_than_they_go() {
        let sheets = Sheets::new(vec![A4; 2]);
        let layout = at(&sheets, 1.);
        let end = layout.content().1 - layout.height;
        let held = |x: f32, y: f32| {
            let Spot { x, y } = layout.held(Spot { x, y });
            [x, y]
        };
        assert_eq!(held(5., 300.), [0., 300.]);
        assert_eq!(held(0., -40.), [0., 0.]);
        assert_eq!(held(0., end + 40.), [0., end]);
    }

    #[test]
    fn what_is_under_the_pointer_stays_there_as_the_pages_are_zoomed() {
        let sheets = Sheets::new(vec![A4; 9]);
        let (before, after) = (at(&sheets, 1.), at(&sheets, 2.));
        let pointer = Spot { x: 600., y: 200. };
        let scrolled = Spot {
            x: 0.,
            y: before.page(5).y + 300. - pointer.y,
        };
        let then = after.scrolled_from(&before, scrolled, pointer);
        let (was, is) = (before.page(5), after.page(5));
        assert!(
            (then.y + pointer.y - is.y - 600.).abs() < 0.1,
            "300 px down the page, twice as large"
        );
        let across = scrolled.x + pointer.x - was.x;
        assert!((then.x + pointer.x - is.x - 2. * across).abs() < 0.1);
        // At the top, it stays there.
        assert_eq!(after.scrolled_from(&before, Spot::default(), Spot::default()).y, 0.);
    }

    // Condition 1 of 4rtofl/Gasho.GPUI#747.
    #[test]
    fn a_slide_is_alone_in_the_middle_of_the_box_and_those_beside_it_are_drawn_after_it() {
        let slide = PageSize {
            width: 960.,
            height: 540.,
        };
        let mut sheets = Sheets::slides(vec![slide; 5]);
        assert!(sheets.step(2));
        let layout = at(&sheets, sheets.zoom_to_whole(1000., 600.));
        let near = |is: f32, its: f32| (is - its).abs() < 0.1;
        let (across, high) = layout.content();
        assert!(near(across, 1000.) && near(high, 600.), "there is nowhere to scroll to");
        let sheet = layout.page(2);
        assert!(near(sheet.width, 976.) && near(sheet.height, 549.));
        assert!(near(sheet.x, 12.) && near(sheet.y, 25.5));
        assert_eq!(layout.current(0.), 2);
        assert_eq!(layout.pages(0., 1.), 2..=2);
        let parts = layout.parts(Spot::default(), 0.5, 2.);
        assert_eq!(parts.iter().map(|part| part.page).collect::<Vec<_>>(), [2, 3, 1]);
        assert_eq!(
            layout.parts(Spot::default(), 0., 2.),
            [parts[0]],
            "the others are not in the box"
        );
        // Those further on, and what was drawn of them for this zoom, are let go of.
        let drawn: Vec<Part> = (0..5).map(|page| Part { page, ..parts[0] }).collect();
        assert_eq!(
            layout.of_use(&drawn, &parts, Spot::default(), 1., 2.),
            [false, true, true, true, false]
        );

        assert!(sheets.step(9) && !sheets.step(1), "as far as the last");
        assert_eq!(at(&sheets, 1.).current(0.), 4);
        assert!(sheets.step(-9) && !sheets.step(-1));
        assert!(!Sheets::new(vec![slide; 5]).step(1), "pages are scrolled");
    }

    #[test]
    fn a_step_of_the_zoom_goes_to_the_next_one_shown() {
        assert_eq!(next_zoom(1., true), 1.1);
        assert_eq!(next_zoom(1., false), 0.9);
        assert_eq!(next_zoom(1.04, false), 1.);
        // 109.6 % is shown as 110 %.
        assert_eq!(next_zoom(1.096, true), 1.25);
        assert_eq!(next_zoom(MAX_ZOOM, true), MAX_ZOOM);
        assert_eq!(next_zoom(MIN_ZOOM, false), MIN_ZOOM);
    }
}

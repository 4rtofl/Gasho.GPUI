// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the pages of a file are in the Viewer, one under another, each in the middle, or one slide alone; which of them
//! is the one being read; and which parts of them are to be drawn. In the window's pixels, from the top left corner of
//! all the pages.

use super::pages::{MAX_SIDE, PageSize, Part};

/// The space between the pages, and around them.
const GAP: f32 = 12.;
/// How far around the box the pages are drawn, in boxes.
pub(super) const DRAWN: f32 = 0.5;
/// How many pixels a point takes at 100 %.
const POINT: f32 = 96. / 72.;
/// The steps of 「拡大」 and 「縮小」.
const ZOOMS: [f32; 17] = [
    0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 2.5, 3., 4., 5.,
];
pub(super) const MIN_ZOOM: f32 = ZOOMS[0];
/// The zoom that the widest page there can be takes in the smallest window.
const LEAST: f32 = 0.004;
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

    pub(super) fn area(self) -> f32 {
        self.width * self.height
    }

    /// Whether it is no more than what two zooms round otherwise.
    pub(super) fn is_thin(self) -> bool {
        self.width <= 2. || self.height <= 2.
    }

    /// What `covers` leave of it: every area beside them, as wide and high as it can be, some of them over each other.
    pub(super) fn left_by(self, covers: impl IntoIterator<Item = Self>) -> Vec<Self> {
        let mut left = vec![self];
        for cover in covers {
            let mut around = Vec::new();
            for area in left.into_iter().flat_map(|area| area.around(cover)) {
                if !area.is_thin() && !around.contains(&area) {
                    around.push(area);
                }
            }
            left = around;
        }
        left.retain(|area| !area.is_thin());
        left
    }

    /// What of it is above `cover`, under it, and at its left and its right: all of it where that is not over it.
    fn around(self, cover: Self) -> Vec<Self> {
        let over = cover.within(self);
        if over.width <= 0. || over.height <= 0. {
            return vec![self];
        }
        let (right, bottom) = (over.x + over.width, over.y + over.height);
        vec![
            Self {
                height: over.y - self.y,
                ..self
            },
            Self {
                y: bottom,
                height: self.y + self.height - bottom,
                ..self
            },
            Self {
                width: over.x - self.x,
                ..self
            },
            Self {
                x: right,
                width: self.x + self.width - right,
                ..self
            },
        ]
    }
}

/// How far what is `long` from `start` is from the box that has `room` from `from`, in such boxes: 0 in it.
fn away(start: f32, long: f32, from: f32, room: f32) -> f32 {
    (from - (start + long)).max(start - (from + room)).max(0.) / room
}

/// How much of what `room` from `from` can show at once of what is `long` from `start` it does: from none to 1.
fn shown(start: f32, long: f32, from: f32, room: f32) -> f32 {
    let both = (start + long).min(from + room) - start.max(from);
    (both / long.min(room)).max(0.)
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

    /// The zoom at which the widest page is as wide as a view `width` wide leaves it: no less than [`LEAST`].
    pub(super) fn zoom_to_width(&self, width: f32) -> f32 {
        ((width - 2. * GAP) / (self.widest * POINT)).max(LEAST)
    }

    /// The zoom at which a whole slide is as large as a view of `width` and `height` leaves it, no less than that too.
    pub(super) fn zoom_to_whole(&self, width: f32, height: f32) -> f32 {
        self.zoom_to_width(width)
            .min((height - 2. * GAP) / (self.highest * POINT))
            .max(LEAST)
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

    /// The page being read, scrolled `down`: the one under a line in the middle of the box, which starts at its top where
    /// the pages do, and goes to its bottom where they end. So each page has its turn, also where many fit in the box.
    pub(super) fn current(&self, down: f32) -> usize {
        let most = self.content().1 - self.height;
        if most <= 0. {
            return self.page_at(down);
        }
        // Within half a box of an end, or half the way there.
        let near = self.height.min(most) / 2.;
        let from = |end: f32| (end / near).clamp(0., 1.) / 2.;
        self.page_at(down + self.height * (0.5 + from(down) - from(most - down)))
    }

    /// Scrolled by `scrolled` in `before`, how far to scroll here for what was at `at` in the box to stay there: as far
    /// from its middle, where it is wider or narrower, and for a slide where it is higher or lower too.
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
        let lower = if self.sheets.are_slides() {
            (self.height - before.height) / 2.
        } else {
            0.
        };
        self.held(Spot {
            x: x - (at.x + (self.width - before.width) / 2.),
            y: y - (at.y + lower),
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

    /// Whether the pages are wider than the box, and higher: not by what a width that fits it is rounded by.
    pub(super) fn overflows(&self) -> (bool, bool) {
        let (width, height) = self.content();
        (width > self.width + 0.5, height > self.height + 0.5)
    }

    /// Which of `drawn` are of use with the pages scrolled by `scrolled`: those within `margin` of the box, and as far as
    /// what was in it can be, zoomed in on. One drawn for another zoom is where the others do not show all that it does;
    /// until its page is drawn again, with all that is `wanted` of it, also where they do, but blurred. What was drawn
    /// least sharp of each place on a page is there once the pages are zoomed out again.
    pub(super) fn of_use(
        &self,
        drawn: &[Part],
        wanted: &[Part],
        scrolled: Spot,
        margin: f32,
        device: f32,
    ) -> Vec<bool> {
        let scale = self.scale(device);
        // With half as many pixels. So those kept of a page that goes on being zoomed are few: each can take 36 MiB.
        let is_blurred = |part: &Part, scale: f32| 2. * part.scale * part.scale <= scale * scale;
        let is_near = |part: &Part| {
            // What was in the box is drawn again until it is `DRAWN` away from it: for up to 1 + `DRAWN` times the zoom
            // there was. Zoomed in on further, what was drawn for that is this far away at most.
            let zoomed = scale / part.scale;
            (self.near(part.page, scrolled, margin))
                .is_some_and(|(scrolled, margin)| self.away(part, scrolled) <= margin.max((1. + DRAWN) * zoomed - 1.))
        };
        let mut of_use: Vec<bool> = drawn.iter().map(is_near).collect();
        let mut near: Vec<&Part> = drawn.iter().filter(|part| is_near(part)).collect();
        near.sort_by(|a, b| a.scale.total_cmp(&b.scale));
        let mut least: Vec<&Part> = Vec::new();
        for part in near {
            if is_blurred(part, scale) && self.shows_more(part, least.iter().copied()) {
                least.push(part);
            }
        }
        for (k, part) in drawn.iter().enumerate() {
            if !of_use[k] || part.scale == scale || least.contains(&part) {
                continue;
            }
            let is_drawn_again = (drawn.iter()).any(|other| other.page == part.page && other.scale == scale)
                && (wanted.iter()).all(|wanted| wanted.page != part.page || drawn.contains(wanted));
            let others = (drawn.iter().enumerate())
                .filter(|(other, _)| *other != k && of_use[*other])
                .map(|(_, other)| other)
                .filter(|other| is_drawn_again || !is_blurred(other, part.scale.min(scale)));
            let shows_more = self.shows_more(part, others);
            of_use[k] = shows_more;
        }
        of_use
    }

    /// The pages within `margin` of the box, each as [`Self::near`] has it. Around the slide shown are the next one and
    /// then the one before it.
    fn drawn(&self, scrolled: Spot, margin: f32) -> Vec<(usize, (Spot, f32))> {
        let pages: Vec<usize> = match self.sheets.alone {
            None => self.pages(scrolled.y, margin).collect(),
            Some(shown) if margin > 0. => [Some(shown), Some(shown + 1), shown.checked_sub(1)]
                .into_iter()
                .flatten()
                .filter(|page| *page < self.sheets.count())
                .collect(),
            Some(shown) => vec![shown],
        };
        (pages.into_iter())
            .filter_map(|page| Some((page, self.near(page, scrolled, margin)?)))
            .collect()
    }

    /// How far the box scrolled by `scrolled` is as `page` is shown, and how much around the box of what is within `margin`
    /// is of use: of a slide beside the one shown, what is seen of it first alone, from its top. The others are not near.
    fn near(&self, page: usize, scrolled: Spot, margin: f32) -> Option<(Spot, f32)> {
        match self.sheets.alone.map_or(0, |shown| shown.abs_diff(page)) {
            0 => Some((scrolled, margin)),
            1 => Some((Spot { y: 0., ..scrolled }, 0.)),
            _ => None,
        }
    }

    /// Whether `part` shows any of its page that `others` do not.
    fn shows_more<'a>(&self, part: &Part, others: impl Iterator<Item = &'a Part>) -> bool {
        // Its last pixels go over the edge of the page.
        let sheet = Rect {
            x: 0.,
            y: 0.,
            ..self.page(part.page)
        };
        let of_page = others.filter(|other| other.page == part.page);
        let left = self
            .on_page(part)
            .within(sheet)
            .left_by(of_page.map(|other| self.on_page(other)));
        !left.is_empty()
    }

    /// How far `part` is from the box scrolled by `scrolled`, in boxes.
    fn away(&self, part: &Part, scrolled: Spot) -> f32 {
        let (sheet, on_page) = (self.page(part.page), self.on_page(part));
        let across = away(sheet.x + on_page.x, on_page.width, scrolled.x, self.width);
        let down = away(sheet.y + on_page.y, on_page.height, scrolled.y, self.height);
        across.max(down)
    }

    /// How much of `part` is in the box scrolled by `scrolled`, of what can be at once: from none to 1. None of a slide
    /// that is not the one shown.
    pub(super) fn shown(&self, part: &Part, scrolled: Spot) -> f32 {
        if self.sheets.alone.is_some_and(|shown| shown != part.page) {
            return 0.;
        }
        let (sheet, on_page) = (self.page(part.page), self.on_page(part));
        let across = shown(sheet.x + on_page.x, on_page.width, scrolled.x, self.width);
        let down = shown(sheet.y + on_page.y, on_page.height, scrolled.y, self.height);
        across.min(down)
    }

    /// The parts of the pages in the box scrolled by `scrolled`, and within `margin` of its size around it, for a screen
    /// of `device` pixels to the window's: those in the box first, then the closest to it. Those of a slide that is not
    /// shown yet come after all of the one that is.
    pub(super) fn parts(&self, scrolled: Spot, margin: f32, device: f32) -> Vec<Part> {
        let scale = self.scale(device);
        let mut parts = Vec::new();
        for (turn, (page, (scrolled, margin))) in self.drawn(scrolled, margin).into_iter().enumerate() {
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

    #[test]
    fn the_page_being_read_is_the_one_in_the_middle_of_the_box_once_away_from_the_ends() {
        let sheets = Sheets::new(vec![A4; 500]);
        let layout = at(&sheets, 1.);
        let most = layout.content().1 - layout.height;
        // The middle is three pixels into the second page, and three from the end of the last but one.
        assert_eq!(layout.current(850.), 1);
        assert_eq!(layout.current(most - 850.), 498);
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
        let [first, second, third, now] = [0.3, 0.4, 0.45, 0.5].map(|zoom| whole(&sheets, 0, zoom));
        assert_eq!(of_use(&[first]), [true]);
        assert_eq!(of_use(&[first, second, third]), [true, false, true]);
        assert_eq!(of_use(&[third, now]), [false, true]);
        // The first is there once the pages are zoomed out again.
        assert_eq!(of_use(&[first, now]), [true, true]);
        // One of another page does not take its place, nor a part of it the whole.
        assert_eq!(of_use(&[second, whole(&sheets, 1, 0.45)]), [true, true]);
        let corner = |part: Part| Part { height: 100, ..part };
        assert_eq!(of_use(&[second, corner(third)]), [true, false]);
        assert_eq!(of_use(&[corner(second), third]), [false, true]);
        // Away from the box, neither is.
        assert_eq!(
            of_use(&[whole(&sheets, 8, 0.4), whole(&sheets, 8, 0.5)]),
            [false, false]
        );
    }

    #[test]
    fn as_the_pages_are_zoomed_on_and_on_what_others_show_nearly_as_sharp_is_let_go_of() {
        let sheets = Sheets::new(vec![A4]);
        let layout = at(&sheets, 4.);
        // The corner of the page, ever less of it.
        let corners = [1.25, 1.5, 1.75, 2., 2.5].map(|zoom| Part {
            width: 800,
            height: 800,
            ..whole(&sheets, 0, zoom)
        });
        let of_use = |drawn: &[Part]| {
            let wanted = layout.parts(Spot::default(), 0.5, 1.);
            layout.of_use(drawn, &wanted, Spot::default(), 1., 1.)
        };
        assert_eq!(of_use(&corners), [true, false, false, true, false]);
        let mut drawn = vec![whole(&sheets, 0, 1.)];
        drawn.extend(corners);
        assert_eq!(of_use(&drawn), [true, false, true, false, false, true]);
    }

    #[test]
    fn what_was_drawn_for_another_zoom_is_kept_until_what_is_as_sharp_shows_it() {
        let sheets = Sheets::new(vec![A4]);
        let layout = at(&sheets, 4.);
        let parts = |margin: f32| layout.parts(Spot::default(), margin, 1.);
        let of_use = |drawn: &[Part]| layout.of_use(drawn, &parts(0.5), Spot::default(), 10., 1.);
        let [near] = parts(0.5)[..] else {
            panic!("{:?}", parts(0.5));
        };
        let first = whole(&sheets, 0, 1.);
        // What was read, for one step of the zoom, and not the first, which is blurred.
        let mut drawn = vec![first];
        drawn.extend(at(&sheets, 3.).parts(Spot::default(), 10., 1.));
        assert_eq!(of_use(&drawn), [true, true, true]);
        drawn.extend(parts(10.));
        assert_eq!(of_use(&drawn), [true, false, false, true, true, true, true]);
        // Once what is near is drawn again, the first is enough for the rest.
        let corner = Part {
            width: 800,
            height: 800,
            ..whole(&sheets, 0, 2.)
        };
        assert_eq!(of_use(&[first, corner]), [true, true]);
        assert_eq!(of_use(&[first, corner, near]), [true, false, true]);
        // One of a page too far away to be drawn again yet.
        assert_eq!(layout.of_use(&[first], &[], Spot::default(), 1., 1.), [true]);
    }

    #[test]
    fn what_is_in_the_box_once_the_pages_are_zoomed_out_again_is_kept() {
        // One page of nine parts at 100 %, each 2963 pixels high.
        let sheets = Sheets::new(vec![PageSize {
            width: 600.,
            height: 20_000.,
        }]);
        let first = at(&sheets, 1.).parts(Spot::default(), 10., 1.);
        assert_eq!(first.len(), 3);
        // Four boxes and a half under the end of the first at 400 %: at 67 %, where they were zoomed in on, it is in the
        // box, and it can have been drawn for 100 % on the way.
        let of_use = |drawn: &[Part], down: f32| {
            let scrolled = Spot { x: 0., y: down };
            at(&sheets, 4.).of_use(drawn, &[], scrolled, 1., 1.)
        };
        assert_eq!(of_use(&first, 14_564.), [true, true, false]);
        // A box and a half above the second, over one less sharp that shows only what is before that.
        let less_sharp = at(&sheets, 0.9).parts(Spot::default(), 0., 1.);
        assert_eq!(less_sharp.len(), 1);
        assert_eq!(of_use(&[less_sharp[0], first[1]], 10_364.), [true, true]);
    }

    #[test]
    fn a_page_out_of_the_box_is_not_blurred_before_it_is_drawn_again() {
        let sheets = Sheets::new(vec![A4; 9]);
        // How far under the box the second page is, in boxes.
        let of_use = |zoom: f32, drawn: &[Part], away: f32| {
            let layout = at(&sheets, zoom);
            let scrolled = Spot {
                x: 0.,
                y: layout.page(1).y - 600. * (1. + away),
            };
            layout.of_use(drawn, &layout.parts(scrolled, 0.5, 1.), scrolled, 1., 1.)
        };
        let [first, second, now] = [0.25, 1., 1.1].map(|zoom| whole(&sheets, 1, zoom));
        assert_eq!(of_use(1.1, &[first, second], 0.7), [true, true]);
        assert_eq!(of_use(1.1, &[first, second, now], 0.7), [true, false, true]);
        // One for a zoom somewhat smaller is as far away as what was in the box then can be.
        assert_eq!(of_use(1.4, &[second], 1.05), [true]);
        assert_eq!(of_use(1.4, &[second], 1.2), [false]);
    }

    #[test]
    fn the_widest_page_there_can_be_is_as_wide_as_the_box() {
        let sheets = Sheets::new(vec![PageSize {
            width: 100_000.,
            height: 100.,
        }]);
        let layout = Layout {
            width: 720.,
            ..at(&sheets, sheets.zoom_to_width(720.))
        };
        assert_eq!(layout.overflows(), (false, false));
        assert!(sheets.zoom_to_width(1.) > 0.);
    }

    #[test]
    fn what_covers_leave_of_an_area_is_all_that_is_beside_them() {
        let rect = |[x, y, width, height]: [f32; 4]| Rect { x, y, width, height };
        let area = rect([10., 10., 100., 200.]);
        let left = |covers: &[[f32; 4]]| area.left_by(covers.iter().copied().map(rect));
        assert_eq!(left(&[]), [area]);
        assert_eq!(left(&[[200., 0., 50., 50.]]), [area], "one that is not over it");
        assert_eq!(left(&[[0., 0., 500., 60.]]), [rect([10., 60., 100., 150.])]);
        // In a corner: under it and beside it, each as far as it goes.
        let corner = [0., 0., 40., 60.];
        let (under, beside) = (rect([10., 60., 100., 150.]), rect([40., 10., 70., 200.]));
        assert_eq!(left(&[corner]), [under, beside]);
        // And in the one opposite.
        let opposite = [40., 60., 100., 200.];
        assert_eq!(
            left(&[corner, opposite]),
            [rect([10., 60., 30., 150.]), rect([40., 10., 70., 50.])]
        );
        // All of it, but for what two zooms round otherwise.
        assert!(left(&[[0., 0., 109., 500.]]).is_empty());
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

    // A slide zoomed in on takes tens of MB, and each of those beside it as much again were all of it drawn.
    #[test]
    fn of_the_slides_beside_one_zoomed_in_on_what_is_seen_first_is_drawn_alone() {
        let slide = PageSize {
            width: 960.,
            height: 540.,
        };
        let mut sheets = Sheets::slides(vec![slide; 3]);
        assert!(sheets.step(1));
        let layout = at(&sheets, 5.);
        // Of 5 columns and 3 rows of parts, near the bottom.
        let scrolled = Spot { x: 2600., y: 2800. };
        let parts = layout.parts(scrolled, 0.5, 2.);
        let of = |page: usize| -> Vec<(u32, u32)> {
            (parts.iter())
                .filter(|part| part.page == page)
                .map(|part| (part.x, part.y))
                .collect()
        };
        assert_eq!(of(1), [(5120, 4800), (2560, 4800), (7680, 4800)]);
        // From its top, where it is shown from.
        assert_eq!((of(2), of(0)), (vec![(5120, 0)], vec![(5120, 0)]));
        assert_eq!(layout.of_use(&parts, &parts, scrolled, 1., 2.), [true; 5]);
    }

    #[test]
    fn what_is_in_the_middle_of_a_box_over_a_slide_stays_there_as_the_box_is_resized() {
        let slide = PageSize {
            width: 960.,
            height: 540.,
        };
        let sheets = Sheets::slides(vec![slide; 2]);
        let before = at(&sheets, 2.);
        let after = Layout {
            width: 700.,
            height: 400.,
            ..before
        };
        let (scrolled, middle) = (Spot { x: 500., y: 300. }, Spot { x: 500., y: 300. });
        let to = after.scrolled_from(&before, scrolled, middle);
        assert_eq!((to.x.round(), to.y.round()), (650., 400.));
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

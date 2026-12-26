// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `lib/sortable.ts`, for lists and rows: items put in another order by dragging them with the mouse.
//! Pressed, an item is lifted once the pointer has moved [`DRAG_THRESHOLD`], and follows it along its list (up and
//! down, or left and right in a row: [`Mode`]) within the area the items take up, drawn over the others; the others make room for it by [`Spring::SORT`], and let go, it settles into
//! its place by the same spring. Esc puts the order back. Near an end of the list it is dragged in, the list scrolls.
//! An item gone from the list meanwhile is left out; the one dragged gone, the drag ends and the order goes back.
//!
//! The tiles of a grid ([`Mode::Grid`]) follow the pointer every way, and go where [`grid_index`] puts them.
//!
//! A [`Sorter`] keeps the drag and the order it shows ([`Sorter::order`]); the view draws each item in a [`Sortable`],
//! which lays it out where the order puts it and draws it where it is to show: an item laid out elsewhere within the
//! item around it (or within the list) as `generation` changes slides there from where it was drawn, as framer-motion's
//! `layout="position"` moves it; the one dragged is drawn under the pointer, cut to what its list shows.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::motion::{MotionValue, Spring};
use gpui::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Point, ScrollHandle, Window, point, prelude::*, px, size,
};
use web_time::Instant;

/// A press becomes a drag once the pointer has moved this far (px); a shorter move is still a click.
pub(super) const DRAG_THRESHOLD: f32 = 4.;
/// The order changes at most this often while dragging: a pointer shaking on a border does not flicker.
pub(super) const MOVE_INTERVAL: Duration = Duration::from_millis(60);
/// Within this distance of the ends of the scrolling list (px), it scrolls, faster nearer the edge.
pub(super) const SCROLL_EDGE: f32 = 56.;
/// How far it scrolls in a frame at the edge (px).
pub(super) const SCROLL_SPEED: f32 = 18.;

/// How the items of a [`Sorter`]'s lists lie (gasho-web's `mode`): the one dragged follows the pointer along them only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// One under another.
    List,
    /// Side by side, in what scrolls sideways.
    Row,
    /// Tiles of any sizes in a grid: the one dragged follows the pointer every way.
    Grid,
}

impl Mode {
    /// `p` with the way the items lie as its y: a row's turned to lie as a list's, and back.
    fn along(self, p: Point<Pixels>) -> Point<Pixels> {
        match self {
            Mode::List | Mode::Grid => p,
            Mode::Row => point(p.y, p.x),
        }
    }

    /// `bounds` turned as [`Self::along`] turns a point.
    fn turned(self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        let extent = self.along(point(bounds.size.width, bounds.size.height));
        Bounds::new(self.along(bounds.origin), size(extent.x, extent.y))
    }
}

/// Where the item at `from` goes in a list laid out at `rects`, its top shown at `top`: up past each item whose middle
/// its top is above, else down past each whose middle its bottom is below (gasho-web's `listIndex`).
pub(super) fn list_index(rects: &[Bounds<Pixels>], from: usize, top: Pixels) -> usize {
    let Some(item) = rects.get(from) else {
        return from;
    };
    let middle = |r: &Bounds<Pixels>| r.top() + r.size.height / 2.;
    let mut to = from;
    while to > 0 && top < middle(&rects[to - 1]) {
        to -= 1;
    }
    if to != from {
        return to;
    }
    let bottom = top + item.size.height;
    while to + 1 < rects.len() && bottom > middle(&rects[to + 1]) {
        to += 1;
    }
    to
}

/// Where the tile at `from` of a grid laid out at `rects` goes, the pointer at `p` (gasho-web's `gridIndex`): before the
/// tile the pointer is over while it is on that tile's first half (its left half, or its upper half for a tile as wide
/// as the grid, `width`), else after it; back to its own place over itself; nowhere new over a gap.
///
/// `rects` are where the tiles were when the one dragged was lifted: tiles of different sizes move by different amounts
/// as the order changes, and judged by where they are now, a tile could keep swapping between two orders while the
/// pointer is still.
pub(super) fn grid_index(rects: &[Bounds<Pixels>], from: usize, p: Point<Pixels>, width: Pixels) -> Option<usize> {
    let over = rects
        .iter()
        .position(|r| p.x >= r.left() && p.x < r.right() && p.y >= r.top() && p.y < r.bottom())?;
    if over == from {
        return Some(from);
    }
    let r = rects[over];
    let after = if r.size.width >= width - px(1.) {
        p.y >= r.top() + r.size.height / 2.
    } else {
        p.x >= r.left() + r.size.width / 2.
    };
    // Its place once the tile dragged is taken out.
    let at = if over > from { over - 1 } else { over };
    Some(if after { at + 1 } else { at })
}

/// `ids` in the order `preview` shows them: one that came meanwhile goes first, and one that went is left out (the
/// order of gasho-web's `useSortable`).
pub(super) fn previewed(ids: &[String], preview: &[String]) -> Vec<String> {
    let placed: HashSet<&str> = preview.iter().map(String::as_str).collect();
    let shown: HashSet<&str> = ids.iter().map(String::as_str).collect();
    ids.iter()
        .filter(|id| !placed.contains(id.as_str()))
        .chain(preview.iter().filter(|id| shown.contains(id.as_str())))
        .cloned()
        .collect()
}

/// `order` with the item at `from` moved to `to`.
pub(super) fn moved(order: &[String], from: usize, to: usize) -> Vec<String> {
    let mut order = order.to_vec();
    let item = order.remove(from);
    order.insert(to.min(order.len()), item);
    order
}

/// How far to scroll the list laid out at `view` in a frame, the pointer at `y`: toward the end it is near.
fn scroll_step(view: Bounds<Pixels>, y: Pixels) -> f32 {
    let (start, end, at) = (f32::from(view.top()), f32::from(view.bottom()), f32::from(y));
    let edge = SCROLL_EDGE.min((end - start) / 4.);
    if edge <= 0. {
        return 0.;
    }
    let speed = |depth: f32| (depth / edge).min(1.) * SCROLL_SPEED;
    let (before, after) = (start + edge - at, at - (end - edge));
    if before > 0. {
        -speed(before).ceil()
    } else if after > 0. {
        speed(after).ceil()
    } else {
        0.
    }
}

/// What the items and the [`Sorter`] share: where the items were laid out, and where the one dragged shows.
struct Shared<L> {
    /// Each item as last laid out, without the offsets the items are drawn at, by its list and id.
    places: HashMap<(L, String), Bounds<Pixels>>,
    /// The item dragged, and where its corner shows.
    follow: Option<((L, String), Point<Pixels>)>,
    /// The item drawn over the others: dragged, or settling into its place once let go.
    active: Option<(L, String)>,
    /// What the items scroll in: where they lie in it, and not where it is scrolled to, is where they slide to.
    scroller: Option<ScrollHandle>,
    /// What the item laid out now lies in: the offset it is drawn at, and where it was laid out (the corner of the item
    /// around it, if any).
    around: Around,
    /// Among what is deferred, where the item over the others is drawn ([`Sorter::over`]).
    priority: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Around {
    offset: Point<Pixels>,
    laid: Option<Point<Pixels>>,
}

/// The items of lists (each by a list `L` and an id) put in another order by dragging them.
pub(super) struct Sorter<L> {
    mode: Mode,
    shared: Rc<RefCell<Shared<L>>>,
    drag: Option<Drag<L>>,
    /// A drag ended while the button was held: the click its release makes is not one on the item.
    swallow: bool,
}

/// An item pressed, and once it moved far enough, dragged.
struct Drag<L> {
    list: L,
    id: String,
    start: Point<Pixels>,
    point: Point<Pixels>,
    /// Where the pointer is on the item.
    grab: Point<Pixels>,
    started: bool,
    /// The order when it was pressed.
    before: Vec<String>,
    /// The order shown.
    order: Vec<String>,
    /// Those of them not laid out yet: any other is gone from the list once it is not laid out.
    unlaid: HashSet<String>,
    /// The first place it can go to: below the items it cannot go above.
    first: usize,
    /// When the order last changed.
    moved: Option<Instant>,
    /// A grid's tiles when it was lifted.
    grid: Option<GridPlaces>,
}

impl<L: Clone + Eq + Hash> Drag<L> {
    /// Leaves out the items gone, by where those of the list are now laid out. Whether the item dragged is still there.
    fn leave_out_gone(&mut self, places: &HashMap<(L, String), Bounds<Pixels>>) -> bool {
        let laid = |id: &String| places.contains_key(&(self.list.clone(), id.clone()));
        self.unlaid.retain(|id| !laid(id));
        let stays = |id: &String| laid(id) || self.unlaid.contains(id);
        if !stays(&self.id) {
            return false;
        }
        if let Some(grid) = &mut self.grid {
            let mut ids = self.before.iter();
            grid.places.retain(|_| ids.next().is_some_and(stays));
        }
        self.before.retain(stays);
        self.order.retain(stays);
        true
    }
}

/// A grid's tiles when one was lifted (gasho-web's `d.grid`), which [`grid_index`] judges the order by.
struct GridPlaces {
    /// Where each was laid out, in the order `before`.
    places: Vec<Bounds<Pixels>>,
    /// How wide the grid they take up is.
    width: Pixels,
    /// How far the list was scrolled.
    scrolled: Point<Pixels>,
}

/// A drag let go: the order it was pressed in, and the one it was let go in.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Dropped<L> {
    pub(super) list: L,
    pub(super) id: String,
    pub(super) before: Vec<String>,
    pub(super) order: Vec<String>,
}

impl<L> Dropped<L> {
    /// The order of `ids` (the items of the list now) once dropped, unless it is the one they would show had the item
    /// stayed (gasho-web's `finish`): one that came meanwhile goes first, and one that went is left out.
    pub(super) fn next(&self, ids: &[String]) -> Option<Vec<String>> {
        let next = previewed(ids, &self.order);
        (next != previewed(ids, &self.before)).then_some(next)
    }
}

impl<L: Clone + Eq + Hash + 'static> Sorter<L> {
    pub(super) fn new(mode: Mode) -> Self {
        Self {
            mode,
            shared: Rc::new(RefCell::new(Shared {
                places: HashMap::new(),
                follow: None,
                active: None,
                scroller: None,
                around: Around::default(),
                priority: 0,
            })),
            drag: None,
            swallow: false,
        }
    }

    /// The items are in what is deferred with `priority`: the one over the others is drawn over it too, not behind it.
    pub(super) fn over(self, priority: usize) -> Self {
        self.shared.borrow_mut().priority = priority;
        self
    }

    /// The items are scrolled in `scroller`: it scrolls while one is dragged near its ends.
    pub(super) fn scroll_in(&self, scroller: &ScrollHandle) {
        self.shared.borrow_mut().scroller = Some(scroller.clone());
    }

    /// The item `id` of `list`, drawn as `child`. It slides to where it is laid out anew within what is around it each
    /// time `generation` changes.
    pub(super) fn item(&self, list: L, id: impl Into<String>, generation: u64, child: impl IntoElement) -> Sortable<L> {
        let id = id.into();
        let lift = Rc::new(Cell::new(None));
        Sortable {
            element: ElementId::Name(format!("sortable-{id}").into()),
            key: (list, id),
            generation,
            shared: self.shared.clone(),
            lift: lift.clone(),
            child: Some(
                Lifted {
                    shared: self.shared.clone(),
                    lift,
                    child: child.into_any_element(),
                }
                .into_any_element(),
            ),
        }
    }

    /// The item `id` of `list` pressed at `at`, the items of `list` being `order`, of which it cannot go above the
    /// first `first`. Only an item laid out already can be.
    pub(super) fn press(&mut self, list: L, id: &str, order: Vec<String>, first: usize, at: Point<Pixels>) {
        if !self.dragging() {
            // The release after Esc is not always heard: this press's click is one on the item.
            self.swallow = false;
        }
        if self.drag.is_some() || !order.iter().any(|i| i == id) {
            return;
        }
        let shared = self.shared.borrow();
        let Some(place) = shared.places.get(&(list.clone(), id.to_owned())) else {
            return;
        };
        let unlaid = order
            .iter()
            .filter(|&id| !shared.places.contains_key(&(list.clone(), id.clone())))
            .cloned()
            .collect();
        self.drag = Some(Drag {
            list,
            id: id.to_owned(),
            start: at,
            point: at,
            grab: at - place.origin,
            started: false,
            before: order.clone(),
            order,
            unlaid,
            first,
            moved: None,
            grid: None,
        });
    }

    /// The pointer moved to `at`, the button held: whether the item dragged is to be drawn again.
    pub(super) fn pointer(&mut self, at: Point<Pixels>) -> bool {
        let Some(d) = &mut self.drag else {
            return false;
        };
        d.point = at;
        if !d.started {
            let gone = d.point - d.start;
            if f32::from(gone.x).hypot(f32::from(gone.y)) < DRAG_THRESHOLD {
                return false;
            }
            let mut shared = self.shared.borrow_mut();
            if !d.leave_out_gone(&shared.places) {
                self.drag = None;
                return false;
            }
            d.started = true;
            shared.active = Some((d.list.clone(), d.id.clone()));
            if self.mode == Mode::Grid {
                let places: Option<Vec<Bounds<Pixels>>> = d
                    .before
                    .iter()
                    .map(|id| shared.places.get(&(d.list.clone(), id.clone())).copied())
                    .collect();
                d.grid = places.map(|places| GridPlaces {
                    width: places
                        .iter()
                        .copied()
                        .reduce(|area, r| area.union(&r))
                        .map_or(px(0.), |area| area.size.width),
                    scrolled: shared
                        .scroller
                        .as_ref()
                        .map_or_else(Point::default, ScrollHandle::offset),
                    places,
                });
            }
        }
        true
    }

    /// Follows the pointer, as the view draws the items again: scrolls the list near its ends, shows the item dragged
    /// under the pointer, and changes the order where it is over another place. Whether to draw them again at the next
    /// frame (it scrolls, or the order is to change once [`MOVE_INTERVAL`] has passed). The item dragged gone, the drag
    /// ends.
    pub(super) fn frame(&mut self, now: Instant) -> bool {
        let Some(d) = self.drag.as_mut().filter(|d| d.started) else {
            return false;
        };
        let mut shared = self.shared.borrow_mut();
        if !d.leave_out_gone(&shared.places) {
            drop(shared);
            self.drag = None;
            self.end();
            return false;
        }
        let mut again = false;
        // Worked out as a list's: a row's turned to lie as one, and what shows turned back.
        let mode = self.mode;
        if let Some(scroller) = &shared.scroller {
            let step = scroll_step(mode.turned(scroller.bounds()), mode.along(d.point).y);
            let offset = mode.along(scroller.offset());
            let lowest = -mode.along(scroller.max_offset()).y;
            let to = (offset.y - px(step)).max(lowest).min(px(0.));
            if to != offset.y {
                scroller.set_offset(mode.along(point(offset.x, to)));
                again = true;
            }
        }
        let rects: Option<Vec<Bounds<Pixels>>> = d
            .order
            .iter()
            .map(|id| {
                shared
                    .places
                    .get(&(d.list.clone(), id.clone()))
                    .map(|&b| mode.turned(b))
            })
            .collect();
        let Some(rects) = rects else {
            return again;
        };
        let Some(from) = d.order.iter().position(|id| *id == d.id) else {
            return again;
        };
        let item = rects[from];
        // Within the area the items take up: past it, scrolling at the list's edge would go on into empty space.
        let area = rects.iter().skip(1).fold(rects[0], |area, r| area.union(r));
        let lowest = f32::from(area.bottom() - item.size.height);
        let top = f32::from(mode.along(d.point - d.grab).y)
            .min(lowest)
            .max(f32::from(area.top()));
        // A grid's tile follows the pointer sideways as well, within the area.
        let left = match mode {
            Mode::Grid => f32::from(d.point.x - d.grab.x)
                .min(f32::from(area.right() - item.size.width))
                .max(f32::from(area.left())),
            Mode::List | Mode::Row => f32::from(item.origin.x),
        };
        let shown = point(px(left), px(top));
        shared.follow = Some(((d.list.clone(), d.id.clone()), mode.along(shown)));
        let next = match mode {
            Mode::Grid => {
                let start = d.before.iter().position(|id| *id == d.id);
                let (Some(grid), Some(start)) = (&d.grid, start) else {
                    return again;
                };
                // By where the tiles were when it was lifted: the pointer taken back by how far the list has scrolled
                // since.
                let scrolled = shared
                    .scroller
                    .as_ref()
                    .map_or_else(Point::default, ScrollHandle::offset)
                    - grid.scrolled;
                let Some(to) = grid_index(&grid.places, start, d.point - scrolled, grid.width) else {
                    return again;
                };
                moved(&d.before, start, to)
            }
            Mode::List | Mode::Row => moved(&d.order, from, list_index(&rects, from, shown.y).max(d.first)),
        };
        if next != d.order {
            if d.moved
                .is_some_and(|t| now.saturating_duration_since(t) < MOVE_INTERVAL)
            {
                return true;
            }
            d.moved = Some(now);
            d.order = next;
        }
        again
    }

    /// Forgets where the items were laid out, as the view draws them anew: those it draws lay themselves out again.
    pub(super) fn drawing(&self) {
        self.shared.borrow_mut().places.clear();
    }

    /// The button was let go: the drop, once the item was dragged and unless it is gone.
    pub(super) fn release(&mut self) -> Option<Dropped<L>> {
        let mut d = self.drag.take()?;
        if !d.started {
            return None;
        }
        self.end();
        // Items may have gone since the last frame.
        let there = d.leave_out_gone(&self.shared.borrow().places);
        there.then(|| Dropped {
            list: d.list,
            id: d.id,
            before: d.before,
            order: d.order,
        })
    }

    /// Esc: the order dragged goes back. Whether there was one, as Esc then does nothing else.
    pub(super) fn cancel(&mut self) -> bool {
        match self.drag.take() {
            Some(d) if d.started => {
                self.end();
                true
            }
            d => {
                self.drag = d;
                false
            }
        }
    }

    fn end(&mut self) {
        self.swallow = true;
        self.shared.borrow_mut().follow = None;
    }

    /// The order the items of `list` show while one of them is dragged.
    pub(super) fn order(&self, list: &L) -> Option<&[String]> {
        self.drag
            .as_ref()
            .filter(|d| d.started && d.list == *list)
            .map(|d| d.order.as_slice())
    }

    /// Where the item `id` of `list` was last laid out, without the offset it is drawn at.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn laid(&self, list: &L, id: &str) -> Option<Bounds<Pixels>> {
        self.shared.borrow().places.get(&(list.clone(), id.to_owned())).copied()
    }

    /// Whether an item is dragged.
    pub(super) fn dragging(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.started)
    }

    /// Whether the item `id` of `list` is dragged.
    pub(super) fn lifted(&self, list: &L, id: &str) -> bool {
        self.drag
            .as_ref()
            .is_some_and(|d| d.started && d.list == *list && d.id == id)
    }

    /// Whether the item `id` of `list` is drawn over the others: dragged, or settling into its place once let go. It is
    /// drawn after the layers of the moving parts, which therefore cannot draw those in it ([`super::anim::Motion::over`]).
    pub(super) fn raised(&self, list: &L, id: &str) -> bool {
        self.shared
            .borrow()
            .active
            .as_ref()
            .is_some_and(|(l, i)| l == list && i == id)
    }

    /// Whether the click the button's release makes ends a drag, and is not one on the item.
    pub(super) fn swallows_click(&self) -> bool {
        self.swallow || self.dragging()
    }

    /// The button was let go, and its click went where it goes.
    pub(super) fn clicked(&mut self) {
        self.swallow = false;
    }
}

/// What a [`Sortable`] is drawn in, written for its [`Lifted`] to be drawn there over the others.
type Lift = Rc<Cell<Option<(ContentMask<Pixels>, Around)>>>;

/// An item of a [`Sorter`]'s list: laid out where the order puts it, and drawn where it shows.
pub(super) struct Sortable<L> {
    element: ElementId,
    key: (L, String),
    generation: u64,
    shared: Rc<RefCell<Shared<L>>>,
    /// What the item is drawn in, for it drawn over the others.
    lift: Lift,
    /// The item, in a [`Lifted`]; taken to be drawn over the others.
    child: Option<AnyElement>,
}

/// Where a [`Sortable`] was laid out within what is around it, and how far from there it is drawn.
#[derive(Clone, Copy)]
struct Place {
    generation: u64,
    at: Point<Pixels>,
    x: MotionValue,
    y: MotionValue,
}

impl Place {
    fn new(generation: u64, at: Point<Pixels>, now: Instant) -> Self {
        Self {
            generation,
            at,
            x: MotionValue::new(0., now),
            y: MotionValue::new(0., now),
        }
    }

    /// Laid out at `at` within what is around it at `now`, for the order `generation`: drawn `follow` from there while
    /// dragged; else from where it was drawn to there by [`Spring::SORT`], once laid out elsewhere for another order or
    /// let go (framer-motion's `layout="position"`, and gasho-web's `settle`).
    fn laid(mut self, generation: u64, at: Point<Pixels>, follow: Option<Point<Pixels>>, now: Instant) -> Self {
        if let Some(offset) = follow {
            self.x.set(f32::from(offset.x), now);
            self.y.set(f32::from(offset.y), now);
        } else if (generation != self.generation && at != self.at) || self.x.target() != 0. || self.y.target() != 0. {
            let from = self.at + self.offset(now) - at;
            self.x.spring_from(Spring::SORT, f32::from(from.x), 0., now);
            self.y.spring_from(Spring::SORT, f32::from(from.y), 0., now);
        }
        Self { generation, at, ..self }
    }

    fn offset(&self, now: Instant) -> Point<Pixels> {
        point(px(self.x.at(now)), px(self.y.at(now)))
    }

    fn moving(&self, now: Instant) -> bool {
        self.x.is_moving(now) || self.y.is_moving(now)
    }
}

impl<L: Clone + Eq + Hash + 'static> Element for Sortable<L> {
    type RequestLayoutState = ();
    type PrepaintState = bool;

    fn id(&self) -> Option<ElementId> {
        Some(self.element.clone())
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
        let child = self.child.as_mut().expect("laid out once");
        (child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let now = cx.background_executor().now();
        let mut shared = self.shared.borrow_mut();
        let around = shared.around;
        let laid = bounds.origin - around.offset;
        shared.places.insert(self.key.clone(), Bounds::new(laid, bounds.size));
        let follow = shared
            .follow
            .as_ref()
            .filter(|(key, _)| *key == self.key)
            .map(|(_, at)| *at);
        // Where it lies in what is around it: that moving (or the list scrolling) does not move it there.
        let at = match around.laid {
            Some(corner) => laid - corner,
            None => {
                laid - shared
                    .scroller
                    .as_ref()
                    .map_or_else(Point::default, ScrollHandle::offset)
            }
        };
        let generation = self.generation;
        let follow = follow.map(|shown| shown - bounds.origin);
        let (offset, moving) = window.with_element_state(id.expect("a sortable item has an id"), |place, _| {
            let place = place
                .unwrap_or_else(|| Place::new(generation, at, now))
                .laid(generation, at, follow, now);
            ((place.offset(now), place.moving(now)), place)
        });
        if moving {
            window.request_animation_frame();
        }
        let mut lifted = shared.active.as_ref() == Some(&self.key);
        if lifted && follow.is_none() && !moving {
            // Settled into its place.
            shared.active = None;
            lifted = false;
        }
        let priority = shared.priority;
        drop(shared);
        self.lift.set(Some((
            window.content_mask(),
            Around {
                offset: around.offset + offset,
                laid: Some(laid),
            },
        )));
        let mut child = self.child.take().expect("prepainted once");
        if lifted {
            window.defer_draw(child, window.element_offset() + offset, priority, None);
        } else {
            window.with_element_offset(offset, |window| child.prepaint(window, cx));
            self.child = Some(child);
        }
        follow.is_some()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        dragged: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *dragged {
            window.set_window_cursor_style(CursorStyle::ClosedHand);
        }
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

/// What a [`Sortable`] draws, cut to what its list shows and with what is around it for the items in it, wherever it
/// is drawn: in its place, or over the others (`defer_draw` keeps neither).
struct Lifted<L> {
    shared: Rc<RefCell<Shared<L>>>,
    lift: Lift,
    child: AnyElement,
}

impl<L: 'static> Element for Lifted<L> {
    type RequestLayoutState = ();
    type PrepaintState = Option<ContentMask<Pixels>>;

    fn id(&self) -> Option<ElementId> {
        None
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<ContentMask<Pixels>> {
        let Some((mask, around)) = self.lift.take() else {
            self.child.prepaint(window, cx);
            return None;
        };
        let outer = std::mem::replace(&mut self.shared.borrow_mut().around, around);
        window.with_content_mask(Some(mask), |window| self.child.prepaint(window, cx));
        self.shared.borrow_mut().around = outer;
        Some(mask)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        mask: &mut Option<ContentMask<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(*mask, |window| self.child.paint(window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(heights: &[f32]) -> Vec<Bounds<Pixels>> {
        let mut top = 0.;
        heights
            .iter()
            .map(|&h| {
                let r = Bounds::new(point(px(0.), px(top)), size(px(200.), px(h)));
                top += h + 2.;
                r
            })
            .collect()
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|&id| id.to_owned()).collect()
    }

    #[test]
    fn an_item_goes_past_another_once_its_edge_is_past_that_one_s_middle() {
        // Tops 0, 38, 76, 114 (36 high, 2 apart): middles 18, 56, 94, 132.
        let rects = rows(&[36., 36., 36., 36.]);
        assert_eq!(list_index(&rects, 1, px(38.)), 1);
        // Its bottom (top + 36) past 94, the middle of the one below.
        assert_eq!(list_index(&rects, 1, px(58.)), 1);
        assert_eq!(list_index(&rects, 1, px(58.5)), 2);
        assert_eq!(list_index(&rects, 1, px(96.5)), 3);
        // Its top above 18, the middle of the one above.
        assert_eq!(list_index(&rects, 1, px(18.)), 1);
        assert_eq!(list_index(&rects, 1, px(17.5)), 0);
        assert_eq!(list_index(&rects, 3, px(-40.)), 0);
        // Of other heights (a category with its rows): by the middle of the one passed. Tops 0, 22, 124; middles 10,
        // 72, 134.
        let rects = rows(&[20., 100., 20.]);
        assert_eq!(list_index(&rects, 1, px(10.)), 1);
        assert_eq!(list_index(&rects, 1, px(9.5)), 0);
        assert_eq!(list_index(&rects, 0, px(51.5)), 0);
        assert_eq!(list_index(&rects, 0, px(52.5)), 1);
        assert_eq!(list_index(&rects, 0, px(114.5)), 2);
    }

    #[test]
    fn a_row_s_item_goes_past_another_as_a_list_s_does_turned_on_its_side() {
        // Lefts 0, 104, 208 (100 wide, 4 apart): middles 50, 154, 258.
        let tabs: Vec<Bounds<Pixels>> = (0..3)
            .map(|i| Bounds::new(point(px(i as f32 * 104.), px(5.)), size(px(100.), px(36.))))
            .collect();
        assert_eq!(Mode::List.turned(tabs[1]), tabs[1]);
        assert_eq!(
            Mode::Row.turned(tabs[1]),
            Bounds::new(point(px(5.), px(104.)), size(px(36.), px(100.)))
        );
        assert_eq!(Mode::Row.along(point(px(3.), px(7.))), point(px(7.), px(3.)));
        let turned: Vec<Bounds<Pixels>> = tabs.iter().map(|&b| Mode::Row.turned(b)).collect();
        // Its right edge (left + 100) past 154, the middle of the one to its right.
        assert_eq!(list_index(&turned, 0, px(54.)), 0);
        assert_eq!(list_index(&turned, 0, px(54.5)), 1);
        // Its left edge before 50, the middle of the first.
        assert_eq!(list_index(&turned, 2, px(50.)), 1);
        assert_eq!(list_index(&turned, 2, px(49.5)), 0);
    }

    #[test]
    fn a_grid_s_tile_goes_before_or_after_the_one_under_the_pointer_by_its_half() {
        let tile = |x: f32, y: f32, w: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(50.)));
        // A B C in a row, 10 apart; D as wide as the grid (320) below them; E below D.
        let rects = [
            tile(0., 0., 100.),
            tile(110., 0., 100.),
            tile(220., 0., 100.),
            tile(0., 60., 320.),
            tile(0., 120., 100.),
        ];
        let at = |from: usize, x: f32, y: f32| grid_index(&rects, from, point(px(x), px(y)), px(320.));
        // Over itself, its own place; over a gap or nothing, none new.
        assert_eq!(at(0, 50., 25.), Some(0));
        assert_eq!(at(0, 105., 25.), None);
        assert_eq!(at(0, 50., 300.), None);
        // A tile narrower than the grid by its left and right halves; counted with A taken out.
        assert_eq!(at(0, 159.5, 25.), Some(0));
        assert_eq!(at(0, 160., 25.), Some(1));
        assert_eq!(at(0, 300., 25.), Some(2));
        // One as wide as the grid by its upper and lower halves, wherever the pointer is across it.
        assert_eq!(at(0, 300., 84.5), Some(2));
        assert_eq!(at(0, 10., 85.), Some(3));
        // Dragged up from E.
        assert_eq!(at(4, 10., 25.), Some(0));
        assert_eq!(at(4, 60., 25.), Some(1));
        assert_eq!(at(4, 10., 100.), Some(4));
    }

    #[test]
    fn the_order_dragged_into_keeps_the_items_that_came_first_and_leaves_out_those_gone() {
        assert_eq!(
            previewed(&ids(&["a", "b", "c"]), &ids(&["c", "a", "b"])),
            ids(&["c", "a", "b"])
        );
        assert_eq!(
            previewed(&ids(&["n", "a", "c"]), &ids(&["c", "b", "a"])),
            ids(&["n", "c", "a"])
        );
        assert_eq!(moved(&ids(&["a", "b", "c"]), 0, 2), ids(&["b", "c", "a"]));
        assert_eq!(moved(&ids(&["a", "b", "c"]), 2, 0), ids(&["c", "a", "b"]));
    }

    #[test]
    fn a_drop_changes_the_order_only_where_it_is_not_the_one_had_the_item_stayed() {
        let drop = Dropped {
            list: (),
            id: "a".to_owned(),
            before: ids(&["a", "b", "c"]),
            order: ids(&["b", "a", "c"]),
        };
        assert_eq!(drop.next(&ids(&["a", "b", "c"])), Some(ids(&["b", "a", "c"])));
        // One that came meanwhile goes first, and one gone is left out.
        assert_eq!(drop.next(&ids(&["n", "a", "b"])), Some(ids(&["n", "b", "a"])));
        let back = Dropped {
            order: ids(&["a", "b", "c"]),
            ..drop
        };
        assert_eq!(back.next(&ids(&["a", "b", "c"])), None);
    }

    #[test]
    fn the_list_scrolls_near_its_ends_faster_nearer_the_edge() {
        let view = Bounds::new(point(px(0.), px(100.)), size(px(200.), px(400.)));
        assert_eq!(scroll_step(view, px(300.)), 0.);
        assert_eq!(scroll_step(view, px(156.)), 0.);
        assert_eq!(scroll_step(view, px(100.)), -SCROLL_SPEED);
        assert_eq!(scroll_step(view, px(128.)), -9.);
        assert_eq!(scroll_step(view, px(472.)), 9.);
        assert_eq!(scroll_step(view, px(520.)), SCROLL_SPEED);
        // A short list: within a quarter of it.
        let short = Bounds::new(point(px(0.), px(0.)), size(px(200.), px(80.)));
        assert_eq!(scroll_step(short, px(20.)), 0.);
        assert_eq!(scroll_step(short, px(10.)), -SCROLL_SPEED / 2.);
    }

    #[test]
    fn an_item_laid_out_elsewhere_slides_there_by_the_sort_spring_and_one_let_go_settles_from_where_it_showed() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let y = |place: &Place, ms: u64| f32::from(place.offset(at(ms)).y);
        let near = |got: f32, want: f32| (got - want).abs() < 1e-3;
        let down = |y: f32| point(px(0.), px(y));

        // Laid out 38 lower for another order: drawn where it was, it slides there as gasho-web's SORT_SPRING moves it.
        let place = Place::new(1, down(0.), t0).laid(2, down(38.), None, t0);
        let spring = Spring::SORT.set_off(-38., 0., 0.);
        assert_eq!(y(&place, 0), -38.);
        for ms in [16, 50, 100, 200, 300] {
            assert!(
                near(y(&place, ms), spring.value(ms as f32 / 1000.)),
                "{ms}ms: {}",
                y(&place, ms)
            );
        }
        assert!(place.moving(at(16)));
        assert!(!place.moving(t0 + spring.duration()));
        // Laid out elsewhere for the same order (the window or the sidebar changed size): there at once.
        let still = place.laid(2, down(60.), None, at(1000));
        assert_eq!(y(&still, 1000), 0.);
        assert!(!still.moving(at(1000)));

        // Dragged, it shows where it follows the pointer; let go one place lower, it settles from where it showed,
        // from rest, by the same spring.
        let dragged = still.laid(2, down(60.), Some(down(25.)), at(1000));
        assert_eq!(y(&dragged, 1010), 25.);
        let dropped = dragged.laid(3, down(98.), None, at(1010));
        let spring = Spring::SORT.set_off(-13., 0., 0.);
        assert_eq!(y(&dropped, 1010), -13.);
        assert!(near(y(&dropped, 1060), spring.value(0.05)));
        // Let go where it was: it settles back too.
        let back = dragged.laid(2, down(60.), None, at(1010));
        assert_eq!(y(&back, 1010), 25.);
        assert!(near(y(&back, 1060), Spring::SORT.set_off(25., 0., 0.).value(0.05)));
    }

    /// `ids` drawn anew, each 36 long and 2 from the one before it the way the items of `sorter` lie: a grid's as its
    /// only column.
    fn draw(sorter: &Sorter<()>, ids: &[String]) {
        sorter.drawing();
        let places = rows(&vec![36.; ids.len()]);
        let mut shared = sorter.shared.borrow_mut();
        for (id, place) in ids.iter().zip(places) {
            shared.places.insert(((), id.clone()), sorter.mode.turned(place));
        }
    }

    /// A sorter whose list `()` of `n` rows 36 high and 2 apart was laid out.
    fn laid_out(n: usize) -> Sorter<()> {
        let sorter = Sorter::new(Mode::List);
        draw(&sorter, &all(n));
        sorter
    }

    fn all(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("{i}")).collect()
    }

    #[test]
    fn a_press_drags_once_the_pointer_has_moved_four_px_and_the_item_follows_it_within_the_list() {
        let t0 = Instant::now();
        let mut sorter = laid_out(4);
        sorter.press((), "1", all(4), 0, point(px(10.), px(50.)));
        assert!(!sorter.pointer(point(px(10.), px(53.))));
        assert!(!sorter.dragging());
        assert!(sorter.pointer(point(px(10.), px(54.))));
        assert!(sorter.dragging() && sorter.lifted(&(), "1") && !sorter.lifted(&(), "0"));
        assert!(!sorter.frame(t0));
        // Grabbed 12 below its top (38): its top shows 12 above the pointer.
        let shown = |s: &Sorter<()>| s.shared.borrow().follow.as_ref().map(|(_, at)| f32::from(at.y));
        assert_eq!(shown(&sorter), Some(42.));
        assert_eq!(sorter.order(&()), Some(all(4).as_slice()));
        // Not above the first item, nor below the last.
        sorter.pointer(point(px(10.), px(-100.)));
        sorter.frame(t0);
        assert_eq!(shown(&sorter), Some(0.));
        assert_eq!(sorter.order(&()), Some(ids(&["1", "0", "2", "3"]).as_slice()));
        sorter.pointer(point(px(10.), px(900.)));
        // Not again within 60ms: the next frame is to look again.
        assert!(sorter.frame(t0 + Duration::from_millis(59)));
        assert_eq!(sorter.order(&()), Some(ids(&["1", "0", "2", "3"]).as_slice()));
        assert!(!sorter.frame(t0 + MOVE_INTERVAL));
        assert_eq!(shown(&sorter), Some(114.));
        assert_eq!(sorter.order(&()), Some(ids(&["0", "2", "3", "1"]).as_slice()));
        let dropped = sorter.release().expect("dragged");
        assert_eq!(dropped.order, ids(&["0", "2", "3", "1"]));
        assert_eq!(dropped.before, all(4));
        assert!(!sorter.dragging() && sorter.swallows_click());
        sorter.clicked();
        assert!(!sorter.swallows_click());
    }

    #[test]
    fn a_press_let_go_before_it_moved_is_a_click_and_esc_puts_the_order_back() {
        let t0 = Instant::now();
        let mut sorter = laid_out(3);
        sorter.press((), "0", all(3), 0, point(px(10.), px(10.)));
        sorter.pointer(point(px(12.), px(12.)));
        assert_eq!(sorter.release(), None);
        assert!(!sorter.swallows_click());
        assert!(!sorter.cancel());

        sorter.press((), "0", all(3), 0, point(px(10.), px(10.)));
        sorter.pointer(point(px(10.), px(80.)));
        sorter.frame(t0);
        assert_ne!(sorter.order(&()), Some(all(3).as_slice()));
        assert!(sorter.cancel());
        assert_eq!(sorter.order(&()), None);
        assert_eq!(sorter.release(), None);
        assert!(sorter.swallows_click());
    }

    #[test]
    fn an_item_does_not_go_above_the_first_place_it_can_go_to() {
        let t0 = Instant::now();
        let mut sorter = laid_out(4);
        sorter.press((), "2", all(4), 1, point(px(10.), px(80.)));
        sorter.pointer(point(px(10.), px(0.)));
        sorter.frame(t0);
        assert_eq!(sorter.order(&()), Some(ids(&["0", "2", "1", "3"]).as_slice()));
        // An item not laid out is not pressed.
        let mut sorter = laid_out(2);
        sorter.press((), "9", ids(&["0", "9"]), 0, point(px(10.), px(10.)));
        sorter.pointer(point(px(10.), px(80.)));
        assert!(!sorter.dragging());
    }

    /// How far along the way its items lie the one dragged shows.
    fn followed(sorter: &Sorter<()>) -> Option<f32> {
        let shared = sorter.shared.borrow();
        shared
            .follow
            .as_ref()
            .map(|(_, at)| f32::from(sorter.mode.along(*at).y))
    }

    const MODES: [Mode; 3] = [Mode::List, Mode::Row, Mode::Grid];

    // 4rtofl/Gasho.Epic#1524: a session ended elsewhere, or a worktree removed, while another item is held.
    #[test]
    fn an_item_gone_while_another_is_dragged_is_left_out_and_the_drag_goes_on_among_the_rest() {
        let t0 = Instant::now();
        // The pointer past the middle of 2, and how far 1 shows: a grid goes by where its tiles were as 1 was lifted.
        for (mode, over, shows) in [(Mode::List, 60., 50.), (Mode::Row, 60., 50.), (Mode::Grid, 100., 76.)] {
            let at = |y: f32| mode.along(point(px(10.), px(y)));
            let mut sorter = Sorter::new(mode);
            draw(&sorter, &all(4));
            sorter.press((), "1", all(4), 0, at(48.));
            sorter.pointer(at(54.));
            sorter.frame(t0);
            assert_eq!(sorter.order(&()), Some(all(4).as_slice()), "{mode:?}");

            draw(&sorter, &ids(&["1", "2", "3"]));
            sorter.pointer(at(over));
            assert!(!sorter.frame(t0), "{mode:?}");
            assert_eq!(followed(&sorter), Some(shows), "{mode:?}");
            assert_eq!(sorter.order(&()), Some(ids(&["2", "1", "3"]).as_slice()), "{mode:?}");

            // Another gone, and the button let go before the next frame.
            draw(&sorter, &ids(&["2", "1"]));
            let dropped = sorter.release().expect("dragged");
            assert_eq!(dropped.before, ids(&["1", "2"]), "{mode:?}");
            assert_eq!(dropped.order, ids(&["2", "1"]), "{mode:?}");
            // One that came meanwhile goes into the order now.
            assert_eq!(dropped.next(&ids(&["n", "1", "2"])), Some(ids(&["n", "2", "1"])));
        }
    }

    #[test]
    fn an_item_gone_between_the_press_and_the_lift_is_left_out_too() {
        for mode in MODES {
            let at = |y: f32| mode.along(point(px(10.), px(y)));
            let mut sorter = Sorter::new(mode);
            draw(&sorter, &all(4));
            sorter.press((), "1", all(4), 0, at(48.));
            draw(&sorter, &ids(&["1", "2", "3"]));
            sorter.pointer(at(60.));
            sorter.frame(Instant::now());
            assert_eq!(followed(&sorter), Some(50.), "{mode:?}");
            assert_eq!(sorter.order(&()), Some(ids(&["2", "1", "3"]).as_slice()), "{mode:?}");
        }
    }

    #[test]
    fn the_item_dragged_gone_ends_the_drag_and_nothing_is_dropped() {
        let t0 = Instant::now();
        for mode in MODES {
            // Let go once it was drawn again, or before.
            for drawn in [true, false] {
                let at = |y: f32| mode.along(point(px(10.), px(y)));
                let mut sorter = Sorter::new(mode);
                draw(&sorter, &all(4));
                sorter.press((), "1", all(4), 0, at(48.));
                sorter.pointer(at(100.));
                sorter.frame(t0);
                assert_eq!(
                    sorter.order(&()),
                    Some(ids(&["0", "2", "1", "3"]).as_slice()),
                    "{mode:?}"
                );

                draw(&sorter, &ids(&["0", "2", "3"]));
                if drawn {
                    sorter.pointer(at(90.));
                    assert!(!sorter.frame(t0 + MOVE_INTERVAL), "{mode:?}");
                    assert!(!sorter.dragging(), "{mode:?}");
                    assert_eq!(sorter.order(&()), None, "{mode:?}");
                    assert_eq!(followed(&sorter), None, "{mode:?}");
                }
                assert_eq!(sorter.release(), None, "{mode:?}, drawn: {drawn}");
                assert!(sorter.swallows_click(), "{mode:?}: the button was held for the drag");
            }
        }
    }

    // The headings of the sidebar's 「手で決めた状態」 are in its order and never laid out: taken for gone, they would
    // leave every row under the last of them.
    #[test]
    fn an_item_not_laid_out_yet_is_not_taken_for_one_gone() {
        let t0 = Instant::now();
        for mode in [Mode::List, Mode::Row] {
            let at = |y: f32| mode.along(point(px(10.), px(y)));
            let mut sorter = Sorter::new(mode);
            draw(&sorter, &all(2));
            sorter.press((), "1", all(3), 0, at(48.));
            sorter.pointer(at(20.));
            sorter.frame(t0);
            assert_eq!(sorter.order(&()), Some(all(3).as_slice()), "{mode:?}");
            // Once it is, the drag goes on with it, and it can go as any other.
            draw(&sorter, &all(3));
            sorter.frame(t0);
            assert_eq!(sorter.order(&()), Some(ids(&["1", "0", "2"]).as_slice()), "{mode:?}");
            draw(&sorter, &ids(&["1", "0"]));
            let dropped = sorter.release().expect("dragged");
            assert_eq!(dropped.order, ids(&["1", "0"]), "{mode:?}");
        }
    }

    #[test]
    fn a_press_after_esc_is_a_click_though_the_release_between_was_not_heard() {
        for mode in MODES {
            let at = |y: f32| mode.along(point(px(10.), px(y)));
            let mut sorter = Sorter::new(mode);
            draw(&sorter, &all(3));
            sorter.press((), "0", all(3), 0, at(10.));
            sorter.pointer(at(80.));
            sorter.frame(Instant::now());
            assert!(sorter.cancel());
            assert!(sorter.swallows_click(), "{mode:?}: the click of the button held");
            sorter.press((), "1", all(3), 0, at(48.));
            assert!(!sorter.swallows_click(), "{mode:?}");
            assert_eq!(sorter.release(), None, "{mode:?}");
            assert!(!sorter.swallows_click(), "{mode:?}");
        }
    }
}

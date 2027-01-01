// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The solids of a card, which a drag and the arrow keys turn. Their picture is drawn apart from the window
//! ([`gasho_gpui::reply_visual::model`]) and is shown over the conversation once it is there, as the drawings of
//! [`super::picture`] are: as they move, one as fine as is there in time for the next frame, and once they are still, a
//! fine one. The wheel stays the conversation's, and so does a finger that goes up or down; one that goes across turns
//! them.
//!
//! While they are held, they are looked at from where they were taken, also where a clock turns them; let go, they go
//! on from there. What is pressed is the nearest solid of the picture that is there.
//!
//! They are from left to right for every reader, and turned the same way by the mouse, a finger and the keys: also in a
//! card, and on a screen, that go from right to left.

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use g2rusl::Tree;
use g2rusl::tree::{Anchor, NodeId, Part, Press, Scene, Theme};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::cards::pace::{self, Pace};
use gasho_gpui::reply_visual::cards::scene::{self as solids, Made, Marked};
use gasho_gpui::reply_visual::model::draw::{Camera, Frame, View, draw, spread_colors};
use gpui::{
    Animation, AnyElement, App, BorderStyle, Bounds, ContentMask, Corners, CursorStyle, EntityId, FocusHandle,
    FontWeight, Hitbox, HitboxBehavior, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, RenderImage, Role, ScrollEvent, ScrollSource, SharedString, Task, TouchPhase, Window, canvas, div,
    point, prelude::*, px, quad, size, transparent_black,
};
use image::{Frame as ImageFrame, RgbaImage};
use web_time::Instant;

use super::STILL;
use super::card::{Card, Chase};
use super::controls;
use super::parts::{Palette, Ui, Way, in_window};
use super::picture::{Seat, one_line, wide, write};
use super::touch::stay;
use crate::ui::anim::{Motion, motion_reduced};
use crate::ui::conversation_pick::TextPicks;
use crate::ui::detail::place;
use crate::ui::focus_ring::focus_visible;

/// How long nothing of it changes before it is drawn finely.
const SETTLED: Duration = Duration::from_millis(120);
/// How long one that is behind what is to be seen is waited for as it moves, before a coarser one is drawn.
const LATE: Duration = Duration::from_millis(100);
/// How far the pointer goes before it turns them: up to there, it presses what is under it.
const SLIP: f32 = 3.;
/// How far a key turns them, as a drag of so many pixels: 10 degrees.
const BY_KEY: f32 = 17.45;
/// How far over and under its room a scene is drawn, where what is near goes out of it a little.
const OVER: f32 = 8.;
/// How often it is looked whether a picture is still of the conversation that is open.
const LOOK: Duration = Duration::from_secs(2);
/// The words of a mark, and the room around them.
const WORDS: f32 = 12.;
const AROUND: f32 = 5.;
const HIGH: f32 = 20.;

/// Where a scene is: the place its card is drawn at, as a reply may have it twice, and which of its scenes it is.
pub(super) type Key = (SharedString, usize);

/// A picture to be seen.
#[derive(Clone, PartialEq)]
struct Want {
    scene: Arc<Scene>,
    theme: Theme,
    view: View,
    /// How many of the screen's pixels it takes.
    size: [f32; 2],
}

/// The picture that is there.
struct Shown {
    want: Want,
    step: usize,
    made: Made,
}

/// The picture being drawn.
struct Drawing {
    want: Want,
    step: usize,
    /// It is the one of a still scene.
    fine: bool,
    began: Instant,
    /// Set once it is of no use, to stop it.
    unwanted: Arc<AtomicBool>,
    _drawing: Task<()>,
}

impl Drop for Drawing {
    fn drop(&mut self) {
        self.unwanted.store(true, Ordering::Relaxed);
    }
}

/// The button is down on it, or a finger that went across it.
struct Held {
    from: Point<Pixels>,
    /// The way it was looked at then.
    view: View,
    /// How far the pointer is from there, once that turns it.
    turned: Option<[f32; 2]>,
    /// What was under the pointer then.
    press: Option<Press>,
}

/// A scene as it is worked.
#[derive(Default)]
pub(super) struct Stage {
    /// How far it was turned by hand from the way its text says, in radians.
    by: [f32; 2],
    /// The way its text says, as it was drawn last.
    own: Option<View>,
    held: Option<Held>,
    /// A finger that moves went down on it.
    finger: bool,
    chase: Chase,
    want: Option<Want>,
    /// When what is to be seen changed last.
    changed: Option<Instant>,
    shown: Option<Shown>,
    /// What gpui draws [`Self::shown`] from.
    picture: Rc<RefCell<Option<Arc<RenderImage>>>>,
    drawing: Option<Drawing>,
    pace: Pace,
    /// The view it is drawn in, over the conversation.
    layer: Option<EntityId>,
    /// Gone once the conversation is drawn without it.
    placed: Weak<Of>,
    /// Kept by the window while it is drawn ([`stay`]).
    here: Weak<()>,
    /// It is looked now and then whether its picture is still needed.
    looked: bool,
    /// Whether the pointer was over something that is pressed.
    over: bool,
}

impl Stage {
    /// The way it is looked at now.
    fn view(&self) -> Option<View> {
        let own = self.own?;
        if let Some(held) = &self.held {
            return Some(held.turned.map_or(held.view, |by| held.view.turned(by)));
        }
        let by = View {
            yaw: own.yaw + self.by[0],
            pitch: own.pitch + self.by[1],
            ..own
        };
        // No further than from right over it.
        Some(by.turned([0.; 2]))
    }

    /// Has it looked at as `view` from now on.
    fn turn_to(&mut self, view: View) {
        if let Some(own) = self.own {
            self.by = [view.yaw - own.yaw, view.pitch - own.pitch];
        }
    }

    /// The button was let go: what it pressed, where it did not turn it.
    fn let_go(&mut self) -> Option<Press> {
        let view = self.view();
        let held = self.held.take()?;
        if let Some(view) = view {
            self.turn_to(view);
        }
        held.press.filter(|_| held.turned.is_none())
    }

    /// A finger that went down on it moved: whether it went across, which turns them and is not told to what is under
    /// them. gpui goes on with a finger that is lifted as it moves: that turns nothing.
    fn swiped(&mut self, event: &ScrollEvent) -> bool {
        self.finger |= event.touch_phase == TouchPhase::Started;
        let by = across(event);
        if by != 0.
            && self.finger
            && let Some(view) = self.view()
        {
            let held = self.held.get_or_insert(Held {
                from: event.position,
                view,
                turned: None,
                press: None,
            });
            held.turned.get_or_insert_default()[0] += by;
        }
        by != 0.
    }

    /// The finger was lifted, wherever it is: whether it went down on it.
    fn lifted(&mut self, event: &ScrollEvent) -> bool {
        if !std::mem::take(&mut self.finger) {
            return false;
        }
        if let Some(turned) = self.held.as_mut().and_then(|held| held.turned.as_mut()) {
            turned[0] += across(event);
        }
        self.let_go();
        true
    }

    /// Has it no longer held, as it was turned: where it was let go is not known, and so it presses nothing.
    fn leave(&mut self) {
        self.finger = false;
        self.let_go();
    }

    /// The way the picture that is there looks at its scene, how finely it is drawn, and how large it is.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn seen(&self) -> Option<(View, usize, [f32; 2])> {
        self.shown
            .as_ref()
            .map(|shown| (shown.want.view, shown.step, shown.want.size))
    }

    /// Whether the conversation has it, as it was drawn last.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_placed(&self) -> bool {
        self.placed.strong_count() > 0
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn has_picture(&self) -> bool {
        self.picture.borrow().is_some()
    }

    /// Whether a value of its is on its way.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_moving(&self) -> bool {
        self.chase.last.is_some()
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_settled(&self) -> bool {
        !self.is_moving()
            && self.drawing.is_none()
            && self.shown.as_ref().map(|shown| &shown.want) == self.want.as_ref()
    }
}

/// How far across a finger went, in pixels: gpui keeps it to the axis it went along first.
fn across(event: &ScrollEvent) -> f32 {
    event.delta.pixel_delta(px(1.)).x.into()
}

/// The scenes of `tree`, in order.
fn scenes(tree: &Tree) -> impl Iterator<Item = (usize, &Scene)> {
    tree.nodes.iter().enumerate().filter_map(|(id, node)| match &node.part {
        Part::Scene(scene) => Some((id, scene)),
        _ => None,
    })
}

/// Does `act` to the scene `key` of `card`.
fn with<T>(card: &Card, key: &Key, act: impl FnOnce(&mut Stage) -> T) -> T {
    act(card.scenes.borrow_mut().entry(key.clone()).or_default())
}

/// Has the scene `key` drawn again.
fn again(card: &Card, key: &Key, cx: &mut App) {
    if let Some(layer) = with(card, key, |stage| stage.layer) {
        cx.notify(layer);
    }
}

/// What is drawn of a scene apart from the window: its triangles and its picture, and how many seconds they took.
struct Drawn {
    made: Made,
    picture: RenderImage,
    seconds: f64,
}

fn drawn(want: &Want, frame: Frame, unwanted: &AtomicBool) -> Option<Drawn> {
    let began = Instant::now();
    let width = frame.width as f32 * want.view.zoom;
    let made = Made::new(&want.scene, want.theme, width);
    let mut pixels = draw(&made.model, want.view, frame, unwanted)?;
    if (frame.width as f32) < want.size[0] {
        spread_colors(&mut pixels, frame.width);
    }
    let picture = RgbaImage::from_raw(frame.width as u32, frame.height as u32, pixels)?;
    Some(Drawn {
        made,
        picture: RenderImage::new([ImageFrame::new(picture)]),
        seconds: began.elapsed().as_secs_f64(),
    })
}

/// Draws the picture `step` of `want`, in place of the one being drawn.
fn start(card: &Rc<Card>, key: &Key, stage: &mut Stage, want: Want, step: usize, fine: bool, cx: &mut App) {
    // The one before is stopped first, for the threads to be this one's.
    stage.drawing = None;
    let Some(frame) = pace::frame(want.size, step) else {
        return;
    };
    let unwanted = Arc::new(AtomicBool::new(false));
    let (to_draw, stopped) = (want.clone(), unwanted.clone());
    let drawing = cx
        .background_executor()
        .spawn(async move { drawn(&to_draw, frame, &stopped) });
    let (weak, of) = (Rc::downgrade(card), key.clone());
    let drawing = cx.spawn(async move |cx| {
        let drawn = drawing.await;
        cx.update(|cx| {
            if let Some(card) = weak.upgrade() {
                finish(&card, &of, drawn, cx);
            }
        });
    });
    stage.drawing = Some(Drawing {
        want,
        step,
        fine,
        began: cx.background_executor().now(),
        unwanted,
        _drawing: drawing,
    });
    if !stage.looked {
        stage.looked = true;
        look(card, key, stage.picture.clone(), cx);
    }
}

/// The picture that was being drawn is there: none where it could not be.
fn finish(card: &Card, key: &Key, drawn: Option<Drawn>, cx: &mut App) {
    let before = with(card, key, |stage| {
        let drawing = stage.drawing.take()?;
        let drawn = drawn?;
        if !drawing.fine {
            stage.pace.took(drawing.want.size, drawing.step, drawn.seconds);
        }
        stage.shown = Some(Shown {
            want: drawing.want.clone(),
            step: drawing.step,
            made: drawn.made,
        });
        stage.picture.replace(Some(Arc::new(drawn.picture)))
    });
    if let Some(before) = before {
        cx.drop_image(before, None);
    }
    again(card, key, cx);
}

/// Lets go of the `picture` of a scene once the conversation it is in is left: gpui keeps it until it is told.
fn look(card: &Rc<Card>, key: &Key, picture: Rc<RefCell<Option<Arc<RenderImage>>>>, cx: &App) {
    let (card, key) = (Rc::downgrade(card), key.clone());
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOK).await;
            let done = cx.update(|cx| {
                let card = card.upgrade();
                if let Some(card) = &card {
                    let open = card.is_open(cx);
                    let needed = with(card, &key, |stage| {
                        let needed = open && stage.placed.strong_count() > 0;
                        if !needed {
                            stage.drawing = None;
                            stage.shown = None;
                            stage.leave();
                            stage.looked = false;
                        }
                        needed
                    });
                    if needed {
                        return false;
                    }
                }
                let picture = picture.take();
                if let Some(picture) = picture {
                    cx.drop_image(picture, None);
                }
                true
            });
            if done {
                return;
            }
        }
    })
    .detach();
}

/// A mark ready to be painted.
struct Mark {
    text: SharedString,
    opacity: f32,
    at: Point<Pixels>,
    /// The ground of its words.
    bounds: Bounds<Pixels>,
    /// It is pressed: whether what it sets is set.
    on: Option<bool>,
}

/// What is pressed in a scene, where it is on the screen: its presses, and the box each is seen in.
struct Presses {
    each: Vec<(Press, Option<Bounds<Pixels>>)>,
    /// The words that are pressed, over the solids.
    marks: Vec<(usize, Bounds<Pixels>)>,
}

impl Presses {
    /// Which of them is at `at`: words, then the nearest solid, and beside those, one that is smaller than is pressed
    /// with ease.
    fn at(&self, stage: &Stage, picture: Bounds<Pixels>, at: Point<Pixels>) -> Option<usize> {
        if self.each.is_empty() {
            return None;
        }
        if let Some((press, _)) = self.marks.iter().rev().find(|(_, bounds)| bounds.contains(&at)) {
            return Some(*press);
        }
        let shown = stage.shown.as_ref()?;
        let camera = Camera::new(shown.want.view, [picture.size.width.into(), picture.size.height.into()]);
        let on_picture = at - picture.origin;
        if let Some(solid) = shown.made.at(&camera, [on_picture.x.into(), on_picture.y.into()]) {
            return solid;
        }
        let far = |bounds: &Bounds<Pixels>| (bounds.center() - at).magnitude();
        (self.each.iter().enumerate())
            .filter_map(|(i, (_, bounds))| Some((i, (*bounds)?)))
            .filter(|(_, bounds)| is_small(bounds) && bounds.contains(&at))
            .min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
            .map(|(i, _)| i)
    }
}

/// Whether what is in `bounds` is about as small as is pressed at least: around a larger one, its box is not it.
fn is_small(bounds: &Bounds<Pixels>) -> bool {
    /// Twice that.
    const SMALL: f32 = 48.;
    bounds.size.width.max(bounds.size.height) <= px(SMALL)
}

/// A frame of a scene, ready to be painted.
struct Ready {
    /// And where it is.
    picture: Option<(Arc<RenderImage>, Bounds<Pixels>)>,
    /// Where one of what is to be seen is.
    at: Bounds<Pixels>,
    marks: Vec<Mark>,
    presses: Rc<Presses>,
    hitbox: Option<Hitbox>,
}

/// What a scene is drawn with.
struct Of {
    card: Rc<Card>,
    key: Key,
    colors: Palette,
    /// How far out of its room it is drawn, to the sides and up and down: to the card's edges, and [`OVER`].
    over: Point<Pixels>,
    /// Where the rest of the card is beside it: it does not go out there.
    rest: Option<Rest>,
    picks: TextPicks,
    /// Its focus and those of what is pressed in it, in the order of the text.
    focus: Option<FocusHandle>,
    stops: Vec<Option<FocusHandle>>,
}

/// The side of a scene the rest of its card is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rest {
    Left,
    Right,
}

impl Rest {
    /// Of a card that goes `way`, whose picture is before the rest where they are `beside` each other.
    pub(super) fn of(beside: bool, way: Way) -> Option<Self> {
        beside.then(|| match way {
            Way::Screen if i18n::reads_right_to_left() => Self::Left,
            Way::Screen | Way::FromLeft => Self::Right,
        })
    }
}

/// `drawn`, which goes out of its `frame`, up to that at the side of the `rest`.
pub(super) fn up_to_rest(drawn: Bounds<Pixels>, frame: Bounds<Pixels>, rest: Option<Rest>) -> Bounds<Pixels> {
    let (mut left, mut right) = (drawn.left(), drawn.right());
    match rest {
        Some(Rest::Left) => left = frame.left(),
        Some(Rest::Right) => right = frame.right(),
        None => {}
    }
    Bounds::from_corners(point(left, drawn.top()), point(right, drawn.bottom()))
}

/// `bounds` with its edges on pixels of the screen, and how many of those it takes.
fn on_pixels(bounds: Bounds<Pixels>, scale: f32) -> (Bounds<Pixels>, [f32; 2]) {
    let whole = |at: Pixels| (f32::from(at) * scale).round();
    let (left, top) = (whole(bounds.left()), whole(bounds.top()));
    let (wide, high) = (whole(bounds.right()) - left, whole(bounds.bottom()) - top);
    let on = Bounds::new(
        point(px(left / scale), px(top / scale)),
        size(px(wide / scale), px(high / scale)),
    );
    (on, [wide, high])
}

/// Where in `room` a picture of `size` pixels is, which may have been drawn for a room of another shape: as wide, as
/// that is what the solids are as large by, and in its middle.
pub(super) fn in_shape(room: Bounds<Pixels>, [wide, high]: [f32; 2]) -> Bounds<Pixels> {
    let size = size(room.size.width, room.size.width * (high / wide.max(1.)));
    Bounds::centered_at(room.center(), size)
}

/// What is shown of a picture of so many pixels that is at `place`: all but the outermost of them. gpui keeps the
/// pictures side by side, and where one is drawn larger than it is, its edge is mixed with the one beside it.
pub(super) fn inside(place: Bounds<Pixels>, [wide, high]: [f32; 2]) -> Bounds<Pixels> {
    let pixel = point(place.size.width / wide, place.size.height / high);
    Bounds::from_corners(place.origin + pixel, place.bottom_right() - pixel)
}

fn ready(of: &Of, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Option<Ready> {
    let (card, key) = (&of.card, &of.key);
    let tree = card.tree();
    let (_, scene) = scenes(&tree).nth(key.1)?;
    let room = Bounds::from_corners(bounds.origin - of.over, bounds.bottom_right() + of.over);
    let now = cx.background_executor().now();
    let at_once = card.is_running() || motion_reduced(cx) || !window.is_window_active();
    let mut stages = card.scenes.borrow_mut();
    let stage = stages.entry(key.clone()).or_default();
    stage.layer = Some(window.current_view());
    let sent = card.is_sent();

    let mut scene = scene.clone();
    let moving = stage.follow(&mut scene, at_once, now);
    let own = solids::view(&scene, [0.; 2]);
    stage.own = Some(own);
    // Where it was not drawn meanwhile, nothing here heard of what held it being let go.
    let name = SharedString::from(format!("{}-g2-solids-{}-here", key.0, key.1));
    let here: Rc<()> = stay(name, window);
    let came = !std::ptr::eq(stage.here.as_ptr(), Rc::as_ptr(&here));
    if came {
        stage.here = Rc::downgrade(&here);
    }
    if sent || came {
        stage.leave();
    }
    let (at, size) = on_pixels(room, window.scale_factor());
    let view = View {
        zoom: bounds.size.width / at.size.width.max(px(1.)),
        ..stage.view()?
    };
    let want = Want {
        scene: Arc::new(scene),
        theme: of.colors.theme,
        view,
        size,
    };
    if stage.want.as_ref() != Some(&want) {
        stage.want = Some(want.clone());
        stage.changed = Some(now);
    }
    let since = stage.changed.map_or(SETTLED, |at| now.saturating_duration_since(at));
    let settled = since >= SETTLED;
    let step = if settled {
        stage.pace.still(size)
    } else {
        stage.pace.moving()
    };
    let there = (stage.shown.as_ref()).is_some_and(|shown| shown.want == want && shown.step <= step);
    let mut starts = !there;
    if !there && let Some(drawing) = &stage.drawing {
        let late = now.saturating_duration_since(drawing.began);
        starts = drawing.want != want && (drawing.fine || late > LATE && drawing.step < pace::COARSEST);
        if starts && !drawing.fine {
            let (size, step) = (drawing.want.size, drawing.step);
            stage.pace.took(size, step, late.as_secs_f64());
        }
    }
    if starts {
        let step = if settled { step } else { stage.pace.moving() };
        start(card, key, stage, want, step, settled, cx);
    }
    if moving || !settled {
        window.request_animation_frame();
    }

    // What is written and pressed is where the picture that is there has it.
    let hitbox = (!sent).then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal));
    let (mut marks, mut presses) = (Vec::new(), Vec::new());
    let mut pressed_marks = Vec::new();
    if let Some(shown) = &stage.shown {
        let scene = &shown.want.scene;
        let view = View {
            zoom: 1.,
            ..shown.want.view
        };
        let seat = Seat::within(bounds, (scene.width, scene.height));
        let of_press = solids::presses(scene);
        for marked in solids::marks(scene, view) {
            let press = marked.press.and_then(|press| of_press.get(press));
            let mark = Mark::new(&marked, press.map(|press| press.on), &seat, bounds);
            if let Some(press) = marked.press {
                pressed_marks.push((press, mark.bounds));
            }
            marks.push(mark);
        }
        if !sent {
            let boxes = solids::around(scene, view).into_iter();
            presses = (of_press.into_iter().cloned())
                .zip(boxes.map(|around| Some(seat.bounds(around?.map(f64::from)))))
                .collect();
        }
    }
    let presses = Presses {
        each: presses,
        marks: pressed_marks,
    };
    stage.over = hitbox.as_ref().is_some_and(|hitbox| hitbox.is_hovered(window))
        && presses.at(stage, at, window.mouse_position()).is_some();
    let place = match &stage.shown {
        Some(shown) if shown.want.size != size => in_shape(at, shown.want.size),
        _ => at,
    };
    Some(Ready {
        picture: stage.picture.borrow().clone().map(|picture| (picture, place)),
        at,
        marks,
        presses: Rc::new(presses),
        hitbox,
    })
}

impl Stage {
    /// Has the numbers of `scene` as they are on their way to where they are set. Whether they still are.
    fn follow(&mut self, scene: &mut Scene, at_once: bool, now: Instant) -> bool {
        let mut numbers = Vec::new();
        solids::numbers(scene, &mut |n| numbers.push(*n));
        let (kind, chase) = (solids::kind(scene), &mut self.chase);
        let moving = if at_once {
            chase.follow.jump(kind, &numbers);
            false
        } else {
            let seconds = (chase.last).map_or(0., |last| now.saturating_duration_since(last).as_secs_f64());
            chase.follow.go(kind, &numbers, seconds.min(0.1))
        };
        chase.last = moving.then_some(now);
        if moving {
            let mut shown = chase.follow.shown().iter();
            solids::numbers(scene, &mut |n| *n = shown.next().copied().unwrap_or(*n));
        }
        moving
    }
}

impl Mark {
    fn new(marked: &Marked, on: Option<bool>, seat: &Seat, room: Bounds<Pixels>) -> Self {
        let text = one_line(&marked.text);
        let words = [wide(&text) as f32 * WORDS + 2. * AROUND, HIGH];
        let at = seat.at((marked.at[0].into(), marked.at[1].into()));
        let on_room = at - room.origin;
        let inside = [room.size.width.into(), room.size.height.into()];
        let [left, top] = solids::beside([on_room.x.into(), on_room.y.into()], words, inside);
        Self {
            text,
            opacity: marked.opacity,
            at,
            bounds: Bounds::new(room.origin + point(px(left), px(top)), size(px(words[0]), px(words[1]))),
            on,
        }
    }

    fn paint(&self, colors: &Palette, window: &mut Window, cx: &mut App) {
        /// How far from its middle the dot of a mark goes.
        const DOT: f32 = 3.;
        if self.opacity <= 0. {
            return;
        }
        let tint = |color: gpui::Hsla| color.opacity(self.opacity);
        let half = point(px(DOT), px(DOT));
        window.paint_quad(quad(
            Bounds::from_corners(self.at - half, self.at + half),
            px(DOT),
            tint(colors.ink),
            px(1.),
            tint(colors.ground),
            BorderStyle::Solid,
        ));
        let (ground, ink, edge) = match self.on {
            None => (colors.ground.opacity(0.72), colors.ink, None),
            Some(false) => (colors.ground, colors.ink, Some(colors.soft)),
            Some(true) => (colors.ink, colors.ground, Some(colors.soft)),
        };
        window.paint_quad(quad(
            self.bounds,
            px(6.),
            tint(ground),
            px(if edge.is_some() { 1. } else { 0. }),
            edge.map_or(transparent_black(), tint),
            BorderStyle::Solid,
        ));
        write(
            &self.text,
            self.bounds.center(),
            px(WORDS),
            FontWeight::MEDIUM,
            tint(ink),
            Anchor::Center,
            window,
            cx,
        );
    }
}

fn paint(of: &Rc<Of>, ready: Ready, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    if let Some((picture, place)) = ready.picture {
        // One the GPU does not take is not shown: the rest of the card goes on.
        let pixels = picture.size(0);
        let within = inside(place, [pixels.width.0 as f32, pixels.height.0 as f32]).intersect(&ready.at);
        let within = up_to_rest(within, bounds, of.rest);
        (window.paint_image(within, place, Corners::default(), picture, 0, false)).ok();
    }
    // Words may be wider than the frame.
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for mark in &ready.marks {
            mark.paint(&of.colors, window, cx);
        }
    });
    let ring = |focus: &Option<FocusHandle>, bounds: Bounds<Pixels>, window: &mut Window| {
        if focus.as_ref().is_some_and(|focus| focus_visible(focus, window, cx)) {
            window.paint_quad(quad(
                bounds.dilate(px(2.)),
                px(8.),
                transparent_black(),
                px(2.),
                of.colors.accent,
                BorderStyle::Solid,
            ));
        }
    };
    ring(&of.focus, bounds, window);
    for ((_, around), focus) in ready.presses.each.iter().zip(&of.stops) {
        // Around what is seen of it.
        if let Some(around) = around.map(|around| around.intersect(&bounds))
            && !around.is_empty()
        {
            ring(focus, around, window);
        }
    }
    let Some(hitbox) = ready.hitbox else {
        return;
    };
    let cursor = with(&of.card, &of.key, |stage| match &stage.held {
        Some(held) if held.turned.is_some() => CursorStyle::ClosedHand,
        _ if stage.over => CursorStyle::PointingHand,
        _ => CursorStyle::OpenHand,
    });
    window.set_cursor_style(cursor, &hitbox);

    let (down, on, presses, at) = (of.clone(), hitbox.clone(), ready.presses.clone(), ready.at);
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if !phase.bubble() || event.button != MouseButton::Left || !on.is_hovered(window) {
            return;
        }
        down.picks.hold(in_window(event.position, window));
        with(&down.card, &down.key, |stage| {
            let press = presses.at(stage, at, event.position);
            stage.held = stage.view().map(|view| Held {
                from: event.position,
                view,
                turned: None,
                press: press.and_then(|press| Some(presses.each.get(press)?.0.clone())),
            });
        });
        again(&down.card, &down.key, cx);
    });
    let (moved, presses, to_swipe) = (of.clone(), ready.presses, hitbox.clone());
    // Wherever in the window the pointer goes while they are held.
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if !phase.capture() {
            return;
        }
        let is_over = hitbox.is_hovered(window);
        let changed = with(&moved.card, &moved.key, |stage| {
            let Some(held) = &mut stage.held else {
                return stage.over != (is_over && presses.at(stage, at, event.position).is_some());
            };
            // Let go where the window did not hear of it.
            if event.pressed_button != Some(MouseButton::Left) {
                stage.let_go();
                return true;
            }
            let by = event.position - held.from;
            if held.turned.is_some() || by.magnitude() > f64::from(SLIP) {
                held.turned = Some([by.x.into(), by.y.into()]);
                return true;
            }
            false
        });
        if changed {
            again(&moved.card, &moved.key, cx);
        }
    });
    let swiped = of.clone();
    window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
        if event.source != ScrollSource::Touch {
            return;
        }
        if phase.bubble() {
            let is_over = to_swipe.is_hovered_at(event.position, window);
            if is_over && with(&swiped.card, &swiped.key, |stage| stage.swiped(event)) {
                cx.stop_propagation();
                again(&swiped.card, &swiped.key, cx);
            }
        } else if matches!(event.touch_phase, TouchPhase::Ended | TouchPhase::Cancelled)
            && with(&swiped.card, &swiped.key, |stage| stage.lifted(event))
        {
            again(&swiped.card, &swiped.key, cx);
        }
    });
    let up = of.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if !phase.capture() || event.button != MouseButton::Left {
            return;
        }
        let (was_held, press) = with(&up.card, &up.key, |stage| (stage.held.is_some(), stage.let_go()));
        if let Some(press) = press {
            (up.card).change(cx, |state| state.press(&press.name, press.value.clone()));
        }
        if was_held {
            again(&up.card, &up.key, cx);
        }
    });
}

/// The way an arrow key turns them, as a drag to the right and down.
fn by_key(event: &KeyDownEvent) -> Option<[f32; 2]> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    Some(match event.keystroke.key.as_str() {
        "left" => [-BY_KEY, 0.],
        "right" => [BY_KEY, 0.],
        "up" => [0., -BY_KEY],
        "down" => [0., BY_KEY],
        _ => return None,
    })
}

pub(super) fn scene(ui: &Ui, id: NodeId, scene: &Scene) -> AnyElement {
    let order = scenes(&ui.tree).take_while(|(at, _)| *at < id as usize).count();
    let key: Key = (SharedString::from(ui.key.to_owned()), order);
    let (w, h) = (scene.width.max(1.) as f32, scene.height.max(1.) as f32);
    let high = h * (ui.room.get() / w).max(0.01);
    let bounds = Bounds::new(Point::default(), size(px(ui.room.get()), px(high)));

    let (name, selector) = ui.id(&format!("scene-{order}"));
    let whole = ui.mark(div().id(name.clone()), selector).absolute().inset_0();
    let stop = (!ui.sent).then(|| ui.md.stops.stop(name, ui.md.cx));
    let whole = whole
        .role(Role::Image)
        .aria_label(SharedString::from(scene.label.to_string()));
    let whole = match &stop {
        None => whole,
        Some(stop) => {
            let (card, key) = (ui.card.clone(), key.clone());
            (stop.drawn(whole).track_focus(&stop.focus)).on_key_down(move |event: &KeyDownEvent, _, cx| {
                let Some(by) = by_key(event) else { return };
                with(&card, &key, |stage| {
                    if stage.held.is_none()
                        && let Some(view) = stage.view()
                    {
                        stage.turn_to(view.turned(by));
                    }
                });
                again(&card, &key, cx);
                cx.stop_propagation();
            })
        }
    };

    // Where the keys come to what is pressed: as it was drawn last.
    let by = with(ui.card, &key, |stage| stage.by);
    let seat = Seat::within(bounds, (scene.width, scene.height));
    let around = solids::around(scene, solids::view(scene, by));
    let mut stops = Vec::new();
    let mut presses = Vec::new();
    for (i, (press, around)) in solids::presses(scene).into_iter().zip(around).enumerate() {
        let Some(around) = around else {
            stops.push(None);
            continue;
        };
        let around = seat.bounds(around.map(f64::from)).intersect(&bounds);
        let (control, focus) = controls::press(ui, press, i);
        stops.push(Some(focus));
        let control = control
            .absolute()
            .left(around.left())
            .top(around.top())
            .w(around.size.width.max(px(1.)))
            .h(around.size.height.max(px(1.)));
        presses.push(control.into_any_element());
    }

    // One in another part is cut at its frame: what is around it there may be as close as its text says.
    let outer = gasho_gpui::reply_visual::cards::layout::card(&ui.tree).is_some_and(|card| card.children.contains(&id));
    let of = Rc::new(Of {
        card: ui.card.clone(),
        key,
        colors: ui.colors,
        over: if outer {
            point(px(ui.edge), px(OVER))
        } else {
            Point::default()
        },
        rest: Rest::of(ui.beside, ui.way),
        picks: ui.md.picks.clone(),
        focus: stop.map(|stop| stop.focus),
        stops,
    });
    with(ui.card, &of.key, |stage| stage.placed = Rc::downgrade(&of));
    let (sent, name) = (ui.sent, SharedString::from(format!("{}-g2-solids-{order}", ui.key)));
    let drawing = Motion::new(name, Animation::new(STILL), move |_| {
        let (to_ready, to_paint) = (of.clone(), of.clone());
        let drawn = canvas(
            move |bounds, window, cx| ready(&to_ready, bounds, window, cx),
            move |bounds, ready, window, cx| {
                if let Some(ready) = ready {
                    paint(&to_paint, ready, bounds, window, cx);
                }
            },
        )
        .size_full();
        // Over the conversation, it is out of the card, and out of what is from left to right there.
        Way::FromLeft.drawn(
            div()
                .size_full()
                .when(sent, |drawing| drawing.opacity(0.5))
                .child(drawn),
        )
    })
    .reduced_to(1.);
    // A card is laid out before it is known how wide it is: there is no room yet to draw them for.
    let layer = (ui.room.get() > 0.).then(|| div().absolute().inset_0().child(place(drawing, ui.md.layer)));
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            // Its parts that are pressed are where it is drawn.
            Way::FromLeft.drawn(
                div()
                    .relative()
                    .w_full()
                    .h(px(high))
                    .child(whole)
                    .children(layer)
                    .children(presses),
            ),
        )
        .children(controls::omitted(ui, scene.omitted))
        .into_any_element()
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text of Markdown wrapped as one, as gasho-web draws the inline parts of `components/markdown.tsx` in its lines:
//! inline code in the monospaced font on a rounded ground, and links that open, underlined until the pointer is over
//! them, or underlined in dots when they must not open. Parts with a `title` say it once the pointer rests on them.
//! Its links can be controls the keys come to, as a browser's `<a>` ([`RichText::keys`]). A link to an issue or a pull
//! request opens its card, as gasho-web's Peek Card opens, once the pointer rests on it or the keys bring the focus to
//! it ([`RichText::peeks`], 4rtofl/Gasho.Epic#1156).

use crate::ui::theme::{HIGHLIGHT, rgb, shadow};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::{Rc, Weak};
use std::time::Duration;

use egpui::motion::{self, Easing, Spring};
use gasho_gpui::state::GitHubRefKey;
use gpui::{
    Anchor, AnyElement, AnyTooltip, AnyView, App, AvailableSpace, Bounds, ContentMask, CursorStyle, DispatchPhase,
    Element, ElementId, EntityId, FocusHandle, Global, GlobalElementId, HighlightStyle, Hitbox, HitboxBehavior,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, ScrollEvent, SharedString, StatefulInteractiveElement, Styled,
    StyledText, Task, TextAlign, TextLayout, TextRun, TextStyle, Window, anchored, deferred, div, fill, font, point,
    px, relative, rgba, size,
};
use web_time::Instant;

use super::anim::motion_reduced;
use super::focus_ring::{focus_visible, paint_link_ring};
use super::fonts::cjk_in_sans;
use super::tab_stops::{LINK_KEYS, Stop};
use super::theme::{FOREGROUND, MONO, MUTED_FG, RADIUS_MD, RADIUS_XL, SUBTLE_FG, SURFACE_RAISED, border, css_shadow};
use super::tooltip;

/// The room on each side of inline code (`px-1.5`): a thin and a four-per-em space, 6px at 14px. A run's font size
/// cannot change inside a text in GPUI, so its padding is spaces in the text.
pub const CODE_ROOM: &str = "\u{2009}\u{2005}";

/// [`CODE_ROOM`] before and after inline code in a text with letters read from the right, with the marks that keep the
/// code from left to right in it: `f()` would have its brackets on the left. Where the code ends a line, its last mark
/// but one keeps the room on its right: spaces at the end of a line go to where the line ends (rule L1 of UAX #9).
pub const CODE_OPEN: &str = "\u{2066}\u{2009}\u{2005}";
pub const CODE_CLOSE: &str = "\u{2009}\u{2005}\u{200e}\u{2069}";

/// What is drawn before and after inline code in a text, `from_right` with letters read from the right.
pub(super) fn code_rooms(from_right: bool) -> (&'static str, &'static str) {
    if from_right {
        (CODE_OPEN, CODE_CLOSE)
    } else {
        (CODE_ROOM, CODE_ROOM)
    }
}

/// The room above and under inline code (`py-0.5`).
const CODE_ROOM_Y: f32 = 2.;

/// A text and how its parts are drawn.
#[derive(Debug, Default, PartialEq)]
pub struct Inlines {
    pub text: SharedString,
    /// The parts not drawn as the text around them, in order and apart.
    pub pieces: Vec<Piece>,
    /// Inline code with its room, on a rounded ground.
    pub grounds: Vec<Range<usize>>,
    pub links: Vec<Link>,
    /// Links that do not open, underlined in dots (`decoration-dotted`).
    pub dotted: Vec<Range<usize>>,
    /// The dots are in the muted color (`decoration-muted-foreground`, in a card of a reply), not neutral-500.
    pub muted_decoration: bool,
    /// The parts with a `title`, in order and apart.
    pub titles: Vec<Title>,
}

/// A part of the text and its `title`, which the browser shows once the pointer rests on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Title {
    pub range: Range<usize>,
    pub text: SharedString,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub range: Range<usize>,
    pub style: HighlightStyle,
    /// In the monospaced font: inline code.
    pub mono: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub range: Range<usize>,
    /// What a click opens: none for a relative reference, which is drawn as a link and opens nothing here.
    pub href: Option<SharedString>,
    /// Underlined in the text's own color while the pointer is over it (`hover:decoration-current`).
    pub hover_underline: bool,
    /// The issue or pull request it is to: its card opens once the pointer rests on it ([`RichText::peeks`]).
    pub peek: Option<GitHubRefKey>,
}

/// What the card of a number holds now: its skeleton until it is read.
pub type PeekContent = Rc<dyn Fn(&GitHubRefKey, &mut Window, &mut App) -> AnyElement>;
/// A card opened: the numbers to read, its own first, then the others of the text.
pub type PeekOpened = Rc<dyn Fn(Vec<GitHubRefKey>, &mut App)>;

/// Takes a link pressed, by its `href`, in place of its URL being opened: whether it does.
pub type Follow = Rc<dyn Fn(&str, &mut App) -> bool>;

/// Opens the link to `href`, unless `follow` takes it.
fn open_link(href: &str, follow: Option<&Follow>, cx: &mut App) {
    if !follow.is_some_and(|follow| follow(href, cx)) {
        cx.open_url(href);
    }
}

/// The cards of a text's links to issues and pull requests ([`Link::peek`]).
#[derive(Clone)]
pub struct Peeks {
    pub content: PeekContent,
    pub opened: PeekOpened,
}

/// How long the pointer rests on a number before its card opens (the Peek Card's `delay`).
const PEEK_DELAY: Duration = Duration::from_millis(200);
/// How long the card stays once the pointer left the number or the card, for it to go from one to the other.
const PEEK_LEAVE: Duration = Duration::from_millis(120);
/// The card's width.
const PEEK_WIDTH: f32 = 320.;
/// The room between the number and the card (`mt-2`, `mb-2`), and the least from the window's sides.
const PEEK_GAP: f32 = 8.;
/// The room under the number the card opens below in, unless there is more above.
const PEEK_ROOM_BELOW: f32 = 180.;
/// How long it goes (framer-motion's `{ duration: 0.12 }`), and how far it comes from and at what scale.
const PEEK_EXIT: f32 = 0.12;
const PEEK_TRAVEL: f32 = 6.;
const PEEK_SCALE: f32 = 0.96;

/// A text's card, open or going.
#[derive(Default)]
struct PeekState {
    /// The link whose card is open.
    open: Option<usize>,
    /// It was opened by the focus coming to its link: it closes as the focus goes.
    by_focus: bool,
    opened_at: Option<Instant>,
    /// The card going, of this link, since then.
    closing: Option<(usize, Instant)>,
    /// What waits: the link to open, or the card to close (none).
    waiting: Option<Option<usize>>,
    /// Dropped, it no longer waits.
    wait: Option<Task<()>>,
    /// The pointer is over the card.
    on_card: bool,
    /// The pointer is over the open card's link.
    on_link: bool,
    /// The link of the text that had the focus when it was last drawn: the focus coming to a number opens its card,
    /// and going from it closes the card it opened.
    focus: Option<usize>,
}

impl PeekState {
    fn open_now(&mut self, link: usize, by_focus: bool, now: Instant) {
        if self.open != Some(link) {
            self.opened_at = Some(now);
        }
        self.open = Some(link);
        self.by_focus = by_focus;
        // Opened by the pointer, it is on the number.
        self.on_link = !by_focus;
        self.closing = None;
        self.waiting = None;
        self.wait = None;
    }

    fn close_now(&mut self, now: Instant) {
        if let Some(link) = self.open.take() {
            self.closing = Some((link, now));
        }
        self.by_focus = false;
        self.on_card = false;
        self.on_link = false;
        self.waiting = None;
        self.wait = None;
    }
}

/// The card open in the window, which Esc closes ([`close_card`]).
#[derive(Default)]
struct OpenCard(Option<(Weak<RefCell<PeekState>>, EntityId)>);

impl Global for OpenCard {}

/// Closes the card of a number open in the window: whether there was one (Esc closes it before what else it does).
pub(super) fn close_card(cx: &mut App) -> bool {
    let Some((state, view)) = cx.try_global::<OpenCard>().and_then(|open| open.0.clone()) else {
        return false;
    };
    cx.set_global(OpenCard(None));
    let Some(state) = state.upgrade() else {
        return false;
    };
    let now = cx.background_executor().now();
    let mut state = state.borrow_mut();
    if state.open.is_none() {
        return false;
    }
    state.close_now(now);
    cx.notify(view);
    true
}

/// Its own number first, then the text's others, each once.
fn peek_keys(inlines: &Inlines, first: usize) -> Vec<GitHubRefKey> {
    let mut keys: Vec<GitHubRefKey> = inlines
        .links
        .get(first)
        .and_then(|l| l.peek.clone())
        .into_iter()
        .collect();
    for key in inlines.links.iter().filter_map(|l| l.peek.as_ref()) {
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }
    keys
}

/// Opens the card of `link` now, and asks for its numbers: not once the Viewer lies over the text, which it would be drawn
/// over.
fn open_peek(
    state: &Rc<RefCell<PeekState>>,
    link: usize,
    by_focus: bool,
    (inlines, peeks, view): (&Inlines, &Peeks, EntityId),
    cx: &mut App,
) {
    if tooltip::is_covered(cx) {
        return;
    }
    let now = cx.background_executor().now();
    state.borrow_mut().open_now(link, by_focus, now);
    cx.set_global(OpenCard(Some((Rc::downgrade(state), view))));
    let keys = peek_keys(inlines, link);
    let opened = peeks.opened.clone();
    cx.defer(move |cx| opened(keys, cx));
    cx.notify(view);
}

/// After `delay`, opens the card of `link`, or closes the card (`None`) unless the pointer is on it or its link.
fn peek_after(
    state: &Rc<RefCell<PeekState>>,
    then: Option<usize>,
    delay: Duration,
    (inlines, peeks, view): (Rc<Inlines>, Peeks, EntityId),
    window: &mut Window,
    cx: &mut App,
) {
    if state.borrow().waiting == Some(then) {
        return;
    }
    let target = Rc::downgrade(state);
    let wait = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(|_, cx| {
            let Some(state) = target.upgrade() else {
                return;
            };
            let waited = state.borrow_mut().waiting.take();
            if waited != Some(then) {
                return;
            }
            match then {
                Some(link) => open_peek(&state, link, false, (&inlines, &peeks, view), cx),
                None => {
                    let staying = {
                        let state = state.borrow();
                        state.on_card || state.on_link || state.by_focus
                    };
                    if !staying {
                        let now = cx.background_executor().now();
                        state.borrow_mut().close_now(now);
                        cx.notify(view);
                    }
                }
            }
        })
        .ok();
    });
    let mut state = state.borrow_mut();
    state.waiting = Some(then);
    state.wait = Some(wait);
}

pub fn rich_text(id: impl Into<ElementId>, inlines: Rc<Inlines>) -> RichText {
    RichText {
        id: id.into(),
        styled: StyledText::new(inlines.text.clone()),
        inlines,
        stops: Vec::new(),
        outline: false,
        follow: None,
        peeks: None,
    }
}

pub struct RichText {
    id: ElementId,
    inlines: Rc<Inlines>,
    styled: StyledText,
    /// Each of [`Inlines::links`] in turn as a control the keys come to ([`RichText::keys`]).
    stops: Vec<Stop>,
    /// The links are ringed as Chromium rings an `<a>` ([`paint_link_ring`]).
    outline: bool,
    follow: Option<Follow>,
    peeks: Option<Peeks>,
}

impl RichText {
    /// The cards of its links to issues and pull requests ([`Link::peek`]): each opens 0.2 s after the pointer comes
    /// over its link, or as the keys bring the focus to it, and stays while the pointer is on it or its link (with
    /// 0.12 s to go from one to the other). Esc and a scroll close it.
    pub(super) fn peeks(mut self, peeks: Peeks) -> Self {
        self.peeks = Some(peeks);
        self
    }

    /// Where its text was laid out, once it is prepainted.
    pub(super) fn layout(&self) -> &TextLayout {
        self.styled.layout()
    }

    /// Its links as controls the keys come to, as a browser's `<a>`, `stops` each of [`Inlines::links`] in turn: Tab
    /// brings the focus to them in the order of the text, and a click on one gives it the focus; Enter opens it, Space
    /// does not; it is ringed ([`paint_link_ring`]) while the keys brought it there, as Chromium rings an `<a>` with
    /// `outline`.
    pub(super) fn keys(mut self, stops: Vec<Stop>, outline: bool) -> Self {
        self.stops = stops;
        self.outline = outline;
        self
    }

    /// Its links go to `follow` first.
    pub(super) fn follow(mut self, follow: Option<Follow>) -> Self {
        self.follow = follow;
        self
    }

    /// Each of the links the keys come to, laid out in `bounds`: the boxes of its text on its lines, and the control
    /// its focus is drawn in, over them all.
    fn link_controls(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Vec<LinkControl> {
        if self.stops.is_empty() {
            return Vec::new();
        }
        let layout = self.styled.layout().clone();
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let system = window.text_system().clone();
        let face = system.resolve_font(&style.font());
        // An `<a>`'s box on a line is as high as its font: from its ascent above the baseline to its descent under it.
        let (ascent, descent) = (
            system.ascent(face, font_size).abs(),
            system.descent(face, font_size).abs(),
        );
        let links = self.inlines.links.iter().zip(&self.stops).enumerate();
        links
            .filter_map(|(i, (link, stop))| {
                let lines: Vec<_> = lines_of(
                    &layout,
                    &self.inlines.text,
                    link.range.clone(),
                    style.text_align,
                    bounds,
                )
                .into_iter()
                .map(|line| {
                    Bounds::from_corners(
                        point(line.left, line.baseline - ascent),
                        point(line.right, line.baseline + descent),
                    )
                })
                .collect();
                let area = lines.iter().copied().reduce(|a, b| a.union(&b))?;
                let (href, follow) = (link.href.clone(), self.follow.clone());
                let control = div().id(("link", i)).w(area.size.width).h(area.size.height);
                let mut control = stop
                    .presses(control, LINK_KEYS, move |_, cx| {
                        if let Some(href) = &href {
                            open_link(href, follow.as_ref(), cx);
                        }
                    })
                    .into_any_element();
                // No click comes to it, whose box takes in what is beside the link's lines: a click on them gives it
                // the focus ([`RichText::paint`]).
                let no_clicks = ContentMask {
                    bounds: Bounds::default(),
                };
                window.with_content_mask(Some(no_clicks), |window| {
                    control.layout_as_root(area.size.into(), window, cx);
                    control.prepaint_at(area.origin, window, cx);
                });
                Some(LinkControl {
                    lines,
                    focus: stop.focus.clone(),
                    control,
                })
            })
            .collect()
    }
}

impl RichText {
    /// The card open or going, laid out over the window by its link's lines: below them, unless there is less than
    /// [`PEEK_ROOM_BELOW`] under them and more above.
    fn peek_card(
        &self,
        id: &GlobalElementId,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let peeks = self.peeks.clone()?;
        let state = window.with_element_state::<Pointer, _>(id, |pointer, _| {
            let pointer = pointer.unwrap_or_default();
            (pointer.peek.clone(), pointer)
        });
        let now = cx.background_executor().now();
        let reduced = motion_reduced(cx);
        // How far it is in (1) or out (0), and how opaque.
        let (link, shown, opacity, entering) = {
            let peek = state.borrow();
            match (peek.open, peek.closing) {
                (Some(link), _) => {
                    let t = now
                        .saturating_duration_since(peek.opened_at.unwrap_or(now))
                        .as_secs_f32();
                    let (shown, done) = if reduced {
                        ((t / PEEK_EXIT).min(1.), t >= PEEK_EXIT)
                    } else {
                        let spring = Spring::SNAPPY;
                        (spring.at(0., 1., 0., t).0, t >= spring.duration().as_secs_f32())
                    };
                    if !done {
                        window.request_animation_frame();
                    }
                    (link, if done { 1. } else { shown }, shown.clamp(0., 1.), true)
                }
                (None, Some((link, at))) => {
                    let t = now.saturating_duration_since(at).as_secs_f32() / PEEK_EXIT;
                    if t >= 1. {
                        drop(peek);
                        state.borrow_mut().closing = None;
                        return None;
                    }
                    window.request_animation_frame();
                    let fade = if reduced { t } else { Easing::EASE_OUT.apply(t) };
                    (link, 1. - Easing::EASE_IN_OUT.apply(t), 1. - fade, false)
                }
                _ => return None,
            }
        };
        let key = self.inlines.links.get(link)?.peek.clone()?;
        let range = self.inlines.links[link].range.clone();
        let layout = self.styled.layout().clone();
        let lines = lines_of(
            &layout,
            &self.inlines.text,
            range,
            window.text_style().text_align,
            bounds,
        );
        let line_height = layout.line_height();
        let (first, last) = (lines.first()?, lines.last()?);
        let seen = super::touch::visible(window);
        let room_above = first.top - seen.top();
        let room_below = seen.bottom() - (last.top + line_height);
        let below = room_below >= px(PEEK_ROOM_BELOW) || room_above < room_below;
        let left = first
            .left
            .min(seen.right() - px(PEEK_WIDTH + PEEK_GAP))
            .max(seen.left() + px(PEEK_GAP));
        let (travel, scale) = if reduced {
            (0., 1.)
        } else {
            let travel = if entering { (1. - shown) * PEEK_TRAVEL } else { 0. };
            (travel, motion::lerp(PEEK_SCALE, 1., shown))
        };
        let view = window.current_view();
        let hover = {
            let state = state.clone();
            move |hovered: &bool, window: &mut Window, cx: &mut App| {
                state.borrow_mut().on_card = *hovered;
                if !*hovered {
                    let none = Rc::new(Inlines::default());
                    let peeks = peeks_none();
                    peek_after(&state, None, PEEK_LEAVE, (none, peeks, view), window, cx);
                } else {
                    let mut state = state.borrow_mut();
                    if state.waiting == Some(None) {
                        state.waiting = None;
                        state.wait = None;
                    }
                }
            }
        };
        let edge = px(-1.);
        let card = div()
            .id("ref-card")
            .debug_selector(|| "ref-card".into())
            .occlude()
            .relative()
            .top(px(if below { -travel } else { travel }))
            .opacity(opacity)
            .w(px(PEEK_WIDTH))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(gpui::transparent_black())
            .p(px(12.))
            .text_color(FOREGROUND())
            .cursor_default()
            .on_hover(hover)
            // The ground alone scales, about the card's middle: GPUI cannot scale a `div` and its text.
            .child(
                div().absolute().top(edge).left(edge).right(edge).bottom(edge).child(
                    div()
                        .absolute()
                        .inset(relative((1. - scale) / 2.))
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE_RAISED())
                        .shadow(vec![css_shadow(0., 16., 40., 0., shadow(rgba(0x00000099)))]),
                ),
            )
            .child(div().relative().child((peeks.content)(&key, window, cx)));
        let (position, corner) = if below {
            (point(left, last.top + line_height + px(PEEK_GAP)), Anchor::TopLeft)
        } else {
            (point(left, first.top - px(PEEK_GAP)), Anchor::BottomLeft)
        };
        let mut card = deferred(anchored().position(position).anchor(corner).child(card))
            .with_priority(1)
            .into_any_element();
        card.prepaint_as_root(
            Point::default(),
            size(AvailableSpace::MinContent, AvailableSpace::MinContent),
            window,
            cx,
        );
        Some(card)
    }

    /// What opens and closes the cards: the pointer resting on a number, the focus coming to it and going, a scroll.
    fn peek_events(&self, pointer: &Pointer, hitbox: &Hitbox, peeks: Peeks, window: &mut Window, cx: &mut App) {
        let state = pointer.peek.clone();
        let view = window.current_view();
        // The focus: Tab brought it to a number, or it left the one whose card it opened.
        let focused = (self.inlines.links.iter().zip(&self.stops).enumerate())
            .find(|(_, (link, stop))| link.peek.is_some() && stop.focus.is_focused(window))
            .map(|(i, _)| i);
        let (open, by_focus, moved) = {
            let mut peek = state.borrow_mut();
            let moved = peek.focus != focused;
            peek.focus = focused;
            (peek.open, peek.by_focus, moved)
        };
        match focused.filter(|_| moved) {
            Some(link) if open != Some(link) => {
                let (inlines, peeks) = (self.inlines.clone(), peeks.clone());
                let target = state.clone();
                cx.defer(move |cx| open_peek(&target, link, true, (&inlines, &peeks, view), cx));
            }
            None if moved && by_focus => {
                let target = state.clone();
                cx.defer(move |cx| {
                    let now = cx.background_executor().now();
                    target.borrow_mut().close_now(now);
                    cx.notify(view);
                });
            }
            _ => {}
        }
        let inlines = self.inlines.clone();
        let layout = self.styled.layout().clone();
        window.on_mouse_event({
            let (hitbox, state) = (hitbox.clone(), state.clone());
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let at = hitbox
                    .is_hovered(window)
                    .then(|| layout.index_for_position(event.position).ok())
                    .flatten()
                    .and_then(|index| inlines.links.iter().position(|link| link.range.contains(&index)))
                    .filter(|&i| inlines.links[i].peek.is_some());
                let (open, on_link) = {
                    let peek = state.borrow();
                    (peek.open, peek.on_link)
                };
                let with = (inlines.clone(), peeks.clone(), view);
                match at {
                    Some(link) if open == Some(link) => {
                        let mut peek = state.borrow_mut();
                        peek.on_link = true;
                        if peek.waiting == Some(None) {
                            peek.waiting = None;
                            peek.wait = None;
                        }
                    }
                    // From one number's card to another's at once, as the Peek Card does.
                    Some(link) if open.is_some() => open_peek(&state, link, false, (&inlines, &peeks, view), cx),
                    Some(link) => peek_after(&state, Some(link), PEEK_DELAY, with, window, cx),
                    None => {
                        let waiting_to_open = matches!(state.borrow().waiting, Some(Some(_)));
                        if waiting_to_open {
                            let mut peek = state.borrow_mut();
                            peek.waiting = None;
                            peek.wait = None;
                        }
                        if open.is_some() && on_link {
                            state.borrow_mut().on_link = false;
                            peek_after(&state, None, PEEK_LEAVE, with, window, cx);
                        }
                    }
                }
            }
        });
        if open.is_some() {
            window.on_mouse_event(move |_: &ScrollEvent, _, _, cx| {
                let now = cx.background_executor().now();
                if state.borrow().open.is_some() {
                    state.borrow_mut().close_now(now);
                    cx.notify(view);
                }
            });
        }
    }
}

/// No cards: what a wait to close is given, which opens none.
fn peeks_none() -> Peeks {
    Peeks {
        content: Rc::new(|_: &GitHubRefKey, _: &mut Window, _: &mut App| div().into_any_element()),
        opened: Rc::new(|_: Vec<GitHubRefKey>, _: &mut App| {}),
    }
}

/// A link the keys come to, as [`RichText::link_controls`] lays it out.
struct LinkControl {
    lines: Vec<Bounds<Pixels>>,
    focus: FocusHandle,
    control: AnyElement,
}

/// What [`RichText`] takes the pointer and the keys with, where they come to it.
#[derive(Default)]
pub struct Prepainted {
    hitbox: Option<Hitbox>,
    links: Vec<LinkControl>,
    /// The card of a number, open or going, drawn over the window.
    card: Option<AnyElement>,
}

/// The link the pointer is over, the one a button was pressed on, the `title` it rests on, and the card open.
#[derive(Default, Clone)]
struct Pointer {
    over: Rc<Cell<Option<usize>>>,
    pressed: Rc<Cell<Option<usize>>>,
    title: Rc<RefCell<Resting>>,
    peek: Rc<RefCell<PeekState>>,
}

/// How long the pointer rests on a part before its `title` shows: as long as gpui's `tooltip` waits, which the other
/// `title`s are ([`tooltip::text`]).
const TITLE_DELAY: Duration = Duration::from_millis(500);

/// The `title` the pointer rests on: waiting to be shown, or shown where the pointer was then.
#[derive(Default)]
enum Resting {
    #[default]
    Off,
    /// Until the pointer has rested on the `title`: dropped, it no longer waits.
    Waiting {
        title: usize,
        _wait: Task<()>,
    },
    Shown(usize, AnyView, Point<Pixels>),
}

impl Resting {
    fn title(&self) -> Option<usize> {
        match self {
            Self::Off => None,
            Self::Waiting { title: at, .. } | Self::Shown(at, ..) => Some(*at),
        }
    }
}

/// The runs `inlines` is laid out in, in `base` but for its pieces: the link the pointer is `over` underlined in the text's
/// color when it is so on hover.
pub fn runs_of(inlines: &Inlines, base: &TextStyle, over: Option<usize>) -> Vec<TextRun> {
    let hovered = over
        .and_then(|i| inlines.links.get(i))
        .filter(|link| link.hover_underline)
        .map(|link| link.range.clone());
    let mut runs = Vec::with_capacity(inlines.pieces.len() * 2 + 1);
    let mut at = 0;
    for piece in &inlines.pieces {
        if piece.range.start > at {
            runs.push(base.to_run(piece.range.start - at));
        }
        let mut style = piece.style;
        if let (Some(link), Some(underline)) = (&hovered, style.underline.as_mut())
            && link.start <= piece.range.start
            && piece.range.end <= link.end
        {
            underline.color = None;
        }
        let mut run = base.clone().highlight(style).to_run(piece.range.len());
        if piece.mono {
            run.font.family = MONO.into();
        }
        runs.push(run);
        at = piece.range.end;
    }
    if inlines.text.len() > at {
        runs.push(base.to_run(inlines.text.len() - at));
    }
    cjk_in_sans(&inlines.text, runs)
}

impl Element for RichText {
    type RequestLayoutState = ();
    type PrepaintState = Prepainted;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let over = window.with_element_state::<Pointer, _>(id.expect("an id"), |pointer, _| {
            let pointer = pointer.unwrap_or_default();
            (pointer.over.get(), pointer)
        });
        let runs = runs_of(&self.inlines, &window.text_style(), over);
        self.styled = StyledText::new(self.inlines.text.clone()).with_runs(runs);
        self.styled.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepainted {
        self.styled.prepaint(None, inspector_id, bounds, state, window, cx);
        if self.inlines.links.is_empty() && self.inlines.titles.is_empty() {
            return Prepainted::default();
        }
        let shown = window.with_element_state::<Pointer, _>(id.expect("an id"), |pointer, _| {
            let pointer = pointer.unwrap_or_default();
            let shown = match &*pointer.title.borrow() {
                Resting::Shown(_, view, at) => Some((view.clone(), *at)),
                _ => None,
            };
            (shown, pointer)
        });
        if let Some((view, mouse_position)) = shown {
            window.set_tooltip(AnyTooltip {
                view,
                mouse_position,
                check_visible_and_update: Rc::new(|_, _, _| true),
            });
        }
        let hitbox = Some(window.insert_hitbox(bounds, HitboxBehavior::Normal));
        let links = self.link_controls(bounds, window, cx);
        let card = self.peek_card(id.expect("an id"), bounds, window, cx);
        Prepainted { hitbox, links, card }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        prepainted: &mut Prepainted,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.styled.layout().clone();
        let text = &self.inlines.text;
        let align = window.text_style().text_align;
        if !self.inlines.grounds.is_empty() {
            let font_size = window.text_style().font_size.to_pixels(window.rem_size());
            let system = window.text_system().clone();
            let mono = system.resolve_font(&font(MONO));
            let ascent = system.ascent(mono, font_size).abs() + px(CODE_ROOM_Y);
            let descent = system.descent(mono, font_size).abs() + px(CODE_ROOM_Y);
            for range in &self.inlines.grounds {
                for line in lines_of(&layout, text, range.clone(), align, bounds) {
                    let ground = Bounds::from_corners(
                        point(line.left, line.baseline - ascent),
                        point(line.right, line.baseline + descent),
                    );
                    window.paint_quad(fill(ground, HIGHLIGHT()).corner_radii(px(RADIUS_MD)));
                }
            }
        }

        self.styled
            .paint(None, inspector_id, bounds, state, &mut (), window, cx);

        for range in &self.inlines.dotted {
            for line in lines_of(&layout, text, range.clone(), align, bounds) {
                // Where GPUI draws an underline, in dots of its thickness a dot apart.
                let y = line.baseline + line.descent * 0.618;
                let mut x = line.left;
                while x < line.right {
                    let color = if self.inlines.muted_decoration {
                        MUTED_FG()
                    } else {
                        SUBTLE_FG()
                    };
                    window.paint_quad(fill(Bounds::new(point(x, y), size(px(1.), px(1.))), rgb(color)));
                    x += px(2.);
                }
            }
        }

        for link in &mut prepainted.links {
            if focus_visible(&link.focus, window, cx) {
                paint_link_ring(&link.lines, self.outline, window);
            }
            link.control.paint(window, cx);
        }

        if let Some(card) = &mut prepainted.card {
            card.paint(window, cx);
        }

        let Some(hitbox) = prepainted.hitbox.clone() else {
            return;
        };
        let pointer = window.with_element_state::<Pointer, _>(id.expect("an id"), |pointer, _| {
            let pointer = pointer.unwrap_or_default();
            (pointer.clone(), pointer)
        });
        if let Some(peeks) = self.peeks.clone() {
            self.peek_events(&pointer, &hitbox, peeks, window, cx);
        }
        let inlines = self.inlines.clone();
        let index_at = move |position| layout.index_for_position(position).ok();
        let link_at = {
            let (inlines, index_at) = (inlines.clone(), index_at.clone());
            move |position| {
                let index = index_at(position)?;
                inlines.links.iter().position(|link| link.range.contains(&index))
            }
        };
        let title_at = move |position| {
            let index = index_at(position)?;
            inlines.titles.iter().position(|title| title.range.contains(&index))
        };
        let opens = |i: Option<usize>| i.is_some_and(|i| self.inlines.links[i].href.is_some());
        if hitbox.is_hovered(window) && opens(link_at(window.mouse_position())) {
            window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
        }
        let view = window.current_view();
        window.on_mouse_event({
            let (hitbox, link_at, over) = (hitbox.clone(), link_at.clone(), pointer.over.clone());
            move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let now = if hitbox.is_hovered(window) {
                    link_at(event.position)
                } else {
                    None
                };
                if over.replace(now) != now {
                    cx.notify(view);
                }
            }
        });
        if !self.inlines.titles.is_empty() {
            let resting = pointer.title.clone();
            let titles = self.inlines.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let now = if hitbox.is_hovered(window) {
                    title_at(event.position)
                } else {
                    None
                };
                if resting.borrow().title() == now {
                    return;
                }
                let was = std::mem::take(&mut *resting.borrow_mut());
                if matches!(was, Resting::Shown(..)) {
                    cx.notify(view);
                }
                let Some(at) = now else {
                    return;
                };
                let text = titles.titles[at].text.clone();
                let shown = Rc::downgrade(&resting);
                let wait = window.spawn(cx, async move |cx| {
                    cx.background_executor().timer(TITLE_DELAY).await;
                    cx.update(|window, cx| {
                        if let Some(resting) = shown.upgrade() {
                            let tip = tooltip::text(text)(window, cx);
                            *resting.borrow_mut() = Resting::Shown(at, tip, window.mouse_position());
                            cx.notify(view);
                        }
                    })
                    .ok();
                });
                *resting.borrow_mut() = Resting::Waiting { title: at, _wait: wait };
            });
            // As gpui's `tooltip`: a press or a scroll puts it away.
            let put_away = {
                let resting = pointer.title.clone();
                move |cx: &mut App| {
                    if matches!(std::mem::take(&mut *resting.borrow_mut()), Resting::Shown(..)) {
                        cx.notify(view);
                    }
                }
            };
            window.on_mouse_event({
                let put_away = put_away.clone();
                move |_: &MouseDownEvent, _, _, cx| put_away(cx)
            });
            window.on_mouse_event(move |_: &ScrollEvent, _, _, cx| put_away(cx));
        }
        window.on_mouse_event({
            let (hitbox, link_at, pressed) = (hitbox.clone(), link_at.clone(), pointer.pressed.clone());
            let focuses: Vec<FocusHandle> = self.stops.iter().map(|stop| stop.focus.clone()).collect();
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                    let link = link_at(event.position);
                    pressed.set(link);
                    // As Chromium gives a link the focus as it is pressed.
                    if let Some(focus) = link.and_then(|i| focuses.get(i)) {
                        window.focus(focus, cx);
                        window.prevent_default();
                    }
                }
            }
        });
        let (links, follow) = (self.inlines.clone(), self.follow.clone());
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            let pressed = pointer.pressed.take();
            if hitbox.is_hovered(window)
                && let Some(i) = pressed
                && link_at(event.position) == Some(i)
                && let Some(href) = &links.links[i].href
            {
                open_link(href, follow.as_ref(), cx);
            }
        });
    }
}

/// A stretch of a laid out text on one of its lines.
pub(super) struct LineStretch {
    pub(super) left: Pixels,
    pub(super) right: Pixels,
    /// The top of its line, as high as the text's line height.
    pub(super) top: Pixels,
    baseline: Pixels,
    /// The line's descent, under its baseline.
    descent: Pixels,
}

/// Where `range` of `text` is drawn: a stretch for each line it is on, as GPUI's text paints its lines, or more where
/// the text has words read from right to left among others.
pub(super) fn lines_of(
    layout: &TextLayout,
    text: &str,
    range: Range<usize>,
    align: TextAlign,
    bounds: Bounds<Pixels>,
) -> Vec<LineStretch> {
    let line_height = layout.line_height();
    let one_way = layout.is_left_to_right();
    let mut stretches = Vec::new();
    let mut line_start = text[..range.start].rfind('\n').map_or(0, |i| i + 1);
    loop {
        let line_end = text[line_start..].find('\n').map_or(text.len(), |i| line_start + i);
        let (Some(line), Some(origin)) = (
            layout.line_layout_for_index(line_start),
            layout.position_for_index(line_start),
        ) else {
            break;
        };
        let laid = &line.unwrapped_layout;
        let from = range.start.max(line_start) - line_start;
        let to = range.end.min(line_end) - line_start;
        let starts: Vec<usize> = std::iter::once(0)
            .chain(
                line.wrap_boundaries
                    .iter()
                    .map(|b| laid.runs[b.run_ix].glyphs[b.glyph_ix].index),
            )
            .collect();
        let baseline = (line_height - laid.ascent - laid.descent) / 2. + laid.ascent;
        if !one_way {
            // Where the words go both ways, a stretch of the text is in several places of a line.
            let boxes = layout.bounds_for_range(from + line_start..to.max(from) + line_start, align);
            stretches.extend(boxes.into_iter().map(|place| LineStretch {
                left: place.left(),
                right: place.right(),
                top: place.top(),
                baseline: place.top() + baseline,
                descent: laid.descent,
            }));
        }
        for (row, &start) in starts.iter().enumerate().take_while(|_| one_way) {
            let next = starts.get(row + 1).copied();
            let end = next.unwrap_or(line_end - line_start);
            let (a, b) = (from.max(start), to.min(end));
            if a >= b {
                continue;
            }
            let first_x = if row == 0 { px(0.) } else { laid.x_for_index(start) };
            let width = next.map_or(laid.width, |next| laid.x_for_index(next)) - first_x;
            let shift = shift(align, bounds.size.width, width);
            let x = |i: usize| bounds.left() + shift + laid.x_for_index(i) - first_x;
            let top = origin.y + line_height * row as f32;
            stretches.push(LineStretch {
                left: x(a),
                right: x(b),
                top,
                baseline: top + baseline,
                descent: laid.descent,
            });
        }
        if line_end >= range.end {
            break;
        }
        line_start = line_end + 1;
    }
    stretches
}

/// How far right of its box a line `width` wide starts, in a box `room` wide.
fn shift(align: TextAlign, room: Pixels, width: Pixels) -> Pixels {
    match align {
        TextAlign::Left => px(0.),
        TextAlign::Center => (room - width) / 2.,
        TextAlign::Right => room - width,
    }
}

/// The place in `text`, laid out in `bounds` as `layout`, nearest to `position`: on the line at its height, or on the
/// first or last line above or under them, the nearest across, as GPUI's text paints its lines. With it, whether it is
/// the end of a line that wraps, before the start of the next (where a browser's caret is upstream).
pub(super) fn index_at(
    layout: &TextLayout,
    align: TextAlign,
    bounds: Bounds<Pixels>,
    position: Point<Pixels>,
) -> (usize, bool) {
    if !layout.is_left_to_right() {
        return layout.closest_caret_index(position, align);
    }
    let line_height = layout.line_height();
    let lines = layout.line_layouts();
    let last = lines.len().saturating_sub(1);
    let (mut top, mut line_start) = (bounds.top(), 0);
    for (n, line) in lines.iter().enumerate() {
        let laid = &line.unwrapped_layout;
        let starts: Vec<usize> = std::iter::once(0)
            .chain(
                line.wrap_boundaries
                    .iter()
                    .map(|b| laid.runs[b.run_ix].glyphs[b.glyph_ix].index),
            )
            .collect();
        let height = line_height * starts.len() as f32;
        if position.y >= top + height && n < last {
            top += height;
            line_start += line.len() + 1;
            continue;
        }
        let row = (((position.y - top) / line_height).floor().max(0.) as usize).min(starts.len() - 1);
        let start = starts[row];
        let next = starts.get(row + 1).copied();
        let first_x = if row == 0 { px(0.) } else { laid.x_for_index(start) };
        let width = next.map_or(laid.width, |next| laid.x_for_index(next)) - first_x;
        let x = (position.x - bounds.left() - shift(align, bounds.size.width, width)).clamp(px(0.), width) + first_x;
        let at = laid.closest_index_for_x(x).clamp(start, next.unwrap_or(line.len()));
        return (line_start + at, next == Some(at));
    }
    (0, false)
}

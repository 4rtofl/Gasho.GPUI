// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text of Markdown wrapped as one, as gasho-web draws the inline parts of `components/markdown.tsx` in its lines:
//! inline code in the monospaced font on a rounded ground, and links that open, underlined until the pointer is over
//! them, or underlined in dots when they must not open. Parts with a `title` say it once the pointer rests on them.
//! Its links can be controls the keys come to, as a browser's `<a>` ([`RichText::keys`]).

use crate::ui::theme::rgb;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, AnyTooltip, AnyView, App, Bounds, ContentMask, CursorStyle, DispatchPhase, Element, ElementId,
    FocusHandle, GlobalElementId, HighlightStyle, Hitbox, HitboxBehavior, InspectorElementId, InteractiveElement,
    IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent,
    SharedString, Styled, StyledText, Task, TextAlign, TextLayout, TextRun, TextStyle, Window, div, fill, font, point,
    px, size,
};

use super::focus_ring::{focus_visible, paint_link_ring};
use super::fonts::cjk_in_sans;
use super::tab_stops::{LINK_KEYS, Stop};
use super::theme::{MONO, MUTED_FG, RADIUS_MD, SUBTLE_FG, SURFACE_RAISED};
use super::tooltip;

/// The room on each side of inline code (`px-1.5`): a thin and a four-per-em space, 6px at 14px. A run's font size
/// cannot change inside a text in GPUI, so its padding is spaces in the text.
pub const CODE_ROOM: &str = "\u{2009}\u{2005}";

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
}

pub fn rich_text(id: impl Into<ElementId>, inlines: Rc<Inlines>) -> RichText {
    RichText {
        id: id.into(),
        styled: StyledText::new(inlines.text.clone()),
        inlines,
        stops: Vec::new(),
        outline: false,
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
}

impl RichText {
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
                let href = link.href.clone();
                let control = div().id(("link", i)).w(area.size.width).h(area.size.height);
                let mut control = stop
                    .presses(control, LINK_KEYS, move |_, cx| {
                        if let Some(href) = &href {
                            cx.open_url(href);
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
}

/// The link the pointer is over, the one a button was pressed on, and the `title` it rests on.
#[derive(Default, Clone)]
struct Pointer {
    over: Rc<Cell<Option<usize>>>,
    pressed: Rc<Cell<Option<usize>>>,
    title: Rc<RefCell<Resting>>,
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
        Prepainted {
            hitbox: Some(window.insert_hitbox(bounds, HitboxBehavior::Normal)),
            links: self.link_controls(bounds, window, cx),
        }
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
                    window.paint_quad(fill(ground, SURFACE_RAISED()).corner_radii(px(RADIUS_MD)));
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

        let Some(hitbox) = prepainted.hitbox.clone() else {
            return;
        };
        let pointer = window.with_element_state::<Pointer, _>(id.expect("an id"), |pointer, _| {
            let pointer = pointer.unwrap_or_default();
            (pointer.clone(), pointer)
        });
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
        let links = self.inlines.clone();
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
                cx.open_url(href);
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

/// Where `range` of `text` is drawn: a stretch for each line it is on, as GPUI's text paints its lines.
pub(super) fn lines_of(
    layout: &TextLayout,
    text: &str,
    range: Range<usize>,
    align: TextAlign,
    bounds: Bounds<Pixels>,
) -> Vec<LineStretch> {
    let line_height = layout.line_height();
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
        for (row, &start) in starts.iter().enumerate() {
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

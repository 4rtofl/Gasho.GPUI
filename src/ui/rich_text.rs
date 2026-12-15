// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text of Markdown wrapped as one, as gasho-web draws the inline parts of `components/markdown.tsx` in its lines:
//! inline code in the monospaced font on a rounded ground, and links that open, underlined until the pointer is over
//! them, or underlined in dots when they must not open. Parts with a `title` say it once the pointer rests on them.

use crate::ui::theme::rgb;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyTooltip, AnyView, App, Bounds, CursorStyle, DispatchPhase, Element, ElementId, GlobalElementId, HighlightStyle,
    Hitbox, HitboxBehavior, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, ScrollEvent, SharedString, StyledText, Task, TextAlign, TextLayout, TextRun, TextStyle, Window,
    fill, font, point, px, size,
};

use super::fonts::cjk_in_sans;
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
    }
}

pub struct RichText {
    id: ElementId,
    inlines: Rc<Inlines>,
    styled: StyledText,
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
    type PrepaintState = Option<Hitbox>;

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
    ) -> Option<Hitbox> {
        self.styled.prepaint(None, inspector_id, bounds, state, window, cx);
        if self.inlines.links.is_empty() && self.inlines.titles.is_empty() {
            return None;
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
        Some(window.insert_hitbox(bounds, HitboxBehavior::Normal))
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        hitbox: &mut Option<Hitbox>,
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

        let Some(hitbox) = hitbox.clone() else {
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
            move |event: &MouseDownEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                    pressed.set(link_at(event.position));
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
struct LineStretch {
    left: Pixels,
    right: Pixels,
    baseline: Pixels,
    /// The line's descent, under its baseline.
    descent: Pixels,
}

/// Where `range` of `text` is drawn: a stretch for each line it is on, as GPUI's text paints its lines.
fn lines_of(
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
            let shift = match align {
                TextAlign::Left => px(0.),
                TextAlign::Center => (bounds.size.width - width) / 2.,
                TextAlign::Right => bounds.size.width - width,
            };
            let x = |i: usize| bounds.left() + shift + laid.x_for_index(i) - first_x;
            stretches.push(LineStretch {
                left: x(a),
                right: x(b),
                baseline: origin.y + line_height * row as f32 + baseline,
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

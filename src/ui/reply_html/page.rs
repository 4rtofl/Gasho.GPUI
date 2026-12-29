// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of the cards: their frames, drawn as they come over the conversation where it laid them out, or in the
//! panel, and the mouse, the keys and the IME done in them. In the conversation, the wheel is the conversation's.

use std::ops::Range;

use gasho_gpui::browser::{Input, Rect};
use gasho_gpui::html::Place;
use gasho_gpui::i18n;
use gpui::{
    AnyElement, AnyView, App, Bounds, ContentMask, Context, Corners, CursorStyle, DispatchPhase, ElementInputHandler,
    Entity, FocusHandle, HitboxBehavior, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, RenderImage, ScrollEvent, Window, canvas, div, linear_color_stop, linear_gradient,
    prelude::*, px, size,
};
use std::sync::Arc;

use super::super::anim::HoverColorsExt;
use super::super::browser_panel::hands::{self, Does, FRAME, Hands, at};
use super::super::browser_panel::page::{PageInput, bounds_of};
use super::super::browser_panel::{Host, select};
use super::super::focus_ring::FocusRingExt;
use super::super::parts::Part;
use super::super::tab_stops::Stop;
use super::super::theme::*;
use super::super::{Root, Screen, focus_ring, session_pages, tab_stops};
use super::card::{self, pill};
use super::cards::{Card, Key, Laid, space_in};

/// The part `pages` over the conversation. Laid out once the conversation is, it draws them where that laid them out;
/// drawn whether there are any or not, it is what tells which are seen.
pub(in crate::ui) fn layer(pages: &Entity<Part>) -> AnyElement {
    let pages = pages.clone();
    canvas(
        move |bounds, window, cx| {
            let mut pages = AnyView::from(pages).into_any_element();
            pages.layout_as_root(bounds.size.into(), window, cx);
            pages.prepaint_at(bounds.origin, window, cx);
            pages
        },
        |_, mut pages, window, cx| pages.paint(window, cx),
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// The pages seen in the conversation, over it.
pub(in crate::ui) fn render(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    root.sync_html(window.scale_factor(), cx);
    root.sync_html_focus(window, cx);
    root.reveal_html(cx);
    let root = &*root;
    let cards = root.html.cards.borrow();
    let seen = cards.seen_in_conversation();
    // Over the pages only, for the shadow of the conversation's own not to be drawn twice.
    let latest = (root.latest_over(cx)).filter(|(_, _, at)| seen.iter().any(|(_, laid)| laid.bounds.intersects(at)));
    let pages: Vec<AnyElement> = (seen.into_iter())
        .filter_map(|(key, laid)| {
            let card = cards.get(&key)?;
            Some(over_card(
                root,
                &key,
                card,
                laid,
                cards.painted().unwrap_or(laid.mask),
                cx,
            ))
        })
        .collect();
    div()
        .relative()
        .size_full()
        .children(pages)
        .children(latest.map(|(said, stop, at)| {
            div().absolute().left(at.left()).top(at.top()).child(
                session_pages::latest_pill("html-latest-over", said)
                    .focus_ring(Some(&stop.focus))
                    .button_outline(),
            )
        }))
        .into_any_element()
}

/// The page of `card` where it is `laid`, cut to what is `painted` of the conversation, with what goes over it: the way
/// to the rest of it, the list of a `<select>`, and the ring of the one the keys come to.
fn over_card(
    root: &Root,
    key: &Key,
    card: &Card,
    laid: Laid,
    painted: Bounds<Pixels>,
    cx: &Context<Root>,
) -> AnyElement {
    let from = |bounds: Bounds<Pixels>, origin: Point<Pixels>| {
        div()
            .absolute()
            .left(bounds.left() - origin.x)
            .top(bounds.top() - origin.y)
            .w(bounds.size.width)
            .h(bounds.size.height)
    };
    let shows = card.opened().is_some() && card.page_error().is_none();
    let stops = root.detail_ref().map(|detail| &detail.stops);
    let corners = if card::ends_with_page(card) { RADIUS_2XL } else { 0. };
    let ring = |focus: &FocusHandle| {
        div()
            .absolute()
            .inset_0()
            .rounded_b(px(corners))
            .focus_ring(Some(focus))
            .inset()
            .ring_color(RING())
    };
    from(painted, Point::default())
        .overflow_hidden()
        .child(
            from(laid.bounds, painted.origin)
                .when(shows, |b| {
                    b.child(surface(
                        root,
                        key,
                        card,
                        Shown {
                            place: Place::Card,
                            corners,
                            mask: Some(laid.mask),
                        },
                        cx,
                    ))
                })
                .when(shows && card.is_tall() && !card.open, |b| b.child(rest(root, key, cx)))
                .children(stops.map(|stops| ring(&stops.get(key.id("page"), cx))))
                .child(ring(&card.focus)),
        )
        .children(select_of(card, laid.bounds, Place::Card, painted.origin, cx))
        .into_any_element()
}

/// 「続きを見る」 over the foot of the page, as the conversation has it under the page: the press and the keys are that
/// one's.
fn rest(root: &Root, key: &Key, cx: &Context<Root>) -> AnyElement {
    let ground = BACKGROUND();
    let stop = root.detail_ref().map(|detail| detail.stops.get(key.id("rest"), cx));
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(card::SHADE))
        .rounded_b(px(RADIUS_2XL))
        .bg(linear_gradient(
            180.,
            linear_color_stop(alpha(ground, 0), 0.),
            linear_color_stop(alpha(ground, 0xcc), 1.),
        ))
        .child(card::at_foot(
            pill(i18n::text("html-show-rest"), "chevron-down")
                .id(key.id("rest-over"))
                .shadow(card::pill_shadow())
                .hover_now(|b| b.bg(SURFACE_HOVER()))
                .focus_ring(stop.as_ref())
                .ring_color(RING()),
        ))
        .into_any_element()
}

/// The list open of a `<select>` of the page in `bounds`, for what is drawn from `origin`.
pub(super) fn select_of(
    card: &Card,
    bounds: Bounds<Pixels>,
    place: Place,
    origin: Point<Pixels>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let open = card.opened()?;
    let menu = open.select.as_ref()?;
    let space = space_in(bounds, place, open.frame.as_ref()?.css)?;
    let mut place = bounds_of(space.rect_to_window(menu.list.rect));
    place.origin -= origin;
    Some(select::render(menu, Host::Html, place, cx))
}

/// How a page is shown.
pub(super) struct Shown {
    pub(super) place: Place,
    /// Of its bottom.
    pub(super) corners: f32,
    /// What of the window the mouse is the page's in.
    pub(super) mask: Option<Bounds<Pixels>>,
}

struct Image {
    image: Arc<RenderImage>,
    top: f32,
    css: (f32, f32),
    taken: bool,
}

/// The page of the card in its place: its frame, and what is done there.
pub(super) fn surface(root: &Root, key: &Key, card: &Card, shown: Shown, cx: &Context<Root>) -> AnyElement {
    let entity = cx.entity();
    let open = card.opened();
    let drawn = open.and_then(|open| open.frame.as_ref()).map(|drawn| Image {
        image: drawn.image.clone(),
        top: drawn.top,
        css: drawn.css,
        taken: drawn.taken,
    });
    let caret = open.and_then(|open| open.caret.as_ref()).and_then(|focus| focus.rect);
    let (input, focus, key) = (root.html.input.clone(), card.focus.clone(), key.clone());
    let Shown { place, corners, mask } = shown;
    let laid_out = (entity.clone(), root.html.cards.clone());
    canvas(
        move |bounds, window, cx| {
            if place == Place::Panel && laid_out.1.borrow_mut().beside_at(bounds) {
                let (root, scale) = (laid_out.0, window.scale_factor());
                cx.defer(move |cx| root.update(cx, |root, cx| root.sync_html(scale, cx)));
            }
            let mask = mask.map(|bounds| ContentMask { bounds });
            window.with_content_mask(mask, |window| window.insert_hitbox(bounds, HitboxBehavior::Normal))
        },
        move |bounds, hitbox, window, cx| {
            let space = drawn.as_ref().and_then(|drawn| space_in(bounds, place, drawn.css));
            if let (Some(drawn), Some(space)) = (drawn, space) {
                let whole = bounds_of(space.rect_to_window(Rect {
                    x: 0.,
                    y: drawn.top,
                    width: drawn.css.0,
                    height: drawn.css.1,
                }));
                let corners = Corners {
                    top_left: px(0.),
                    top_right: px(0.),
                    bottom_right: px(corners),
                    bottom_left: px(corners),
                };
                window.paint_image(bounds, whole, corners, drawn.image, 0, false).ok();
                if !drawn.taken {
                    let (root, key) = (entity.clone(), key.clone());
                    cx.defer(move |cx| {
                        root.update(cx, |root, cx| root.with_html(cx, |cards| cards.frame_drawn(&key)));
                    });
                }
            }
            if focus.is_focused(window) {
                // The IME's own window opens by the page's cursor.
                let caret = (space.zip(caret))
                    .map(|(space, rect)| bounds_of(space.rect_to_window(rect)))
                    .unwrap_or_else(|| Bounds::new(bounds.origin, size(px(1.), px(20.))));
                PageInput::caret_at(&input, caret, window, cx);
                window.handle_input(&focus, ElementInputHandler::new(caret, input.clone()), cx);
            }
            window.set_cursor_style(CursorStyle::Arrow, &hitbox);

            let (root, over, of) = (entity.clone(), hitbox.clone(), key.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && over.is_hovered(window) {
                    root.update(cx, |root, cx| root.html_pressed(&of, event, window, cx));
                }
            });
            let (root, of) = (entity.clone(), key.clone());
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    root.update(cx, |root, cx| root.html_released(&of, event, cx));
                }
            });
            let (root, over, of) = (entity.clone(), hitbox.clone(), key.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let over = over.is_hovered(window);
                    root.update(cx, |root, cx| root.html_moved(&of, event, over, cx));
                }
            });
            if place == Place::Panel {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
                        entity.update(cx, |root, cx| root.html_scrolled(&key, event, cx));
                        cx.stop_propagation();
                    }
                });
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

impl Root {
    /// The page that has the keys is the one the focus is on: what was held in another is let go of.
    pub(super) fn sync_html_focus(&mut self, window: &Window, cx: &mut Context<Self>) {
        let now = self.html.cards.borrow().focused(window);
        self.with_html(cx, |cards| cards.activate(now));
    }

    /// Does what `f` makes of the hands in the page of `key`.
    pub(super) fn html_input(
        &mut self,
        key: &Key,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Hands) -> Option<Input>,
    ) {
        if !self.with_html(cx, |cards| cards.does(key, f)) {
            return;
        }
        let paced = key.clone();
        let task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FRAME).await;
                let goes_on = this.update(cx, |this, cx| this.with_html(cx, |cards| cards.frame_passed(&paced)));
                if !goes_on.unwrap_or(false) {
                    break;
                }
            }
        });
        self.html.cards.borrow_mut().pacing(key, task);
    }

    /// The keys go into the page of `key`, brought there by Enter, or by a press.
    pub(super) fn enter_html(&mut self, key: &Key, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self.html.cards.borrow().get(key).map(|card| card.focus.clone());
        if let Some(focus) = focus {
            window.focus(&focus, cx);
            self.with_html(cx, |cards| cards.activate(Some(key.clone())));
        }
    }

    /// The keys go from what was pressed, which goes with it, to the `part` of the card that is there then.
    pub(super) fn focus_in_html(&self, key: &Key, part: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_ref() {
            focus_ring::focus_by_last_input(&detail.stops.get(key.id(part), cx), window, cx);
        }
    }

    /// The keys go out of the page, to its card or to the panel it is in.
    fn leave_html(&mut self, key: &Key, window: &mut Window, cx: &mut Context<Self>) {
        let beside = self.html.cards.borrow().side() == Some(key);
        let to = if beside {
            Some(self.html.panel.clone())
        } else {
            self.detail_ref().map(|detail| detail.stops.get(key.id("page"), cx))
        };
        if let Some(to) = to {
            window.focus(&to, cx);
        }
        self.with_html(cx, |cards| cards.activate(None));
        cx.notify();
    }

    /// The way back to the latest page of the conversation, which lies over the pages of an earlier one: what it says,
    /// and its place. The press and the keys are the conversation's own.
    fn latest_over(&self, cx: &App) -> Option<(String, Stop, Bounds<Pixels>)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let detail = live.detail.as_ref()?;
        let said = session_pages::latest_said(&live.pages()?, detail, live.open_status())?;
        let stop = detail.over.stop("page-latest", cx);
        let at = stop.bounds();
        Some((said, stop, at))
    }

    /// Whether the place `position` is that of a button of the conversation's over the page: 「続きを見る」, or the way
    /// back to its latest page.
    fn on_button(&self, key: &Key, position: Point<Pixels>, cx: &App) -> bool {
        let cards = self.html.cards.borrow();
        if cards.side() == Some(key) {
            return false;
        }
        let cut = cards.get(key).is_some_and(|card| card.is_tall() && !card.open);
        let rest = (self.detail_ref().filter(|_| cut)).map(|detail| detail.stops.stop(key.id("rest"), cx).bounds());
        let latest = self.latest_over(cx).map(|(_, _, at)| at);
        rest.into_iter().chain(latest).any(|at| at.contains(&position))
    }

    fn html_pressed(&mut self, key: &Key, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event.button, MouseButton::Navigate(_)) || self.on_button(key, event.position, cx) {
            return;
        }
        self.enter_html(key, window, cx);
        // Nothing of the conversation's text under it is picked.
        cx.stop_propagation();
        window.prevent_default();
        let space = self.html.cards.borrow().space(key);
        if let Some(space) = space.filter(|space| space.holds(at(event.position))) {
            self.html_input(key, cx, |hands| hands.mouse_down(event, &space));
        }
    }

    fn html_released(&mut self, key: &Key, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let space = self.html.cards.borrow().space(key);
        self.html_input(key, cx, |hands| hands.mouse_up(event, space));
    }

    fn html_moved(&mut self, key: &Key, event: &MouseMoveEvent, over: bool, cx: &mut Context<Self>) {
        let space = {
            let cards = self.html.cards.borrow();
            if cards.get(key).is_none_or(Card::has_select) {
                return;
            }
            cards.space(key)
        };
        let Some(space) = space else { return };
        let over = over && space.holds(at(event.position)) && !self.on_button(key, event.position, cx);
        self.html_input(key, cx, |hands| hands.mouse_moved(event, over, &space));
    }

    fn html_scrolled(&mut self, key: &Key, event: &ScrollEvent, cx: &mut Context<Self>) {
        let space = {
            let cards = self.html.cards.borrow();
            cards
                .space(key)
                .filter(|_| !cards.get(key).is_some_and(Card::has_select))
        };
        if let Some(space) = space.filter(|space| space.holds(at(event.position))) {
            self.html_input(key, cx, |_| hands::scrolled(event, &space));
        }
    }

    pub(super) fn html_key_down(
        &mut self,
        key: &Key,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.html_page_focused(window) {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let (does, selects) = {
            let cards = self.html.cards.borrow();
            let Some(open) = cards.get(key).and_then(Card::opened) else {
                drop(cards);
                // There is no page to have them: Esc goes out all the same.
                if event.keystroke.key == "escape" {
                    self.leave_html(key, window, cx);
                    cx.stop_propagation();
                }
                return;
            };
            (open.hands.key_does(event), open.select.is_some())
        };
        // The list of a `<select>` has them all, but the app's own.
        if selects {
            if !modifiers.platform {
                self.select_key(Host::Html, event, cx);
                cx.stop_propagation();
            }
            return;
        }
        match does {
            Does::Nothing => return,
            Does::Copy { cut } => self.copy_html_selection(key, cut, cx),
            Does::Paste => self.paste_in_html(cx),
            Does::Pressed => {
                self.html_input(key, cx, |hands| Some(hands.key_down(event)));
                // The page has it, and the keys go out of it.
                if event.keystroke.key == "escape" && !modifiers.modified() {
                    self.leave_html(key, window, cx);
                }
            }
        }
        cx.stop_propagation();
    }

    pub(super) fn html_key_up(&mut self, key: &Key, event: &KeyUpEvent, cx: &mut Context<Self>) {
        self.html_input(key, cx, |hands| hands.key_up(event));
    }

    fn paste_in_html(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        match hands::pasted(&text) {
            Ok(text) => self.html_text(text, cx),
            Err(error) => {
                self.notice = Some(error.into());
                cx.notify();
            }
        }
    }

    /// The card whose page the IME writes into: none while a list of it is open.
    fn html_written(&self) -> Option<Key> {
        let cards = self.html.cards.borrow();
        let key = cards.active()?;
        (cards.get(key).is_some_and(|card| !card.has_select())).then(|| key.clone())
    }

    pub(in crate::ui) fn html_text(&mut self, text: String, cx: &mut Context<Self>) {
        if let Some(key) = self.html_written() {
            self.html_input(&key, cx, |hands| hands.text(text));
        }
    }

    pub(in crate::ui) fn html_compose(&mut self, text: &str, selected: Option<Range<usize>>, cx: &mut Context<Self>) {
        if let Some(key) = self.html_written() {
            self.html_input(&key, cx, |hands| hands.compose(text, selected));
        }
    }

    pub(in crate::ui) fn html_composing(&self) -> Option<(String, Range<usize>)> {
        let cards = self.html.cards.borrow();
        cards.get(cards.active()?)?.opened()?.hands.composing.clone()
    }

    /// Whether an IME is of use: only while the page has a field with the keys, once it told.
    pub(in crate::ui) fn html_takes_text(&self) -> bool {
        let cards = self.html.cards.borrow();
        (cards.active())
            .and_then(|key| cards.get(key)?.opened()?.caret.as_ref())
            .is_none_or(|caret| caret.editable)
    }
}

/// The element the keys of the page of `key` go through, while it has the focus.
pub(super) fn keys(key: &Key, focus: &FocusHandle, cx: &Context<Root>) -> impl IntoElement + use<> {
    let (down, up) = (key.clone(), key.clone());
    div()
        .absolute()
        .size_0()
        .track_focus(focus)
        .on_key_down(cx.listener(move |root, event, window, cx| root.html_key_down(&down, event, window, cx)))
        .on_key_up(cx.listener(move |root, event, _, cx| root.html_key_up(&up, event, cx)))
}

/// `f` of the page of `key`, as what a press or a key does.
pub(super) fn act_on(
    key: &Key,
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &Key, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let key = key.clone();
    tab_stops::act(cx, move |root, window, cx| f(root, &key, window, cx))
}

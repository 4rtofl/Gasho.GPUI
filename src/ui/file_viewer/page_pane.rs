// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of a file in the Viewer, one under another, or its slides, one at a time. What is near the box is drawn one
//! part after another (`pages.rs`), as large as the screen shows it, and drawn again once zoomed: until then, what was
//! drawn is stretched.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gasho_gpui::image_view::{WHEEL_LINE, wheel_factor};
use gpui::{
    AnyElement, Bounds, Context, DispatchPhase, HitboxBehavior, Keystroke, ObjectFit, PinchEvent, Pixels, Point,
    RenderImage, ScrollEvent, ScrollHandle, Task, TouchPhase, Window, canvas, div, fill, img, point, prelude::*, px,
    rgb, size,
};
use image::{Frame, RgbaImage};

use super::super::Root;
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::tab_stops::{Stops, act};
use super::super::theme::{SURFACE, TwText, border};
use super::super::tooltip;
use super::page_layout::{Layout, MAX_ZOOM, MIN_ZOOM, Rect, Sheets, Spot, next_zoom};
use super::pages::{PageSize, Pages, Part};
use super::reader::{Failure, WITHIN};
use super::text::{ARROW, PAGE};
use super::{Stage, dim};

/// How far around the box the pages are drawn, and how far what was drawn is kept, in boxes.
const DRAWN: f32 = 0.5;
const KEPT: f32 = 1.;
/// How long a page is white in the box before it says that it is being drawn.
const SLOW: Duration = Duration::from_secs(1);
/// What a trackpad scrolls comes closer together than this until the swipe ends.
const SWIPE: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, PartialEq)]
enum Zoom {
    /// As wide as the box, and no larger than this.
    Width(f32),
    /// For a whole slide to be in the box.
    Whole,
    At(f32),
}

/// How the pages are looked at.
#[derive(Clone, Copy, PartialEq)]
struct View {
    zoom: Zoom,
    /// The size of the box, once it is laid out.
    width: f32,
    height: f32,
    /// How many of the screen's pixels one of the window's takes.
    device: f32,
}

struct Drawing {
    part: Part,
    /// Set while it is out of view, or keeps what is in view waiting.
    unwanted: Arc<AtomicBool>,
    _drawing: Task<()>,
}

/// A page white in the box.
struct Wait {
    page: usize,
    /// It has been for [`SLOW`].
    slow: bool,
    _slow: Task<()>,
}

pub(super) struct PagePane {
    sheets: Sheets,
    view: View,
    scroll: ScrollHandle,
    /// The file, while nothing is being drawn from it.
    pages: Option<Pages>,
    drawing: Option<Drawing>,
    drawn: Vec<(Part, Arc<RenderImage>)>,
    /// The pages that could not be drawn, at which scale the last time, and why.
    failed: Vec<(usize, f32, &'static str)>,
    waits: Vec<Wait>,
    /// Whether the last swipe on a trackpad zooms, and when it last did or scrolled.
    swiped: Option<(bool, Instant)>,
    /// How far apart the fingers that pinch are, to how far they were at first.
    pinched: f32,
}

fn why_not(failure: &Failure) -> &'static str {
    match failure {
        Failure::TimedOut => "30 秒たっても描き終わらないので、止めました。",
        Failure::Crashed | Failure::Stopped => "描く処理が、途中で止まりました。",
    }
}

fn spot(at: Point<Pixels>) -> Spot {
    Spot {
        x: at.x.into(),
        y: at.y.into(),
    }
}

impl PagePane {
    pub(super) fn new(pages: Pages, sizes: Vec<PageSize>, slides: bool) -> Self {
        let (sheets, zoom) = if slides {
            (Sheets::slides(sizes), Zoom::Whole)
        } else {
            (Sheets::new(sizes), Zoom::Width(1.))
        };
        Self {
            sheets,
            view: View {
                zoom,
                width: 0.,
                height: 0.,
                device: 1.,
            },
            scroll: ScrollHandle::new(),
            pages: Some(pages),
            drawing: None,
            drawn: Vec::new(),
            failed: Vec::new(),
            waits: Vec::new(),
            swiped: None,
            pinched: 1.,
        }
    }

    fn layout_in(&self, view: View) -> Option<Layout<'_>> {
        let zoom = match view.zoom {
            Zoom::Width(most) => self.sheets.zoom_to_width(view.width).clamp(0.01, most),
            Zoom::Whole => self.sheets.zoom_to_whole(view.width, view.height).clamp(0.01, MAX_ZOOM),
            Zoom::At(zoom) => zoom,
        };
        (view.width > 0. && view.height > 0.).then_some(Layout {
            sheets: &self.sheets,
            zoom,
            width: view.width,
            height: view.height,
        })
    }

    /// Where the pages are, once the box is laid out.
    fn layout(&self) -> Option<Layout<'_>> {
        self.layout_in(self.view)
    }

    fn scrolled(&self) -> Spot {
        self.held(self.scroll.offset())
    }

    /// How far the pages are scrolled where they are laid out at `offset`, which can be past their end.
    fn held(&self, offset: Point<Pixels>) -> Spot {
        let scrolled = spot(-offset);
        self.layout().map_or(scrolled, |layout| layout.held(scrolled))
    }

    /// Looks at the pages as `view`, scrolled for what is `at` in the box to stay there.
    fn look(&mut self, view: View, at: Spot) {
        let to = self
            .layout()
            .zip(self.layout_in(view))
            .map(|(before, after)| after.scrolled_from(&before, self.scrolled(), at));
        if let Some(to) = to {
            self.scroll.set_offset(point(px(-to.x), px(-to.y)));
        }
        self.view = view;
    }

    /// What stays where it is as the box or the zoom changes: the middle of a slide, and the top of the pages.
    fn still(&self, view: &View) -> Spot {
        Spot {
            x: view.width / 2.,
            y: if self.sheets.are_slides() { view.height / 2. } else { 0. },
        }
    }

    fn zoom(&mut self, zoom: Zoom) {
        self.look(View { zoom, ..self.view }, self.still(&self.view));
    }

    /// Shows the slide `by` after the one shown, or before it, from its top: whether that is another.
    fn step(&mut self, by: isize) -> bool {
        let steps = self.sheets.step(by);
        if steps {
            self.scroll.set_offset(point(self.scroll.offset().x, px(0.)));
        }
        steps
    }

    /// Goes on through the slides as `key` does through a page in a browser, or to the one beside it: whether it is a key
    /// that does. What is left of a slide higher than the box is seen before the next.
    fn scroll_by(&mut self, key: &str) -> bool {
        let Some(layout) = self.layout().filter(|_| self.sheets.are_slides()) else {
            return false;
        };
        let (at, page) = (self.scrolled(), layout.height * PAGE);
        let (by, y) = match key {
            "left" => (-1, at.y),
            "right" => (1, at.y),
            "home" => (isize::MIN, 0.),
            "end" => (isize::MAX, f32::MAX),
            "up" => (-1, at.y - ARROW),
            "down" => (1, at.y + ARROW),
            "pageup" => (-1, at.y - page),
            "pagedown" => (1, at.y + page),
            _ => return false,
        };
        let to = layout.held(Spot { y, ..at });
        // Less than that is what the zoom is rounded by.
        let is_seen = (to.y - at.y).abs() < 1.;
        if !((is_seen || matches!(key, "left" | "right" | "home" | "end")) && self.step(by)) {
            self.scroll.set_offset(point(px(-to.x), px(-to.y)));
        }
        true
    }

    /// Whether `event` zooms the pages, with the key for that `held` or not. A swipe on a trackpad goes on for a while
    /// after the fingers are off it: it does until its end what it began with, whatever is pressed meanwhile. Linux does
    /// not tell where one starts.
    fn zooms(&mut self, event: &ScrollEvent, held: bool, now: Instant) -> bool {
        if !event.delta.precise() {
            return held;
        }
        let goes_on = (self.swiped)
            .filter(|(_, last)| event.touch_phase != TouchPhase::Started && now.duration_since(*last) < SWIPE);
        let zooms = goes_on.map_or(held, |(zooms, _)| zooms);
        self.swiped = Some((zooms, now));
        zooms
    }

    /// How many times as large `event` makes the pages. Its delta is of how far apart the fingers were before, but on
    /// Linux of how far they were at first.
    fn pinched(&mut self, event: &PinchEvent) -> f32 {
        if !cfg!(target_os = "linux") {
            return 1. + event.delta;
        }
        if event.phase == TouchPhase::Started {
            self.pinched = 1.;
        }
        let before = self.pinched;
        self.pinched = (before + event.delta).max(0.01);
        self.pinched / before
    }

    /// The parts within `margin` of the box, to be drawn the first one first.
    fn near(&self, margin: f32) -> Vec<Part> {
        self.layout()
            .map(|layout| layout.parts(self.scrolled(), margin, self.view.device))
            .unwrap_or_default()
    }

    fn has(&self, part: &Part) -> bool {
        self.drawn.iter().any(|(drawn, _)| drawn == part)
    }

    /// Whether `part` is still to be drawn.
    fn lacks(&self, part: &Part) -> bool {
        let failed = |(page, scale, _): &(usize, f32, _)| *page == part.page && *scale == part.scale;
        !self.has(part) && !self.failed.iter().any(failed)
    }

    /// Which of what is `wanted` to draw now: what is in the box first, and there last what could not be drawn for
    /// another zoom, which can take as long again.
    fn next(&self, wanted: &[Part]) -> Option<Part> {
        let in_box = self.near(0.);
        let failed = |part: &Part| self.failed.iter().any(|(page, ..)| *page == part.page);
        wanted
            .iter()
            .filter(|part| self.lacks(part))
            .min_by_key(|part| (!in_box.contains(part), failed(part)))
            .copied()
    }

    /// Whether what is being drawn is none of what is `wanted`, or is out of the box, where another part waits for it.
    fn keeps_waiting(&self, wanted: &[Part]) -> bool {
        self.drawing.as_ref().is_some_and(|Drawing { part, .. }| {
            let in_box = self.near(0.);
            !wanted.contains(part) || !in_box.contains(part) && in_box.iter().any(|part| self.lacks(part))
        })
    }

    /// Lets go of what is away from the box, and of what was drawn for another zoom once there is what replaces it.
    fn let_go(&mut self, wanted: &[Part]) {
        let Some(layout) = self.layout() else {
            return;
        };
        let device = self.view.device;
        let drawn: Vec<Part> = self.drawn.iter().map(|(part, _)| *part).collect();
        let mut of_use = layout.of_use(&drawn, wanted, self.scrolled(), KEPT, device).into_iter();
        self.drawn.retain(|_| of_use.next().unwrap_or_default());
    }

    /// Goes on with the wait of each page white in the box, and `start`s that of each that was not.
    fn count_waits(&mut self, mut start: impl FnMut(usize) -> Task<()>) {
        let in_box = self.layout().map(|layout| layout.pages(self.scrolled().y, 0.));
        let white: Vec<usize> = (in_box.into_iter().flatten())
            .filter(|page| self.white(*page).is_some())
            .collect();
        self.waits.retain(|wait| white.contains(&wait.page));
        for page in white {
            if !self.waits.iter().any(|wait| wait.page == page) {
                self.waits.push(Wait {
                    page,
                    slow: false,
                    _slow: start(page),
                });
            }
        }
    }

    /// The page being read, from 0.
    fn current(&self) -> usize {
        self.layout().map_or(0, |layout| layout.current(self.scrolled().y))
    }

    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let scrolled = self.scroll.offset();
        let layout = self.layout();
        let (width, height) = layout.map(|layout| layout.content()).unwrap_or_default();
        let pages = layout.map(|layout| {
            layout
                .pages(self.scrolled().y, KEPT)
                .map(|page| self.page(&layout, page))
                .collect::<Vec<_>>()
        });
        let root = cx.entity().downgrade();
        let pinched = root.clone();
        let (wide, high) = layout.map(|layout| layout.overflows()).unwrap_or_default();
        let mut scroller = div()
            .id("file-viewer-pages")
            .debug_selector(|| "file-viewer-pages".into())
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .relative()
                    .flex_none()
                    // Those that fit are as large as the box as it is now, which the bars come over otherwise while it
                    // is made smaller.
                    .map(|pages| if wide { pages.w(px(width)) } else { pages.w_full() })
                    .map(|pages| if high { pages.h(px(height)) } else { pages.h_full() })
                    .children(pages.into_iter().flatten())
                    .children(layout.map(|layout| self.bar_rooms(&layout))),
            );
        // Aslant too, over a page wider than the box.
        scroller.style().allow_concurrent_scroll = Some(wide);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(scroller.scrollbars().handle(&self.scroll))
            .child(
                // Over the box and its bars: what is over it has the wheel before it, which it otherwise scrolls with.
                div()
                    .absolute()
                    .inset_0()
                    .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                        let held = event.modifiers.control || event.modifiers.secondary(cx);
                        let now = cx.background_executor().now();
                        if this.viewed_pages().is_some_and(|pane| pane.zooms(event, held, now)) {
                            let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
                            // A trackpad's pinch comes as one of its own, on every OS: with Ctrl too, this is a wheel.
                            this.zoom_viewed_pages(wheel_factor(up, false), event.position, cx);
                            cx.stop_propagation();
                        }
                    })),
            )
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let device = window.scale_factor();
                        cx.defer(move |cx| {
                            let _ = root.update(cx, |this, cx| this.viewed_pages_laid_out(scrolled, device, cx));
                        });
                        window.insert_hitbox(bounds, HitboxBehavior::Normal)
                    },
                    // `on_pinch` hears of none from a key's press until the pointer moves.
                    move |_, hitbox, window, _| {
                        window.on_mouse_event(move |event: &PinchEvent, phase, window, cx| {
                            if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
                                let _ = pinched.update(cx, |this, cx| this.pinch_viewed_pages(event, cx));
                                cx.stop_propagation();
                            }
                        });
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
    }

    /// What is under the scrollbars, over pages wider than the box: on their white, the thumbs would not be seen. It is
    /// painted where the box is: the bars can scroll it further as it is laid out.
    fn bar_rooms(&self, layout: &Layout) -> impl IntoElement + use<> {
        let (across, down) = layout.overflows();
        let (scroll, bar) = (self.scroll.clone(), px(THICKNESS));
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                let pages = scroll.bounds();
                if across && down {
                    let right = point(pages.right() - bar, pages.top());
                    window.paint_quad(fill(Bounds::new(right, size(bar, pages.size.height)), SURFACE()));
                }
                if across {
                    let under = point(pages.left(), pages.bottom() - bar);
                    window.paint_quad(fill(Bounds::new(under, size(pages.size.width, bar)), SURFACE()));
                }
            },
        )
        .absolute()
        .size_full()
    }

    /// Where the page `page` is white in the box, from the page's top left corner: the first of its parts there that
    /// nothing drawn shows, for another zoom either.
    fn white(&self, page: usize) -> Option<Rect> {
        let layout = self.layout()?;
        let seen = layout.seen(page, self.scrolled());
        let drawn: Vec<Part> = self.drawn.iter().map(|(part, _)| *part).collect();
        (self.near(0.).into_iter())
            .filter(|part| part.page == page)
            .map(|part| layout.on_page(&part).within(seen))
            .find(|area| !layout.shows(&drawn, page, *area))
    }

    /// Why the page `page` is white, or not drawn again as it is zoomed: none where all that is in the box is drawn.
    fn said(&self, page: usize) -> Option<String> {
        if (self.near(0.).iter()).all(|part| part.page != page || self.has(part)) {
            return None;
        }
        let scale = self.layout()?.scale(self.view.device);
        let failed = |(failed, at, _): &&(usize, f32, _)| *failed == page && *at == scale;
        if let Some((_, _, why)) = self.failed.iter().find(failed) {
            let drawn = self.drawn.iter().any(|(part, _)| part.page == page);
            let zoomed = if drawn { "、この倍率では" } else { "" };
            return Some(format!("このページは{zoomed}表示できません。{why}"));
        }
        let slow = self.waits.iter().any(|wait| wait.page == page && wait.slow);
        (slow && self.white(page).is_some()).then(|| "描いています…".to_owned())
    }

    /// A sheet of white, with what is drawn of the page and what is said of it.
    fn page(&self, layout: &Layout, page: usize) -> AnyElement {
        let sheet = layout.page(page);
        let scale = layout.scale(self.view.device);
        let mut drawn: Vec<_> = self.drawn.iter().filter(|(part, _)| part.page == page).collect();
        // Over what is stretched until it is there.
        drawn.sort_by_key(|(part, _)| part.scale == scale);
        // Where it is white in the box, or else at the top of what is in it, however far down the page that is.
        let white = self.white(page);
        let room = if white.is_some() { 48. } else { 12. };
        let on = white.unwrap_or_else(|| layout.seen(page, self.scrolled()));
        let said = self.said(page).map(|said| {
            let selector = format!("file-viewer-page {} {said}", page + 1);
            div()
                .debug_selector(move || selector)
                .absolute()
                .left(px(on.x))
                .top(px(on.y))
                .w(px(on.width))
                .bg(rgb(0xffffff))
                .px_6()
                .py(px(room))
                .text_center()
                .tw_text_sm()
                .text_color(rgb(0x52525c))
                .child(said)
        });
        let parts = drawn.into_iter().map(|(part, image)| {
            let on_page = layout.on_page(part);
            // What is stretched is rounded to the screen's pixels otherwise than what is beside it.
            let over = if part.scale == scale { 0. } else { 1. };
            img(image.clone())
                .absolute()
                .left(px(on_page.x))
                .top(px(on_page.y))
                .w(px(on_page.width + over))
                .h(px(on_page.height + over))
                .object_fit(ObjectFit::Fill)
        });
        div()
            .debug_selector(move || format!("file-viewer-page {}", page + 1))
            .absolute()
            .left(px(sheet.x))
            .top(px(sheet.y))
            .w(px(sheet.width))
            .h(px(sheet.height))
            .overflow_hidden()
            // Paper, whatever the theme.
            .bg(rgb(0xffffff))
            .children(parts)
            .children(said)
            // The edge of the paper, on a surface as light.
            .child(div().absolute().inset_0().border_1().border_color(border()))
            .into_any_element()
    }

    /// Under the box: the page being read, between the buttons to the slides beside it, and how large the pages are shown,
    /// by buttons the keys come to as `stops`.
    pub(super) fn render_options(&self, stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
        let (current, count) = (self.current(), self.sheets.count());
        let place = format!("{} / {count}", current + 1);
        let slides = self.sheets.are_slides();
        let beside = |id: &'static str, next: bool, enabled: bool, tip: &'static str| {
            let (name, glyph, by) = if next {
                ("slide-next", "chevron-right", 1)
            } else {
                ("slide-previous", "chevron-left", -1)
            };
            let button = panel_button(id, enabled)
                .debug_selector(move || id.into())
                .px(px(5.))
                .tooltip(tooltip::text_on_viewer(tip))
                .child(icon(glyph, 14., dim()));
            // At the last slide it does nothing more and keeps the keys, as those of the zoom.
            let press = act(cx, move |this, _, cx| {
                this.change_viewed_pages(cx, |pane| {
                    pane.step(by);
                });
            });
            stops.stop(name, cx).button(button, Some(press)).button_outline()
        };
        let zoom = self.layout().map_or(1., |layout| layout.zoom);
        let step = |id: &'static str, larger: bool, enabled: bool, tip: &'static str| {
            let name = if larger { "zoom-in" } else { "zoom-out" };
            let button = panel_button(id, enabled)
                .debug_selector(move || id.into())
                .px(px(5.))
                .tooltip(tooltip::text_on_viewer(tip))
                .child(icon(name, 14., dim()));
            // At the last step it does nothing more and keeps the keys, as 「保存」 does while it saves.
            let press = act(cx, move |this, _, cx| {
                if enabled {
                    this.change_viewed_pages(cx, |pane| pane.zoom(Zoom::At(next_zoom(zoom, larger))));
                }
            });
            stops.stop(name, cx).button(button, Some(press)).button_outline()
        };
        let fit = |id: &'static str, zoom: Zoom, glyph: &'static str, label: &'static str, tip: &'static str| {
            let button = panel_button(id, true)
                .debug_selector(move || id.into())
                .tooltip(tooltip::text_on_viewer(tip))
                .child(icon(glyph, 14., dim()))
                .child(label);
            let press = act(cx, move |this, _, cx| {
                this.change_viewed_pages(cx, |pane| pane.zoom(zoom));
            });
            let name = if slides { "zoom-whole" } else { "zoom-width" };
            stops.stop(name, cx).button(button, Some(press)).button_outline()
        };
        let shown = format!("{}%", (zoom * 100.).round());
        let (page, percent) = (
            format!("file-viewer-place {place}"),
            format!("file-viewer-zoom {shown}"),
        );
        div()
            .flex_1()
            .flex()
            .items_center()
            .gap(px(6.))
            .children(slides.then(|| beside("file-viewer-previous", false, current > 0, "前のスライド")))
            .child(if slides {
                // As wide for the first slide as for the last: the buttons stay where they are pressed.
                div()
                    .relative()
                    .child(div().invisible().child(format!("{count} / {count}")))
                    .child(
                        div()
                            .debug_selector(move || page)
                            .absolute()
                            .inset_0()
                            .text_center()
                            .whitespace_nowrap()
                            .child(place),
                    )
            } else {
                div().debug_selector(move || page).child(place)
            })
            .children(slides.then(|| beside("file-viewer-next", true, current + 1 < count, "次のスライド")))
            .child(step("file-viewer-zoom-out", false, zoom > MIN_ZOOM, "縮小").ml_auto())
            .child(
                div()
                    .id("file-viewer-zoom")
                    .debug_selector(move || percent)
                    .tooltip(tooltip::text_on_viewer("倍率"))
                    .min_w(px(36.))
                    .text_center()
                    .child(shown),
            )
            .child(step("file-viewer-zoom-in", true, zoom < MAX_ZOOM, "拡大"))
            .child(if slides {
                fit(
                    "file-viewer-zoom-whole",
                    Zoom::Whole,
                    "maximize",
                    "全体を表示",
                    "スライドの全体を、枠に入る大きさにする",
                )
            } else {
                fit(
                    "file-viewer-zoom-width",
                    Zoom::Width(MAX_ZOOM),
                    "move-horizontal",
                    "幅に合わせる",
                    "ページの幅を、枠の幅に合わせる",
                )
            })
    }
}

impl Root {
    fn viewed_pages(&mut self) -> Option<&mut PagePane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Pages(pane) => Some(pane.as_mut()),
            _ => None,
        }
    }

    fn change_viewed_pages(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut PagePane)) {
        if let Some(pane) = self.viewed_pages() {
            change(pane);
            cx.notify();
        }
    }

    /// The keys that go through the slides, whatever of the Viewer has the focus: whether `keystroke` was one of them.
    /// Space presses the button it is on.
    pub(in crate::ui) fn viewed_pages_key(
        &mut self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let on_button = (self.detail_ref()).is_some_and(|detail| detail.viewer_stops.focused(window));
        let Some(pane) = self.viewed_pages() else {
            return false;
        };
        let modifiers = keystroke.modifiers;
        let taken = match keystroke.key.as_str() {
            "space" if on_button || modifiers.control || modifiers.alt || modifiers.platform => false,
            "space" => pane.scroll_by(if modifiers.shift { "pageup" } else { "pagedown" }),
            key => !modifiers.modified() && pane.scroll_by(key),
        };
        if taken {
            cx.notify();
        }
        taken
    }

    /// Zooms the pages by `factor` about `at`, in the window.
    fn zoom_viewed_pages(&mut self, factor: f32, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.change_viewed_pages(cx, |pane| {
            let Some(zoom) = pane.layout().map(|layout| layout.zoom) else {
                return;
            };
            // One smaller or larger than that, to be as wide as the box, is not brought there by a turn the other way.
            let next = (zoom * factor).clamp(MIN_ZOOM.min(zoom), MAX_ZOOM.max(zoom));
            // Pages as wide as the box stay so as it changes.
            if next == zoom {
                return;
            }
            let at = spot(at - pane.scroll.bounds().origin);
            pane.look(
                View {
                    zoom: Zoom::At(next),
                    ..pane.view
                },
                at,
            );
        });
    }

    fn pinch_viewed_pages(&mut self, event: &PinchEvent, cx: &mut Context<Self>) {
        let factor = self.viewed_pages().map_or(1., |pane| pane.pinched(event));
        self.zoom_viewed_pages(factor, event.position, cx);
    }

    /// The box was laid out, with the pages scrolled to `scrolled`, on a screen of `device` pixels to the window's.
    fn viewed_pages_laid_out(&mut self, scrolled: Point<Pixels>, device: f32, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_pages() else {
            return;
        };
        let size = pane.scroll.bounds().size;
        let view = View {
            width: size.width.into(),
            height: size.height.into(),
            device,
            ..pane.view
        };
        let changed = view != pane.view;
        if changed {
            pane.look(view, pane.still(&view));
        }
        // A scrollbar scrolled them as they were laid out. Past their end, they were put back to where they are drawn.
        let (offset, drawn) = (pane.scroll.offset(), pane.held(scrolled));
        let is = spot(-offset);
        let moved = (is.x - drawn.x).abs().max((is.y - drawn.y).abs()) > 1.;
        if changed || moved && offset != scrolled {
            cx.notify();
        }
        self.draw_viewed_pages(cx);
    }

    /// Draws the next part near the box, unless one is being drawn.
    fn draw_viewed_pages(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = self.detail_mut().and_then(|detail| detail.file_viewing.open.as_mut()) else {
            return;
        };
        let Stage::Pages(pane) = &mut viewer.stage else {
            return;
        };
        let wanted = pane.near(DRAWN);
        pane.let_go(&wanted);
        pane.count_waits(|page| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SLOW).await;
                this.update(cx, |this, cx| {
                    this.change_viewed_pages(cx, |pane| {
                        if let Some(wait) = pane.waits.iter_mut().find(|wait| wait.page == page) {
                            wait.slow = true;
                        }
                    });
                })
                .ok();
            })
        });
        if let Some(drawing) = &pane.drawing {
            drawing.unwanted.store(pane.keeps_waiting(&wanted), Ordering::Relaxed);
            return;
        }
        let next = pane.next(&wanted);
        let Some((part, mut pages)) = next.zip(pane.pages.take_if(|_| next.is_some())) else {
            return;
        };
        let (stop, unwanted) = (viewer.stop.clone(), Arc::new(AtomicBool::new(false)));
        let asked = unwanted.clone();
        let drawn = cx.background_executor().spawn(async move {
            let drawn = pages.draw(&part, WITHIN, &asked).and_then(|pixels| {
                RgbaImage::from_raw(part.width, part.height, pixels)
                    .map(|pixels| Arc::new(RenderImage::new([Frame::new(pixels)])))
                    .ok_or(Failure::Crashed)
            });
            (pages, drawn)
        });
        let drawing = cx.spawn(async move |this, cx| {
            let (pages, drawn) = drawn.await;
            this.update(cx, |this, cx| this.viewed_part_drawn(&stop, pages, part, drawn, cx))
                .ok();
        });
        pane.drawing = Some(Drawing {
            part,
            unwanted,
            _drawing: drawing,
        });
    }

    fn viewed_part_drawn(
        &mut self,
        stop: &Arc<AtomicBool>,
        pages: Pages,
        part: Part,
        drawn: Result<Arc<RenderImage>, Failure>,
        cx: &mut Context<Self>,
    ) {
        let Some(Stage::Pages(pane)) = self.file_viewer_of(stop).map(|viewer| &mut viewer.stage) else {
            return;
        };
        pane.pages = Some(pages);
        pane.drawing = None;
        match drawn {
            Ok(image) => pane.drawn.push((part, image)),
            // It went out of view.
            Err(Failure::Stopped) => {}
            Err(failure) => {
                pane.failed.retain(|(page, ..)| *page != part.page);
                pane.failed.push((part.page, part.scale, why_not(&failure)));
            }
        }
        self.draw_viewed_pages(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::ScrollDelta;

    use super::*;

    /// `pages` pages of 600 by 800 points in a box of 1000 by 600, scrolled `down`.
    fn pane(pages: usize, zoom: f32, down: f32) -> PagePane {
        let size = PageSize {
            width: 600.,
            height: 800.,
        };
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(0.), px(-down)));
        PagePane {
            sheets: Sheets::new(vec![size; pages]),
            view: View {
                zoom: Zoom::At(zoom),
                width: 1000.,
                height: 600.,
                device: 1.,
            },
            scroll,
            pages: None,
            drawing: None,
            drawn: Vec::new(),
            failed: Vec::new(),
            waits: Vec::new(),
            swiped: None,
            pinched: 1.,
        }
    }

    /// Draws `part` in no time.
    fn draw(pane: &mut PagePane, part: Part) {
        let image = RenderImage::new([Frame::new(RgbaImage::new(1, 1))]);
        pane.drawn.push((part, Arc::new(image)));
    }

    fn drawing(part: Part) -> Drawing {
        Drawing {
            part,
            unwanted: Arc::default(),
            _drawing: Task::ready(()),
        }
    }

    /// What is white in the box is until it takes long; the pages that begin to be.
    fn wait(pane: &mut PagePane) -> Vec<usize> {
        let mut begun = Vec::new();
        pane.count_waits(|page| {
            begun.push(page);
            Task::ready(())
        });
        for wait in &mut pane.waits {
            wait.slow = true;
        }
        begun
    }

    #[test]
    fn a_page_out_of_the_box_does_not_keep_one_in_it_waiting() {
        // The end of the first page is above the box, as near as pages are drawn.
        let mut pane = pane(3, 1., 1100.);
        let wanted = pane.near(DRAWN);
        let [second, first] = wanted[..] else {
            panic!("{wanted:?}");
        };
        assert_eq!((second.page, first.page), (1, 0));
        assert!(!pane.keeps_waiting(&wanted), "nothing is drawn");
        pane.drawing = Some(drawing(second));
        assert!(!pane.keeps_waiting(&wanted));
        pane.drawing = Some(drawing(first));
        assert!(pane.keeps_waiting(&wanted));
        // Once what is in the box is there, or cannot be.
        pane.failed.push((1, second.scale, "だめだった。"));
        assert!(!pane.keeps_waiting(&wanted));
        pane.failed.clear();
        draw(&mut pane, second);
        assert!(!pane.keeps_waiting(&wanted));
        // One for another zoom.
        pane.view.zoom = Zoom::At(2.);
        assert!(pane.keeps_waiting(&pane.near(DRAWN)));
    }

    #[test]
    fn while_it_goes_on_being_zoomed_one_picture_of_a_page_is_kept() {
        let mut pane = pane(1, 1., 0.);
        for step in 0..20 {
            pane.view.zoom = Zoom::At(1. + step as f32 / 100.);
            let part = pane.near(DRAWN)[0];
            draw(&mut pane, part);
            // It is zoomed again before that is there.
            pane.view.zoom = Zoom::At(3.);
            pane.let_go(&pane.near(DRAWN));
            assert_eq!(pane.drawn.len(), 1, "{step}");
            assert_eq!(pane.drawn[0].0, part);
        }
    }

    #[test]
    fn each_page_says_why_it_is_white() {
        let mut pane = pane(3, 0.5, 0.);
        let parts = pane.near(0.);
        assert!(parts.len() > 1, "{parts:?}");
        assert_eq!(pane.said(0), None);
        assert_eq!(wait(&mut pane), [0, 1]);
        // Also one that waits for the other.
        for page in [0, 1] {
            assert_eq!(pane.said(page).as_deref(), Some("描いています…"));
        }
        draw(&mut pane, parts[1]);
        assert_eq!(pane.said(1), None);
        // It goes on being said of the one still white, whichever is drawn next.
        assert!(wait(&mut pane).is_empty());
        assert_eq!(pane.waits.len(), 1);
        assert_eq!(pane.said(0).as_deref(), Some("描いています…"));

        let scale = parts[0].scale;
        // What was drawn of the second for another zoom is still there.
        pane.drawn.clear();
        let other = Part {
            scale: scale * 2.,
            ..parts[1]
        };
        draw(&mut pane, other);
        for (failure, why) in [
            (Failure::TimedOut, "30 秒たっても描き終わらないので、止めました。"),
            (Failure::Crashed, "描く処理が、途中で止まりました。"),
        ] {
            pane.failed = [0, 1].map(|page| (page, scale, why_not(&failure))).into();
            assert_eq!(pane.said(0), Some(format!("このページは表示できません。{why}")));
            assert_eq!(
                pane.said(1),
                Some(format!("このページは、この倍率では表示できません。{why}"))
            );
        }
    }

    #[test]
    fn what_is_white_of_a_page_drawn_in_parts_says_why() {
        // The box is over the end of one part and the start of the one under it.
        let mut pane = pane(1, 5., 2400.);
        let [above, under] = pane.near(0.)[..] else {
            panic!("{:?}", pane.near(0.));
        };
        draw(&mut pane, above);
        assert_eq!(wait(&mut pane), [0]);
        assert_eq!(pane.said(0).as_deref(), Some("描いています…"));
        // From where it is white to the bottom of the box, on a page 12 pixels down.
        let white = pane.white(0).expect("nothing is drawn there");
        assert_eq!((white.y, white.y + white.height), (under.y as f32, 2988.));
        draw(&mut pane, under);
        assert!(pane.white(0).is_none() && pane.said(0).is_none());
        // Nor of a part that could not be drawn, out of the box.
        pane.failed.push((0, under.scale, "だめだった。"));
        assert_eq!(pane.said(0), None);
        pane.failed.clear();
        // What was drawn for another zoom shows it too.
        pane.scroll.set_offset(point(px(0.), px(0.)));
        pane.view.zoom = Zoom::At(1.);
        let page = pane.near(0.)[0];
        pane.drawn.clear();
        draw(&mut pane, page);
        pane.view.zoom = Zoom::At(5.);
        assert!(pane.white(0).is_none() && pane.said(0).is_none());
    }

    #[test]
    fn a_page_that_was_not_drawn_for_another_zoom_is_tried_after_the_others_in_the_box() {
        // Two pages in the box, and one near it.
        let mut pane = pane(3, 0.4, 0.);
        let wanted = pane.near(DRAWN);
        pane.failed.push((0, 9., "だめだった。"));
        let mut order = Vec::new();
        while let Some(part) = pane.next(&wanted) {
            order.push(part.page);
            pane.drawing = Some(drawing(part));
            assert!(!pane.keeps_waiting(&wanted), "it would be tried again and again");
            draw(&mut pane, part);
        }
        assert_eq!(order, [1, 0, 2]);
    }

    #[test]
    fn a_key_pressed_while_a_swipe_still_scrolls_does_not_zoom() {
        let mut pane = pane(1, 1., 0.);
        let start = Instant::now();
        let mut zooms = |delta: ScrollDelta, touch_phase: TouchPhase, held: bool, after: u64| {
            let event = ScrollEvent {
                delta,
                touch_phase,
                ..ScrollEvent::default()
            };
            pane.zooms(&event, held, start + Duration::from_millis(after))
        };
        let swipe = ScrollDelta::Pixels(point(px(0.), px(-20.)));
        let (started, moved) = (TouchPhase::Started, TouchPhase::Moved);
        assert!(!zooms(swipe, moved, false, 0));
        for after in [16, 32, 100, 180] {
            assert!(!zooms(swipe, moved, true, after), "{after}");
        }
        // Another swipe, begun with the key, until it ends.
        assert!(zooms(swipe, moved, true, 1000));
        assert!(zooms(swipe, moved, false, 1016));
        assert!(!zooms(swipe, moved, false, 2000));
        // One begun before the last has ended, where the OS tells.
        assert!(zooms(swipe, started, true, 2016) && zooms(swipe, moved, false, 2032));
        assert!(!zooms(swipe, started, false, 2048) && !zooms(swipe, moved, true, 2064));
        // A mouse's wheel does not go on by itself.
        let wheel = ScrollDelta::Lines(point(0., -3.));
        assert!(zooms(wheel, moved, true, 2080) && !zooms(wheel, moved, false, 2096));
    }

    #[test]
    fn a_page_grows_as_much_as_the_fingers_that_pinch_it_part() {
        // To twice as far: gpui tells how much farther than at first on Linux, and than before elsewhere.
        let steps = if cfg!(target_os = "linux") {
            [0.25, 0.25, 0.5]
        } else {
            [0.25, 0.2, 1. / 3.]
        };
        let mut pane = pane(1, 1., 0.);
        for _ in 0..2 {
            let start = PinchEvent {
                phase: TouchPhase::Started,
                ..PinchEvent::default()
            };
            assert_eq!(pane.pinched(&start), 1.);
            let grown: f32 = steps
                .into_iter()
                .map(|delta| {
                    let event = PinchEvent {
                        delta,
                        ..PinchEvent::default()
                    };
                    pane.pinched(&event)
                })
                .product();
            assert!((grown - 2.).abs() < 0.001, "{grown}");
        }
    }
}

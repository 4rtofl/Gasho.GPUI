// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of a file in the Viewer, one under another, or its slides, one at a time. What is near the box is drawn one
//! part after another (`pages.rs`), as large as the screen shows it, and drawn again once zoomed: until then, what was
//! drawn is stretched.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gasho_gpui::image_view::{WHEEL_LINE, wheel_factor};
use gpui::{
    AnyElement, Context, ObjectFit, PinchEvent, Pixels, Point, RenderImage, ScrollEvent, ScrollHandle, Task, canvas,
    div, img, point, prelude::*, px, rgb,
};
use image::{Frame, RgbaImage};

use super::super::Root;
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{MUTED_FG, TwText};
use super::super::tooltip;
use super::Stage;
use super::page_layout::{Layout, MAX_ZOOM, MIN_ZOOM, Sheets, Spot, next_zoom};
use super::pages::{PageSize, Pages, Part};
use super::reader::{Failure, WITHIN};

/// How far around the box the pages are drawn, and how far what was drawn is kept, in boxes.
const DRAWN: f32 = 0.5;
const KEPT: f32 = 1.;
/// How long a page is drawn before it says so.
const SLOW: Duration = Duration::from_secs(1);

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
    /// Set while it is out of view.
    unwanted: Arc<AtomicBool>,
    /// It has taken [`SLOW`].
    slow: bool,
    _drawing: Task<()>,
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
    /// The pages that could not be drawn, at which scale, and why.
    failed: Vec<(usize, f32, &'static str)>,
}

fn why_not(failure: &Failure) -> &'static str {
    match failure {
        Failure::TimedOut => "このページは表示できません。30 秒たっても描き終わらないので、止めました。",
        Failure::Crashed | Failure::Stopped => "このページは表示できません。描く処理が、途中で止まりました。",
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
        spot(-self.scroll.offset())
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

    /// Shows the slide `by` after the one shown, or before it, from its top.
    fn step(&mut self, by: isize) {
        if self.sheets.step(by) {
            self.scroll.set_offset(point(self.scroll.offset().x, px(0.)));
        }
    }

    /// The parts to draw, the first one first.
    fn wanted(&self) -> Vec<Part> {
        self.layout()
            .map(|layout| layout.parts(self.scrolled(), DRAWN, self.view.device))
            .unwrap_or_default()
    }

    fn has(&self, part: &Part) -> bool {
        self.drawn.iter().any(|(drawn, _)| drawn == part)
    }

    /// Lets go of what is away from the box, and of what was drawn for another zoom once there is what replaces it.
    fn let_go(&mut self, wanted: &[Part]) {
        let Some(layout) = self.layout() else {
            return;
        };
        let kept = layout.parts(self.scrolled(), KEPT, self.view.device);
        let scale = layout.scale(self.view.device);
        let replaced = |page: usize| {
            wanted
                .iter()
                .filter(|part| part.page == page)
                .all(|part| self.has(part))
        };
        let keeps: Vec<bool> = self
            .drawn
            .iter()
            .map(|(part, _)| {
                kept.contains(part)
                    || part.scale != scale && kept.iter().any(|near| near.page == part.page) && !replaced(part.page)
            })
            .collect();
        let mut keeps = keeps.into_iter();
        self.drawn.retain(|_| keeps.next().unwrap_or_default());
        self.failed.retain(|(_, at, _)| *at == scale);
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
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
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
                            .w(px(width))
                            .h(px(height))
                            .children(pages.into_iter().flatten())
                            // Before the box they are in, which the wheel otherwise scrolls.
                            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                                if event.modifiers.control || event.modifiers.secondary(cx) {
                                    let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
                                    let factor = wheel_factor(up, event.modifiers.control);
                                    this.zoom_viewed_pages(factor, event.position, cx);
                                    cx.stop_propagation();
                                }
                            }))
                            .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                                this.zoom_viewed_pages(1. + event.delta, event.position, cx);
                                cx.stop_propagation();
                            })),
                    )
                    .scrollbars()
                    .handle(&self.scroll),
            )
            .child(
                canvas(
                    move |_, window, cx| {
                        let device = window.scale_factor();
                        cx.defer(move |cx| {
                            let _ = root.update(cx, |this, cx| this.viewed_pages_laid_out(scrolled, device, cx));
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
    }

    /// A sheet of white, with what is drawn of the page or why nothing is.
    fn page(&self, layout: &Layout, page: usize) -> AnyElement {
        let sheet = layout.page(page);
        let scale = layout.scale(self.view.device);
        let failed = self.failed.iter().find(|(failed, ..)| *failed == page);
        let mut drawn: Vec<_> = self.drawn.iter().filter(|(part, _)| part.page == page).collect();
        // Over what is stretched until it is there.
        drawn.sort_by_key(|(part, _)| part.scale == scale);
        let said = match (failed, &self.drawing) {
            (Some((_, _, why)), _) => Some(*why),
            (None, Some(drawing)) if drawing.part.page == page && drawing.slow && drawn.is_empty() => {
                Some("描いています…")
            }
            _ => None,
        };
        let parts = drawn.into_iter().filter(|_| failed.is_none()).map(|(part, image)| {
            let on_page = layout.on_page(part);
            img(image.clone())
                .absolute()
                .left(px(on_page.x))
                .top(px(on_page.y))
                .w(px(on_page.width))
                .h(px(on_page.height))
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
            .children(said.map(|said| {
                div()
                    .debug_selector(move || format!("file-viewer-page {} {said}", page + 1))
                    .px_6()
                    .py(px(48.))
                    .text_center()
                    .tw_text_sm()
                    .text_color(rgb(0x52525c))
                    .child(said)
            }))
            .into_any_element()
    }

    /// Under the box: the page being read, between the buttons to the slides beside it, and how large the pages are shown.
    pub(super) fn render_options(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let (current, count) = (self.current(), self.sheets.count());
        let place = format!("{} / {count}", current + 1);
        let slides = self.sheets.are_slides();
        let beside = |id: &'static str, by: isize, enabled: bool, name: &'static str, tip: &'static str| {
            slides.then(|| {
                panel_button(id, enabled)
                    .debug_selector(move || id.into())
                    .px(px(5.))
                    .tooltip(tooltip::text_on_viewer(tip))
                    .child(icon(name, 14., MUTED_FG()))
                    .when(enabled, |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.change_viewed_pages(cx, |pane| pane.step(by));
                        }))
                    })
            })
        };
        let zoom = self.layout().map_or(1., |layout| layout.zoom);
        let step = |id: &'static str, larger: bool, enabled: bool, tip: &'static str| {
            panel_button(id, enabled)
                .debug_selector(move || id.into())
                .px(px(5.))
                .tooltip(tooltip::text_on_viewer(tip))
                .child(icon(if larger { "zoom-in" } else { "zoom-out" }, 14., MUTED_FG()))
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| {
                        this.change_viewed_pages(cx, |pane| pane.zoom(Zoom::At(next_zoom(zoom, larger))));
                    }))
                })
        };
        let fit = |id: &'static str, zoom: Zoom, name: &'static str, label: &'static str, tip: &'static str| {
            panel_button(id, true)
                .debug_selector(move || id.into())
                .tooltip(tooltip::text_on_viewer(tip))
                .child(icon(name, 14., MUTED_FG()))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_viewed_pages(cx, |pane| pane.zoom(zoom));
                }))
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
            .children(beside(
                "file-viewer-previous",
                -1,
                current > 0,
                "chevron-left",
                "前のスライド",
            ))
            .child(div().debug_selector(move || page).child(place))
            .children(beside(
                "file-viewer-next",
                1,
                current + 1 < count,
                "chevron-right",
                "次のスライド",
            ))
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

    /// Shows the slide `by` after the one shown in the Viewer, or before it.
    pub(in crate::ui) fn step_viewed_slides(&mut self, by: isize, cx: &mut Context<Self>) {
        self.change_viewed_pages(cx, |pane| pane.step(by));
    }

    /// Zooms the pages by `factor` about `at`, in the window.
    fn zoom_viewed_pages(&mut self, factor: f32, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.change_viewed_pages(cx, |pane| {
            let Some(zoom) = pane.layout().map(|layout| layout.zoom) else {
                return;
            };
            // One smaller or larger than that, to be as wide as the box, is not brought there by a turn the other way.
            let next = (zoom * factor).clamp(MIN_ZOOM.min(zoom), MAX_ZOOM.max(zoom));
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
        // Scrolled past the end, they were put back as they were laid out.
        if changed || pane.scroll.offset() != scrolled {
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
        let wanted = pane.wanted();
        pane.let_go(&wanted);
        if let Some(drawing) = &pane.drawing {
            let unwanted = !wanted.contains(&drawing.part);
            drawing.unwanted.store(unwanted, Ordering::Relaxed);
            return;
        }
        let next = wanted
            .into_iter()
            .find(|part| !pane.has(part) && !pane.failed.iter().any(|(page, ..)| *page == part.page));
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
        let slow = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SLOW).await;
            this.update(cx, |this, cx| {
                this.change_viewed_pages(cx, |pane| {
                    if let Some(drawing) = &mut pane.drawing {
                        drawing.slow = true;
                    }
                });
            })
            .ok();
        });
        pane.drawing = Some(Drawing {
            part,
            unwanted,
            slow: false,
            _drawing: drawing,
            _slow: slow,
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
            Err(failure) => pane.failed.push((part.page, part.scale, why_not(&failure))),
        }
        self.draw_viewed_pages(cx);
        cx.notify();
    }
}

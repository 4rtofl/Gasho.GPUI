// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A diagram in the Viewer and in the file panel: whole at first, where the wheel zooms it and a drag moves it, as an
//! image is (`attached_image.rs`), and with the way to save it as a picture. It is painted away from the window, one
//! picture at a time: the whole of it as it fits, and over that, once it is zoomed, what is seen of it as large. The
//! keys come to its tools as to the other buttons of where it is.

use std::sync::Arc;

use gasho_gpui::image_view::{
    Point, Size, View, WHEEL_LINE, changed, fit_scale, fit_view, movable, move_view, wheel_factor,
};
use gpui::{
    App, Bounds, Context, CursorStyle, DispatchPhase, Div, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ObjectFit, PinchEvent, Pixels, Render, RenderImage, ScrollEvent, SharedString, Task, WeakEntity,
    Window, canvas, div, img, prelude::*, px,
};

use super::super::Root;
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::tab_stops::Stop;
use super::super::theme::{MUTED_FG, RADIUS_XL, RED_400, TwText, border, rgb};
use super::super::tooltip;
use super::diagram::{self, Drawing, Saved};
use super::dim;
use super::json_pane::Place;
use super::mermaid::GROUND;

/// The least height it is given, for a small diagram to be zoomed in.
const MIN_HEIGHT: f32 = 160.;

/// What of the diagram to paint: its part `size` large from `from` on, with `scale` of the window's pixels for each of
/// its own.
#[derive(Clone, Copy, PartialEq)]
struct Part {
    /// Which of the diagrams shown one after the other, as the file is written ([`DiagramPane::read_again`]).
    of: usize,
    from: Point,
    size: Size,
    scale: f32,
}

pub(super) struct DiagramPane {
    drawing: Arc<Drawing>,
    /// How many were shown before it.
    of: usize,
    name: SharedString,
    root: WeakEntity<Root>,
    place: Place,
    /// Where it is, once zoomed or moved; until then, it is fitted whole to the stage.
    view: Option<View>,
    /// The stage's bounds in the window as last drawn, and how many of the window's pixels are one of its own.
    stage: Option<(Bounds<Pixels>, f32)>,
    /// Where the pointer was as it is dragged.
    drag: Option<gpui::Point<Pixels>>,
    whole: Option<(Part, Arc<RenderImage>)>,
    seen: Option<(Part, Arc<RenderImage>)>,
    painting: Option<Task<()>>,
    /// It could not be painted, and is not tried again.
    failed: bool,
    saving: bool,
    saved: Option<Saved>,
}

impl DiagramPane {
    pub(super) fn new(
        drawing: Arc<Drawing>,
        name: SharedString,
        root: WeakEntity<Root>,
        place: Place,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(|this, cx| {
            drop_picture(this.whole.take(), cx);
            drop_picture(this.seen.take(), cx);
        })
        .detach();
        Self {
            drawing,
            of: 0,
            name,
            root,
            place,
            view: None,
            stage: None,
            drag: None,
            whole: None,
            seen: None,
            painting: None,
            failed: false,
            saving: false,
            saved: None,
        }
    }

    /// Shows `drawing`, of the same file read again, as large and as far moved as the one before. That stays in view
    /// until this one is painted.
    pub(super) fn read_again(&mut self, drawing: Arc<Drawing>, cx: &mut Context<Self>) {
        self.drawing = drawing;
        self.of += 1;
        self.painting = None;
        self.failed = false;
        self.paint(cx);
        cx.notify();
    }

    /// The stage's size, and where the diagram is in it, once the stage is known.
    fn geometry(&self) -> Option<(Size, View)> {
        let (bounds, _) = self.stage?;
        let stage = Size {
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        };
        if stage.width <= 0. || stage.height <= 0. {
            return None;
        }
        let size = self.drawing.size;
        // A view kept from a stage of another size is put back within this one.
        let view = self.view.map_or_else(
            || fit_view(size, stage),
            |view| move_view(view, size, stage, 1., Point::default(), Point::default()),
        );
        Some((stage, view))
    }

    fn measure(&mut self, bounds: Bounds<Pixels>, pixels: f32, cx: &mut Context<Self>) {
        if self.stage != Some((bounds, pixels)) {
            self.stage = Some((bounds, pixels));
            self.paint(cx);
            cx.notify();
        }
    }

    /// The whole of it as it fits the stage, and what is seen of it where it is larger.
    fn parts(&self) -> Option<(Part, Option<Part>)> {
        let (stage, view) = self.geometry()?;
        let (_, pixels) = self.stage?;
        let size = self.drawing.size;
        let fitted = fit_scale(size, stage);
        let whole = Part {
            of: self.of,
            from: Point::default(),
            size,
            scale: fitted * pixels,
        };
        let seen = (view.scale > fitted).then(|| {
            let from = Point {
                x: (-view.x).max(0.) / view.scale,
                y: (-view.y).max(0.) / view.scale,
            };
            Part {
                of: self.of,
                from,
                size: Size {
                    width: (stage.width / view.scale).min(size.width - from.x),
                    height: (stage.height / view.scale).min(size.height - from.y),
                },
                scale: view.scale * pixels,
            }
        });
        Some((whole, seen))
    }

    /// Paints what is not painted yet as it is seen now, one after the other.
    fn paint(&mut self, cx: &mut Context<Self>) {
        if self.painting.is_some() || self.failed {
            return;
        }
        let Some((whole, seen)) = self.parts() else {
            return;
        };
        if seen.is_none() {
            drop_picture(self.seen.take(), cx);
        }
        let is = |painted: &Option<(Part, Arc<RenderImage>)>, part: Part| {
            painted.as_ref().is_some_and(|(painted, _)| *painted == part)
        };
        let part = if !is(&self.whole, whole) {
            whole
        } else if let Some(seen) = seen.filter(|&seen| !is(&self.seen, seen)) {
            seen
        } else {
            return;
        };
        let drawing = self.drawing.clone();
        let painted = cx
            .background_executor()
            .spawn(async move { drawing.picture(part.from, part.size, part.scale) });
        self.painting = Some(cx.spawn(async move |this, cx| {
            let painted = painted.await;
            this.update(cx, |this, cx| {
                this.painting = None;
                match painted {
                    Some(picture) => {
                        let place = if part == whole { &mut this.whole } else { &mut this.seen };
                        drop_picture(place.replace((part, picture)), cx);
                    }
                    None => this.failed = true,
                }
                this.paint(cx);
                cx.notify();
            })
            .ok();
        }));
    }

    /// Zooms it by `factor` about `at` (in the window) and moves it by `by`.
    fn move_by(&mut self, factor: f32, at: gpui::Point<Pixels>, by: Point, cx: &mut Context<Self>) {
        let (Some((stage, view)), Some((bounds, _))) = (self.geometry(), self.stage) else {
            return;
        };
        let at = Point {
            x: f32::from(at.x - bounds.origin.x),
            y: f32::from(at.y - bounds.origin.y),
        };
        let next = move_view(view, self.drawing.size, stage, factor, at, by);
        // A wheel turned down or a drag while it is shown whole changes nothing, and it stays fitted.
        if changed(view, next) {
            self.view = Some(next);
            self.paint(cx);
            cx.notify();
        }
    }

    fn drag_to(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(last) = self.drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.stop_drag(cx);
            return;
        }
        self.drag = Some(event.position);
        let by = Point {
            x: f32::from(event.position.x - last.x),
            y: f32::from(event.position.y - last.y),
        };
        self.move_by(1., event.position, by, cx);
    }

    fn stop_drag(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            cx.notify();
        }
    }

    fn fit(&mut self, cx: &mut Context<Self>) {
        self.view = None;
        self.paint(cx);
        cx.notify();
    }

    fn open_large(&mut self, cx: &mut Context<Self>) {
        let (drawing, name) = (self.drawing.clone(), self.name.clone());
        self.root
            .update(cx, |root, cx| root.open_diagram(drawing, name, cx))
            .ok();
    }

    /// Asks where to save it, and does, also when what shows it is closed meanwhile, or shows its text: what came of it
    /// is then said there ([`Root::diagram_saved`]).
    fn save(&mut self, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.saving = true;
        self.saved = None;
        cx.notify();
        let root = self.root.clone();
        let session = root
            .read_with(cx, |root, _| root.detail_ref().map(|detail| detail.id))
            .ok()
            .flatten();
        let saving = diagram::save(self.drawing.clone(), &self.name, cx);
        let pane = cx.entity_id();
        cx.spawn(async move |this, cx| {
            let saved = saving.await;
            this.update(cx, |this, cx| {
                this.saving = false;
                this.saved.clone_from(&saved);
                cx.notify();
            })
            .ok();
            if let (Some(saved), Some(session)) = (saved, session) {
                root.update(cx, |root, cx| root.diagram_saved(pane, session, saved, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// The tool `id`, among the parts the keys come to where the diagram is.
    fn stop(&self, id: &'static str, cx: &App) -> Stop {
        match &self.place.within {
            Some(within) => self.place.stops.stop_in(id, within, cx),
            None => self.place.stops.stop(id, cx),
        }
    }

    /// Over the stage: what came of saving it, how large it is shown, and what can be done with it.
    fn render_tools(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let scale = self
            .geometry()
            .map(|(_, view)| format!("{}%", (view.scale * 100.).round()));
        let on_viewer = self.place.within.is_none();
        let tip = |label: &'static str| tooltip::said(label.into(), on_viewer);
        // One waiting for where to save does nothing more and keeps the keys, as the file's 「保存」 does.
        let button = |id: &'static str,
                      (mark, label): (&'static str, &'static str),
                      says: &'static str,
                      enabled: bool,
                      press: fn(&mut Self, &mut Context<Self>)| {
            let button = panel_button(id, enabled)
                .debug_selector(move || id.into())
                .tooltip(tip(says))
                .child(icon(mark, 14., MUTED_FG()))
                .child(label);
            let press = cx.listener(move |this, _: &(), _, cx| press(this, cx));
            self.stop(id, cx)
                .button(
                    button,
                    Some(move |window: &mut Window, cx: &mut App| press(&(), window, cx)),
                )
                .button_outline()
        };
        div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .p_2()
            .border_b_1()
            .border_color(border())
            .tw_text_xs()
            .tabular_nums()
            .text_color(MUTED_FG())
            .children(self.saved.as_ref().map(outcome))
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .children(scale.map(|scale| {
                        let selector = format!("diagram-scale {scale}");
                        div()
                            .id("diagram-scale")
                            .debug_selector(move || selector)
                            .tooltip(tip("倍率"))
                            .child(scale)
                    }))
                    .child(button(
                        "diagram-fit",
                        ("maximize", "全体を表示"),
                        "図の全体が収まる大きさに戻す",
                        true,
                        Self::fit,
                    ))
                    .when(!on_viewer, |b| {
                        b.child(button(
                            "diagram-large",
                            ("maximize", "大きく見る"),
                            "ウィンドウ全体で見る",
                            true,
                            Self::open_large,
                        ))
                    })
                    .child(button(
                        "diagram-save",
                        ("download", "画像で保存"),
                        "図を PNG の画像で、この端末に保存する",
                        !self.saving,
                        Self::save,
                    )),
            )
    }

    fn render_stage(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let size = self.drawing.size;
        let geometry = self.geometry();
        // As high as it is as wide as the stage, where that leaves it no larger than it is laid out.
        let height = match geometry {
            Some((stage, _)) => size.height * (stage.width / size.width).min(1.),
            None => size.height,
        };
        let dragging = self.drag.is_some();
        let measured = cx.entity().downgrade();
        let dragged = measured.clone();
        let place = |(part, picture): &(Part, Arc<RenderImage>), selector: &'static str, view: View| {
            div()
                .debug_selector(move || selector.into())
                .absolute()
                .left(px(view.x + part.from.x * view.scale))
                .top(px(view.y + part.from.y * view.scale))
                .w(px(part.size.width * view.scale))
                .h(px(part.size.height * view.scale))
                .child(img(picture.clone()).size_full().object_fit(ObjectFit::Fill))
        };
        div()
            .id("diagram-stage")
            .debug_selector(|| "diagram-stage".into())
            .relative()
            .flex_grow(1.)
            .flex_shrink(1.)
            .flex_basis(px(height))
            .min_h(px(MIN_HEIGHT))
            .overflow_hidden()
            .rounded_b(px(RADIUS_XL))
            .bg(rgb(GROUND))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let pixels = window.scale_factor();
                        cx.defer(move |cx| {
                            measured.update(cx, |this, cx| this.measure(bounds, pixels, cx)).ok();
                        });
                    },
                    // The pointer goes on moving it outside the stage.
                    move |_, (), window, _| {
                        if !dragging {
                            return;
                        }
                        let released = dragged.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture {
                                dragged.update(cx, |this, cx| this.drag_to(event, cx)).ok();
                            }
                        });
                        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture {
                                released.update(cx, |this, cx| this.stop_drag(cx)).ok();
                            }
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .when_some(geometry, |b, (stage, view)| {
                b.when(movable(view, size, stage), |b| {
                    b.cursor(if dragging {
                        CursorStyle::ClosedHand
                    } else {
                        CursorStyle::OpenHand
                    })
                })
                .children(self.whole.as_ref().map(|whole| place(whole, "diagram-drawn", view)))
                .children(self.seen.as_ref().map(|seen| place(seen, "diagram-part", view)))
            })
            .when(self.failed, |b| {
                b.flex()
                    .items_center()
                    .justify_center()
                    .tw_text_sm()
                    // On the diagram's ground, which is dark in every theme.
                    .text_color(dim())
                    .child("図を描けませんでした。")
            })
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
                let factor = wheel_factor(up, event.modifiers.control);
                this.move_by(factor, event.position, Point::default(), cx);
                cx.stop_propagation();
            }))
            .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                this.move_by(1. + event.delta, event.position, Point::default(), cx);
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.drag = Some(event.position);
                    cx.notify();
                }),
            )
    }
}

impl Render for DiagramPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_auto()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            // They do nothing here, nor in the conversation by the panel, which would go to another page.
            .on_key_down(|event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if !keystroke.modifiers.modified() && matches!(keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                }
            })
            .child(self.render_tools(cx))
            .child(self.render_stage(cx))
    }
}

/// What came of saving a diagram, by its tools.
pub(super) fn outcome(saved: &Saved) -> Div {
    let (said, color) = match saved {
        Ok(said) => (said, MUTED_FG()),
        Err(said) => (said, rgb(RED_400)),
    };
    div()
        .debug_selector(|| "diagram-saved".into())
        .min_w_0()
        .text_color(color)
        .child(said.clone())
}

/// Lets go of a picture the window drew, once what draws it is done.
fn drop_picture(picture: Option<(Part, Arc<RenderImage>)>, cx: &mut App) {
    if let Some((_, image)) = picture {
        cx.defer(move |cx| cx.drop_image(image, None));
    }
}

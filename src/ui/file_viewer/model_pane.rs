// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A 3D model in the Viewer, which a drag turns and the wheel zooms. It is drawn apart from the window
//! (`model/draw.rs`), one picture after another: a rough one as it is moved, which is there soon, and a fine one once it
//! is left alone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use gasho_gpui::image_view::{WHEEL_LINE, wheel_factor};
use gpui::{
    Bounds, Context, CursorStyle, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit,
    PinchEvent, Pixels, Point, RenderImage, ScrollEvent, SharedString, Size, Task, TouchPhase, canvas, div, img,
    prelude::*, px,
};
use image::{Frame as ImageFrame, RgbaImage};

use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::tab_stops::act;
use super::super::theme::{MUTED_FG, RADIUS_XL, TwText as _};
use super::super::tooltip;
use super::super::{Detail, Root};
use super::Stage;
use super::model::Model;
use super::model::draw::{Depths, Frame, Held, View, draw};

/// A model of more triangles is drawn with no more pixels than the window's as it is moved, whatever the screen's.
const MANY: usize = 100_000;
/// The most samples a fine picture has: beyond, one to a pixel.
const MOST_SAMPLES: usize = 16_000_000;
/// How long a picture is drawn at most: triangles as large as the box, a million of them one over another, would keep the
/// processor busy for as long as the model is open.
const LONGEST: Duration = Duration::from_secs(20);

/// The ways to look at it that a button goes back to: with the ids of what the button says, and of its tip.
const VIEWS: [(&str, &str, &str, View); 3] = [
    ("front", "viewer-model-front", "viewer-model-front-tip", View::FRONT),
    ("top", "viewer-model-top", "viewer-model-top-tip", View::TOP),
    ("side", "viewer-model-side", "viewer-model-side-tip", View::SIDE),
];

/// A picture of the model: how it is looked at, in how large a box, and how finely.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    view: View,
    size: Size<Pixels>,
    frame: Frame,
}

struct Drawing {
    look: Look,
    /// It is the fine one.
    fine: bool,
    /// Set once it is of no use, to stop it.
    unwanted: Arc<AtomicBool>,
    _drawing: Task<()>,
}

impl Drop for Drawing {
    fn drop(&mut self) {
        self.unwanted.store(true, Ordering::Relaxed);
    }
}

/// The picture that is there.
struct Drawn {
    look: Look,
    picture: Arc<RenderImage>,
    depths: Depths,
    /// The one of the same view that was to take its place, finer or for another box, and took too long to draw, as it
    /// would the next time too.
    undrawn: Option<Look>,
}

pub(super) struct ModelPane {
    model: Arc<Model>,
    /// Changed by [`Self::look_as`], or by a drag.
    view: View,
    /// The box, as last laid out, and how many of the screen's pixels one of the window's takes.
    stage: Option<(Bounds<Pixels>, f32)>,
    /// Where the pointer was as the model is dragged, and what it holds.
    drag: Option<(Point<Pixels>, Held)>,
    /// How far apart the fingers that pinch are, to how far they were at first.
    pinched: f32,
    drawn: Option<Drawn>,
    drawing: Option<Drawing>,
}

/// `length` with four digits that tell something, or two after the point, but no finer than a file knows it: 12.5,
/// 0.01235, 255.04.
fn length(length: f64) -> String {
    if length == 0. {
        return "0".into();
    }
    if !(1e-6..1e9).contains(&length) {
        return format!("{length:.3e}");
    }
    let before = length.log10().floor();
    let decimals = (3. - before).max((6. - before).min(2.)).max(0.) as usize;
    let digits = format!("{length:.decimals$}");
    if decimals == 0 {
        return digits;
    }
    digits.trim_end_matches('0').trim_end_matches('.').into()
}

/// How far `at`, in the window, is from the middle of `bounds`, and how large they are.
fn in_box(bounds: Bounds<Pixels>, at: Point<Pixels>) -> ([f32; 2], [f32; 2]) {
    let (at, size) = (at - bounds.center(), bounds.size);
    ([at.x.into(), at.y.into()], [size.width.into(), size.height.into()])
}

impl ModelPane {
    pub(super) fn new(model: Model) -> Self {
        Self {
            view: View::first(model.size),
            model: Arc::new(model),
            stage: None,
            drag: None,
            pinched: 1.,
            drawn: None,
            drawing: None,
        }
    }

    /// Looks at it as `view` does. What is held of it as it is dragged is seen elsewhere from then on.
    pub(super) fn look_as(&mut self, view: View) {
        self.view = view;
        if let Some((_, held)) = &mut self.drag {
            *held = held.seen_as(&view);
        }
    }

    /// The rough picture to draw of it as it is looked at now, and the fine one, once the box is laid out.
    fn looks(&self) -> Option<[Look; 2]> {
        let (Bounds { size, .. }, device) = self.stage?;
        let frame = |scale: f32, smooth: usize| Frame::new([size.width.into(), size.height.into()], scale, smooth);
        let mut fine = frame(device, 1);
        let rough = if self.model.count() > MANY {
            frame(device.min(1.), 1)
        } else {
            fine
        };
        if rough.width == 0 || rough.height == 0 {
            return None;
        }
        if fine.width * fine.height * 4 <= MOST_SAMPLES {
            fine = frame(device, 2);
        }
        let view = self.view;
        Some([rough, fine].map(|frame| Look { view, size, frame }))
    }

    /// How large the picture that is there is shown, which was drawn for a box of `size`. As the window is made larger or
    /// smaller, the box is another until it is drawn again: the model is as large and in as good a shape as it will be.
    fn shown(&self, size: Size<Pixels>) -> Size<Pixels> {
        let least = |size: Size<Pixels>| size.width.min(size.height);
        let now = self.stage.map_or(size, |(bounds, _)| bounds.size);
        let grown = least(now) / least(size);
        size.map(|side| side * grown)
    }

    /// The picture to draw next, when the one that is there is not what is to be seen.
    fn wanted(&self) -> Option<Look> {
        let [rough, fine] = self.looks()?;
        let Some(drawn) = &self.drawn else {
            return Some(rough);
        };
        let look = if drawn.look == fine {
            None
        } else if drawn.look == rough {
            self.drag.is_none().then_some(fine)
        } else {
            Some(rough)
        };
        look.filter(|_| look != drawn.undrawn)
    }

    fn is_fine(&self, look: Look) -> bool {
        self.looks().is_some_and(|[rough, _]| look != rough)
    }

    /// Whether the picture being drawn is of no more use. A rough one is shown all the same: what is moved without a stop
    /// would otherwise not be seen to move.
    fn outdated(&self) -> bool {
        (self.drawing.as_ref()).is_some_and(|drawing| drawing.fine && self.wanted() != Some(drawing.look))
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn view(&self) -> View {
        self.view
    }

    /// How the picture that is there looks at it.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn drawn_view(&self) -> Option<View> {
        self.drawn.as_ref().map(|drawn| drawn.look.view)
    }

    /// Whether the picture that is there is the fine one of how it is looked at.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_drawn_finely(&self) -> bool {
        self.looks()
            .zip(self.drawn.as_ref())
            .is_some_and(|([_, fine], drawn)| drawn.look == fine)
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_drawing(&self) -> bool {
        self.drawing.is_some()
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn is_drawing_finely(&self) -> bool {
        self.drawing.as_ref().is_some_and(|drawing| drawing.fine)
    }

    /// How many times as large `event` makes the model. Its delta is of how far apart the fingers were before, but on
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

    /// How deep, how wide and how high it is.
    fn size(&self) -> String {
        let [width, height, depth] = self.model.size.map(length);
        let id = if self.model.meters {
            "viewer-model-size-meters"
        } else {
            "viewer-model-size"
        };
        i18n::text_with(
            id,
            [
                ("depth", depth.into()),
                ("width", width.into()),
                ("height", height.into()),
            ],
        )
    }

    pub(super) fn render(&self, cx: &Context<Root>) -> impl IntoElement + use<> {
        let root = cx.entity().downgrade();
        let (dragged, pinched) = (root.clone(), root.clone());
        let held = self.drag.is_some();
        div()
            .id("file-viewer-model")
            .debug_selector(|| "file-viewer-model".into())
            .relative()
            .flex_1()
            .min_h_0()
            .cursor(CursorStyle::OpenHand)
            .children(self.drawn.as_ref().map(|drawn| {
                let Size { width, height } = self.shown(drawn.look.size);
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(
                        img(drawn.picture.clone())
                            .debug_selector(|| "file-viewer-model-drawn".into())
                            .flex_none()
                            .w(width)
                            .h(height)
                            // What the box hides, it cuts off straight: its corners are round, in a border of 1.
                            .rounded(px(RADIUS_XL - 1.))
                            .object_fit(ObjectFit::Fill),
                    )
            }))
            .children(self.drawn.is_none().then(|| {
                // As it was said while the file was read.
                let loading = SharedString::from(i18n::text("viewer-loading"));
                let selector = format!("file-viewer-said {loading}");
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(icon("file-text", 40., MUTED_FG()))
                    .child(div().debug_selector(move || selector).child(loading))
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let device = window.scale_factor();
                        cx.defer(move |cx| {
                            let _ = root.update(cx, |this, cx| this.viewed_model_laid_out(bounds, device, cx));
                        });
                        window.insert_hitbox(bounds, HitboxBehavior::Normal)
                    },
                    move |_, hitbox, window, _| {
                        // Also where the pointer goes on out of the box.
                        if held {
                            window.set_window_cursor_style(CursorStyle::ClosedHand);
                        }
                        // `on_pinch` hears of none from a key's press until the pointer moves.
                        window.on_mouse_event(move |event: &PinchEvent, phase, window, cx| {
                            if phase.bubble() && hitbox.should_handle_scroll(window) {
                                let _ = pinched.update(cx, |this, cx| this.pinch_viewed_model(event, cx));
                                cx.stop_propagation();
                            }
                        });
                        // Wherever the pointer goes in the window, until the button is let go of: that may come before
                        // the window has drawn that it went down.
                        let moved = dragged.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase.bubble() {
                                let _ = moved.update(cx, |this, cx| this.drag_viewed_model(event, cx));
                            }
                        });
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase.bubble() && event.button == MouseButton::Left {
                                let _ = dragged.update(cx, |this, cx| this.let_go_of_viewed_model(cx));
                            }
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.change_viewed_model(cx, |pane| {
                        let Some((bounds, _)) = pane.stage else {
                            return;
                        };
                        let (at, size) = in_box(bounds, event.position);
                        let depths = pane.drawn.as_ref().map(|drawn| &drawn.depths);
                        pane.drag = Some((event.position, pane.view.held(at, size, depths)));
                    });
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
                this.zoom_viewed_model(wheel_factor(up, event.modifiers.control), event.position, cx);
                cx.stop_propagation();
            }))
    }

    /// Under the box: how large the model is, how many triangles it is made of, and the ways to look at it.
    pub(super) fn render_options(&self, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
        let size = self.size();
        let count = i18n::text_with("viewer-model-triangles", [("count", self.model.count().into())]);
        let tip = if self.model.meters {
            i18n::text("viewer-model-size-meters-tip")
        } else {
            let up = if self.model.z_up { "z" } else { "y" };
            i18n::text_with("viewer-model-size-tip", [("up", up.into())]).into()
        };
        let (size_selector, count_selector) =
            (format!("file-viewer-size {size}"), format!("file-viewer-count {count}"));
        div()
            .flex_1()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .child(
                div()
                    .id("file-viewer-size")
                    .debug_selector(move || size_selector)
                    .tooltip(tooltip::text_on_viewer(tip))
                    .child(size),
            )
            .child(div().debug_selector(move || count_selector).child(count))
            .children(self.model.pictures_missing.then(|| {
                div()
                    .debug_selector(|| "file-viewer-pictures-missing".into())
                    .child(SharedString::from(i18n::text("viewer-model-pictures-missing")))
            }))
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(VIEWS.map(|(id, name, tip, view)| {
                        let named = SharedString::from(format!("file-viewer-{id}"));
                        let shows = view.shows(self.model.size);
                        let tip = if shows { tip } else { "viewer-model-flat-tip" };
                        let button = panel_button(named.clone(), shows)
                            .debug_selector(move || named.into())
                            .tooltip(tooltip::text_on_viewer(i18n::text(tip)))
                            .child(SharedString::from(i18n::text(name)));
                        let press = act(cx, move |this, _, cx| {
                            this.change_viewed_model(cx, |pane| pane.look_as(view));
                        });
                        (detail.viewer_stops.stop(id, cx))
                            .button(button, shows.then_some(press))
                            .button_outline()
                    })),
            )
    }
}

impl Root {
    fn viewed_model(&mut self) -> Option<&mut ModelPane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Model(pane) => Some(pane.as_mut()),
            _ => None,
        }
    }

    pub(super) fn change_viewed_model(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut ModelPane)) {
        if let Some(pane) = self.viewed_model() {
            change(pane);
            self.draw_viewed_model(cx);
            self.redraw_viewer(cx);
        }
    }

    /// Has the Viewer drawn again, and nothing that is behind it: this is done again and again as the model is turned, and
    /// a panel may lay a long file out anew each time.
    fn redraw_viewer(&self, cx: &mut Context<Self>) {
        self.parts.overlays.update(cx, |_, cx| cx.notify());
    }

    fn viewed_model_laid_out(&mut self, bounds: Bounds<Pixels>, device: f32, cx: &mut Context<Self>) {
        let stage = Some((bounds, device));
        if self.viewed_model().is_some_and(|pane| pane.stage != stage) {
            self.change_viewed_model(cx, |pane| pane.stage = stage);
        }
    }

    fn viewed_model_dragged(&mut self) -> bool {
        self.viewed_model().is_some_and(|pane| pane.drag.is_some())
    }

    fn let_go_of_viewed_model(&mut self, cx: &mut Context<Self>) {
        if self.viewed_model_dragged() {
            self.change_viewed_model(cx, |pane| pane.drag = None);
        }
    }

    fn drag_viewed_model(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some((last, held)) = self.viewed_model().and_then(|pane| pane.drag) else {
            return;
        };
        // macOS tells where the pointer is again and again as the button is held.
        if event.pressed_button == Some(MouseButton::Left) && event.position == last {
            return;
        }
        self.change_viewed_model(cx, |pane| {
            // Let go of outside the window.
            if event.pressed_button != Some(MouseButton::Left) {
                pane.drag = None;
            } else {
                pane.drag = Some((event.position, held));
                let by = event.position - last;
                pane.view = (pane.view).turned_about([by.x.into(), by.y.into()], &held, pane.model.half());
            }
        });
    }

    /// Zooms the model by `factor` about `at`, in the window.
    fn zoom_viewed_model(&mut self, factor: f32, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_model() else {
            return;
        };
        let Some((bounds, _)) = pane.stage else {
            return;
        };
        let (at, size) = in_box(bounds, at);
        let view = pane.view.zoomed(factor, at, size, pane.model.half());
        // The wheel may have turned to the side alone.
        if view != pane.view {
            self.change_viewed_model(cx, |pane| pane.look_as(view));
        }
    }

    fn pinch_viewed_model(&mut self, event: &PinchEvent, cx: &mut Context<Self>) {
        let factor = self.viewed_model().map_or(1., |pane| pane.pinched(event));
        self.zoom_viewed_model(factor, event.position, cx);
    }

    /// Draws the next picture of the model, unless one is being drawn.
    fn draw_viewed_model(&mut self, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_model() else {
            return;
        };
        if let Some(drawing) = &pane.drawing {
            if pane.outdated() {
                drawing.unwanted.store(true, Ordering::Relaxed);
            }
            return;
        }
        let Some(look) = pane.wanted() else {
            return;
        };
        let (model, unwanted) = (pane.model.clone(), Arc::new(AtomicBool::new(false)));
        let asked = unwanted.clone();
        let drawn = cx.background_executor().spawn(async move {
            let Frame { width, height, .. } = look.frame;
            let (pixels, depths) = draw(&model, look.view, look.frame, &asked, Instant::now() + LONGEST)?;
            let picture = RgbaImage::from_raw(width as u32, height as u32, pixels)?;
            Some((Arc::new(RenderImage::new([ImageFrame::new(picture)])), depths))
        });
        let drawing = cx.spawn(async move |this, cx| {
            let drawn = drawn.await;
            this.update(cx, |this, cx| this.viewed_model_drawn(look, drawn, cx))
                .ok();
        });
        pane.drawing = Some(Drawing {
            look,
            fine: pane.is_fine(look),
            unwanted,
            _drawing: drawing,
        });
    }

    /// The picture being drawn is there; none, when it was stopped or could not be drawn.
    fn viewed_model_drawn(&mut self, look: Look, drawn: Option<(Arc<RenderImage>, Depths)>, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_model() else {
            return;
        };
        let Some(drawing) = pane.drawing.take() else {
            return;
        };
        match drawn {
            Some((picture, depths)) => {
                pane.drawn = Some(Drawn {
                    look,
                    picture,
                    depths,
                    undrawn: None,
                });
            }
            None if drawing.unwanted.load(Ordering::Relaxed) => {}
            // It may be as the model is looked at by now.
            None if pane.wanted() != Some(look) => {}
            None => match &mut pane.drawn {
                // It is looked at as before, and turned from there.
                Some(there) if there.look.view != look.view => {
                    let view = there.look.view;
                    pane.look_as(view);
                }
                Some(there) => there.undrawn = Some(look),
                None => {
                    if let Some(viewer) = self.detail_mut().and_then(|detail| detail.file_viewing.open.as_mut()) {
                        viewer.stage = Stage::Said(i18n::text("viewer-model-too-complex").into());
                        cx.notify();
                    }
                    return;
                }
            },
        }
        self.draw_viewed_model(cx);
        self.redraw_viewer(cx);
    }

    /// The picture being drawn is not done in as long as one is drawn at most.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn viewed_model_took_too_long(&mut self, cx: &mut Context<Self>) {
        let drawing = self.viewed_model().and_then(|pane| pane.drawing.as_ref());
        let look = drawing.expect("a picture is being drawn").look;
        self.viewed_model_drawn(look, None, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::super::formats::Contents;
    use super::super::model::read_obj;
    use super::*;

    #[test]
    fn a_length_is_told_as_finely_as_it_is_made_and_no_finer_than_it_is_known() {
        for (told, expected) in [
            (0., "0"),
            (12.5, "12.5"),
            (255.04, "255.04"),
            (1234.5, "1234.5"),
            (30.000001, "30"),
            (0.0123456, "0.01235"),
            (999.996, "1000"),
            (123456.789, "123456.8"),
            (0.00000012, "1.200e-7"),
            (12345678901., "1.235e10"),
        ] {
            assert_eq!(length(told), expected);
        }
    }

    #[test]
    fn a_model_grows_as_much_as_the_fingers_that_pinch_it_part() {
        let Contents::Model(model) = read_obj(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_vec()) else {
            panic!("it is a model");
        };
        let mut pane = ModelPane::new(*model);
        // To twice as far: gpui tells how much farther than at first on Linux, and than before elsewhere.
        let steps = if cfg!(target_os = "linux") {
            [0.25, 0.25, 0.5]
        } else {
            [0.25, 0.2, 1. / 3.]
        };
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

    // Or the model would jump as it is dragged on.
    #[test]
    fn what_is_held_of_a_model_is_where_it_is_seen_once_it_is_zoomed() {
        let Contents::Model(model) = read_obj(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_vec()) else {
            panic!("it is a model");
        };
        let mut pane = ModelPane::new(*model);
        let size = [1000., 400.];
        let held = pane.view.held([60., 20.], size, None);
        pane.drag = Some((Point::default(), held));
        // Elsewhere than in the middle, where nothing would move.
        let zoomed = pane.view.zoomed(2., [-30., 40.], size, pane.model.half());
        pane.look_as(zoomed);
        let (_, now) = pane.drag.expect("it is still held");
        assert_ne!(now, held);
        assert_eq!(now, held.seen_as(&zoomed));
    }

    // Also on a screen where the fine picture has so many pixels that it takes one sample of each, as a rough one does.
    #[test]
    fn a_fine_picture_is_given_up_as_the_model_is_turned_and_a_rough_one_is_not() {
        let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\n".to_owned() + &"f 1 2 3\n".repeat(MANY + 1);
        let Contents::Model(model) = read_obj(text.into()) else {
            panic!("it is a model");
        };
        let mut pane = ModelPane::new(*model);
        for width in [400., 2400.] {
            let bounds = Bounds::new(Point::default(), gpui::size(px(width), px(width / 2.)));
            pane.stage = Some((bounds, 2.));
            for (at, given_up) in [(0, false), (1, true)] {
                pane.view = View::FRONT;
                let look = pane.looks().expect("the box is laid out")[at];
                pane.drawing = Some(Drawing {
                    look,
                    fine: pane.is_fine(look),
                    unwanted: Arc::default(),
                    _drawing: Task::ready(()),
                });
                pane.view = View::TOP;
                assert_eq!(pane.outdated(), given_up, "{width}, {look:?}");
            }
        }
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An image the user sent, opened from its chip in the conversation over the whole window, where the wheel zooms it and
//! a drag moves it: gasho-web's `AttachmentDialog` with its `AttachedImage` (components/attachments.tsx,
//! image-preview.tsx). It is read through gasho-hub's `/media/` and kept with the images Claude sent, so that once read
//! it opens again while the working server is away. Closing it leaves the conversation where it was.

use crate::ui::touch::ScrollsDown as _;
use gasho_gpui::i18n;
use gasho_gpui::image_view::{Point, Size, View, WHEEL_LINE, changed, fit_view, movable, move_view, wheel_factor};
use gasho_gpui::media_controller::{Media, Outcome};
use gpui::{
    Bounds, Context, CursorStyle, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, ObjectFit, PinchEvent,
    Pixels, RenderImage, ScrollEvent, SharedString, canvas, checkerboard, div, fill, img, prelude::*, px, rgba,
};

use super::anim::HoverColorsExt;
use super::detail::{VIEWER_BUTTON, viewer_icon};
use super::dock_panel::panel_button;
use super::focus_ring::watch_pointer;
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{Stops, act};
use super::theme::{MUTED_FG, RADIUS_XL, TwText, border, overlay, rgb};
use super::{Root, Screen, enter, icons::icon, media::ImageState, tooltip, trial, window_controls};

/// The image open over the whole window, by its path on the working server.
pub struct AttachedViewer {
    pub(super) path: String,
    pub(super) name: String,
    /// Where the image is, once zoomed or moved; until then, it is fitted whole to the stage.
    view: Option<View>,
    /// The stage's bounds in the window, as last drawn.
    stage: Option<Bounds<Pixels>>,
    /// Where the pointer was as the image is dragged.
    drag: Option<gpui::Point<Pixels>>,
    /// Its frames, where it has several (the trial feature animated-images).
    pub(super) playback: trial::Playback,
    /// It takes the place of a file open over the window (`file_viewer.rs`), and gives it back.
    pub(super) in_file: bool,
}

impl AttachedViewer {
    pub(super) fn new(path: String, name: String, in_file: bool) -> Self {
        Self {
            path,
            name,
            in_file,
            view: None,
            stage: None,
            drag: None,
            playback: Default::default(),
        }
    }
}

/// What the viewer shows in the image's place while it has none to show: nothing while it is read (gasho-web's image is
/// not shown until it has come), and why it cannot be shown when it cannot.
#[derive(Debug, PartialEq)]
enum StandIn {
    Loading,
    Cannot,
}

fn stand_in(entry: Option<&ImageState>, online: bool) -> Option<StandIn> {
    match entry {
        Some(Media::Done(Outcome::Loaded(_))) => None,
        Some(Media::Reading(_)) => Some(StandIn::Loading),
        None if online => Some(StandIn::Loading),
        None | Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))) => Some(StandIn::Cannot),
    }
}

/// Why the image cannot be shown.
fn why_not(entry: Option<&ImageState>) -> String {
    let why = match entry {
        Some(Media::Done(Outcome::Unsupported(mime))) => trial::not_drawn(mime),
        _ => None,
    };
    why.map_or_else(
        || i18n::text("conversation-viewer-unreadable").into_owned(),
        |why| i18n::text_with("images-why", [("why", why.into())]),
    )
}

/// The image's size and the stage's, and where the image is in the stage; none until both are known.
fn geometry(image: &RenderImage, viewer: &AttachedViewer) -> Option<(Size, Bounds<Pixels>, View)> {
    let bounds = viewer.stage?;
    let size = image.size(0);
    let natural = Size {
        width: size.width.0 as f32,
        height: size.height.0 as f32,
    };
    let stage = Size {
        width: f32::from(bounds.size.width),
        height: f32::from(bounds.size.height),
    };
    if natural.width <= 0. || natural.height <= 0. || stage.width <= 0. || stage.height <= 0. {
        return None;
    }
    // A view kept from a stage of another size is put back within this one.
    let view = viewer.view.map_or_else(
        || fit_view(natural, stage),
        |view| move_view(view, natural, stage, 1., Point::default(), Point::default()),
    );
    Some((natural, bounds, view))
}

impl Root {
    /// Opens the image the user sent as `name`, at `path` on the working server, reading it unless it was read.
    pub(super) fn open_attached_image(&mut self, path: String, name: String, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let online = live.open_session().is_some_and(|(machine, _)| machine.connected);
        let Some(detail) = &mut live.detail else {
            return;
        };
        let read = online.then(|| detail.media.want_opened(&path)).flatten();
        detail.viewer = None;
        detail.attached = Some(AttachedViewer::new(path, name, false));
        if let Some(read) = read {
            self.read_image(read, cx);
        }
        cx.notify();
    }

    fn attached_geometry(&self) -> Option<(Size, Bounds<Pixels>, View)> {
        let detail = self.detail_ref()?;
        let viewer = detail.attached.as_ref()?;
        match detail.media.get(&viewer.path) {
            Some(Media::Done(Outcome::Loaded(image))) => geometry(image, viewer),
            _ => None,
        }
    }

    fn measure_attached_image(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut())
            && viewer.stage != Some(bounds)
        {
            viewer.stage = Some(bounds);
            cx.notify();
        }
    }

    /// Zooms the image by `factor` about `at` (in the window) and moves it by `by`.
    fn move_attached_image(&mut self, factor: f32, at: gpui::Point<Pixels>, by: Point, cx: &mut Context<Self>) {
        let Some((natural, bounds, view)) = self.attached_geometry() else {
            return;
        };
        let stage = Size {
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        };
        let at = Point {
            x: f32::from(at.x - bounds.origin.x),
            y: f32::from(at.y - bounds.origin.y),
        };
        let next = move_view(view, natural, stage, factor, at, by);
        // A wheel turned down or a drag while the whole image is shown changes nothing, and it stays fitted.
        if changed(view, next)
            && let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut())
        {
            viewer.view = Some(next);
            cx.notify();
        }
    }

    fn zoom_attached_image(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let up = f32::from(event.delta.pixel_delta(px(WHEEL_LINE)).y);
        let factor = wheel_factor(up, event.modifiers.control);
        self.move_attached_image(factor, event.position, Point::default(), cx);
    }

    fn start_attached_image_drag(&mut self, at: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut()) {
            viewer.drag = Some(at);
            cx.notify();
        }
    }

    pub(super) fn drag_attached_image(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(last) = self.detail_ref().and_then(|d| d.attached.as_ref()).and_then(|v| v.drag) else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.stop_attached_image_drag(cx);
            return;
        }
        if let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut()) {
            viewer.drag = Some(event.position);
        }
        let by = Point {
            x: f32::from(event.position.x - last.x),
            y: f32::from(event.position.y - last.y),
        };
        self.move_attached_image(1., event.position, by, cx);
    }

    pub(super) fn stop_attached_image_drag(&mut self, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut())
            && viewer.drag.take().is_some()
        {
            cx.notify();
        }
    }

    fn fit_attached_image(&mut self, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.attached.as_mut()) {
            viewer.view = None;
            cx.notify();
        }
    }
}

/// The image over the whole window, as gasho-web's `AttachmentDialog` with its `AttachedImage`: its name and the close
/// button above it, the box it is shown in (70 % of the window high, with squares behind where the image is
/// transparent), and under it its size, how large it is shown, and the way back to the whole image. Esc closes it too.
/// Its backdrop and what it shows each fade in. `window`: the window's size, which the box and the margins follow; the
/// keys come to its buttons by `stops`.
pub(super) fn render(
    entry: Option<&ImageState>,
    viewer: &AttachedViewer,
    online: bool,
    window: gpui::Size<Pixels>,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let image = match entry {
        Some(Media::Done(Outcome::Loaded(image))) => Some(image.clone()),
        _ => None,
    };
    let note = image.as_ref().and_then(trial::image_note);
    let why = why_not(entry);
    let geometry = image.as_ref().and_then(|image| geometry(image, viewer));
    // gasho-web's `sm:`, from 640px on: wider margins.
    let wide = window.width >= px(640.);
    let root = cx.entity().downgrade();
    let stage = div()
        .id("attached-viewer-stage")
        .debug_selector(|| "attached-viewer-stage".into())
        .relative()
        .flex_none()
        .w_full()
        .h(window.height * 0.7)
        .overflow_hidden()
        .rounded(px(RADIUS_XL))
        .child(
            canvas(
                move |bounds, _, cx| {
                    cx.defer(move |cx| {
                        let _ = root.update(cx, |this, cx| this.measure_attached_image(bounds, cx));
                    });
                },
                // Squares of 8px where the image is transparent, as gasho-web's `BOX`.
                |bounds, _, window, _| {
                    let squares = checkerboard(overlay(0x0d), 8. * window.scale_factor());
                    window.paint_quad(fill(bounds, squares).corner_radii(px(RADIUS_XL)));
                },
            )
            .absolute()
            .size_full(),
        );
    let controls = image.as_ref().and_then(|image| {
        let stop = |id: &'static str| stops.stop(id, cx);
        // The ring of the button that closes it.
        let ring = rgba(0xffffff99);
        trial::frame_controls(&viewer.playback, image, rgb(0xffffff), ring, viewer.in_file, stop, cx)
    });
    let stage = match (image, stand_in(entry, online)) {
        (Some(image), _) => {
            let dragging = viewer.drag.is_some();
            stage
                .when_some(geometry, |b, (natural, bounds, view)| {
                    let stage = Size {
                        width: f32::from(bounds.size.width),
                        height: f32::from(bounds.size.height),
                    };
                    b.when(movable(view, natural, stage), |b| {
                        b.cursor(if dragging {
                            CursorStyle::ClosedHand
                        } else {
                            CursorStyle::OpenHand
                        })
                    })
                    .child(trial::played(
                        &viewer.playback,
                        &image,
                        img(image.clone())
                            .absolute()
                            .left(px(view.x))
                            .top(px(view.y))
                            .w(px(natural.width * view.scale))
                            .h(px(natural.height * view.scale))
                            .object_fit(ObjectFit::Fill),
                    ))
                })
                .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                    this.zoom_attached_image(event, cx);
                    cx.stop_propagation();
                }))
                .on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
                    this.move_attached_image(1. + event.delta, event.position, Point::default(), cx);
                    cx.stop_propagation();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.start_attached_image_drag(event.position, cx);
                    }),
                )
        }
        (None, Some(StandIn::Cannot)) => stage.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .px(px(56.))
                .py_6()
                .text_center()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(trial::on_lines(div()).child(why)),
        ),
        (None, _) => stage,
    };
    // Drawn over the image, as a border is over what its box clips.
    let stage = stage.child(
        div()
            .absolute()
            .inset_0()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border()),
    );
    let info = geometry.map(|(natural, _, view)| {
        // In the colour of the line it is in.
        let fit = panel_button("attached-viewer-fit", true)
            .debug_selector(|| "attached-viewer-fit".into())
            .tooltip(tooltip::said(
                i18n::text("conversation-viewer-fit-tip").into(),
                viewer.in_file,
            ))
            .child(icon("maximize", 14., MUTED_FG()))
            .child(i18n::text("conversation-viewer-fit"));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .tw_text_xs()
            .tabular_nums()
            .text_color(MUTED_FG())
            .child(format!("{} × {} px", natural.width, natural.height))
            .children(note.map(|note| div().debug_selector(|| "attached-viewer-pages".into()).child(note)))
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .id("attached-viewer-scale")
                            .tooltip(tooltip::said(
                                i18n::text("conversation-viewer-scale").into(),
                                viewer.in_file,
                            ))
                            .child(format!("{}%", (view.scale * 100.).round())),
                    )
                    .child(
                        stops
                            .stop("fit", cx)
                            .button(fit, Some(act(cx, |this, _, cx| this.fit_attached_image(cx))))
                            .button_outline(),
                    ),
            )
    });
    let close = div()
        .id("attached-viewer-close")
        .debug_selector(|| "attached-viewer-close".into())
        .tooltip(tooltip::said(i18n::text("common-close-esc").into(), viewer.in_file))
        .size(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover_now(|b| b.bg(rgba(0xffffff1a)))
        .hover_group(VIEWER_BUTTON)
        .child(viewer_icon("x", 20.));
    let shown = watch_pointer(div())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .px(px(if wide { 12. } else { 8. }))
                // As the file's: it ends where the window's own buttons begin.
                .when(viewer.in_file && window_controls::shown(), |b| {
                    b.pr(px(window_controls::WIDTH + 8.))
                })
                // …and it begins past the three buttons of macOS.
                .when(viewer.in_file && super::traffic_lights::over_window(), |b| {
                    b.pl(px(super::traffic_lights::ROOM))
                })
                .py(px(6.))
                .child(
                    div()
                        .id("attached-viewer-title")
                        .tooltip(tooltip::said(viewer.path.clone().into(), viewer.in_file))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .px_1()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(SharedString::from(viewer.name.clone())),
                )
                .child(
                    stops
                        .stop("close", cx)
                        .button(close, Some(act(cx, |this, _, cx| this.close_viewed(cx))))
                        // `focus-visible:ring-white/60`.
                        .ring_color(rgba(0xffffff99)),
                ),
        )
        .child(
            div()
                .id("attached-viewer-body")
                .flex_1()
                .min_h_0()
                .scroll_down()
                .px(px(if wide { 16. } else { 8. }))
                .pb(px(if wide { 16. } else { 8. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(stage)
                        .children(controls)
                        .children(info),
                )
                .scrollbars(),
        );
    // By the names of the file's, what it takes the place of goes on: it does not fade in anew, the conversation seen
    // through it.
    let [backdrop, over, entrance] = if viewer.in_file {
        ["file-viewer-backdrop", "file-viewer", "file-viewer-enter"]
    } else {
        ["attached-viewer-backdrop", "attached-viewer", "attached-viewer-enter"]
    };
    enter::backdrop(
        backdrop,
        super::touch::to_edges(
            div()
                .id(over)
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .flex_col()
                .text_color(rgba(0xffffffff))
                .child(enter::fade_in(entrance, shown)),
            px(0.),
        ),
        rgba(0x000000e6),
    )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::MachineInfo;
    use gpui::{Image, ImageFormat, ScrollDelta, point, size};

    use super::super::media::Images;
    use super::super::tests::{bmp, root_for_test};
    use super::*;

    const PATH: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";

    fn connect(root: &mut Root, connected: bool) {
        let machine: MachineInfo = serde_json::from_value(serde_json::json!({
            "id": "m1", "name": "box", "connected": connected,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
        }))
        .unwrap();
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = vec![machine].into();
    }

    fn viewer(root: &Root) -> Option<&AttachedViewer> {
        root.detail_ref().and_then(|d| d.attached.as_ref())
    }

    #[test]
    fn a_sent_image_opens_over_the_conversation_is_read_and_closes_back_to_where_it_was() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect(root, true);
                let at = point(px(0.), px(-240.));
                root.detail_ref().unwrap().scroll.set_offset(at);

                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                let detail = root.detail_ref().unwrap();
                assert_eq!(
                    viewer(root).map(|v| (v.path.as_str(), v.name.as_str())),
                    Some((PATH, "shot.png"))
                );
                assert!(detail.viewing());
                // It is read through gasho-hub, as the images Claude sent are.
                assert!(matches!(detail.media.get(PATH), Some(Media::Reading(_))));

                root.close_viewer(cx);
                let detail = root.detail_ref().unwrap();
                assert!(detail.attached.is_none());
                assert!(!detail.viewing());
                assert_eq!(detail.scroll.offset(), at);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn an_image_not_read_cannot_be_shown_and_one_read_before_opens_while_the_server_is_away() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect(root, false);
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                let detail = root.detail_ref().unwrap();
                assert!(detail.media.get(PATH).is_none(), "nothing is asked of a server away");
                assert_eq!(stand_in(detail.media.get(PATH), false), Some(StandIn::Cannot));
                root.close_viewer(cx);

                let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                root.detail_mut().unwrap().media.put(PATH, Outcome::Loaded(image));
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                let detail = root.detail_ref().unwrap();
                assert!(matches!(detail.media.get(PATH), Some(Media::Done(Outcome::Loaded(_)))));
                assert_eq!(stand_in(detail.media.get(PATH), false), None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // As gasho-web's `Stage`: nothing while the image is read, and the same words whatever kept it from being shown. It
    // is read again once gasho-hub or the working server is connected again.
    #[test]
    fn what_cannot_be_shown_says_so_and_what_is_read_shows_nothing_yet() {
        let failed = Media::Done(Outcome::Failed);
        assert_eq!(stand_in(Some(&failed), true), Some(StandIn::Cannot));
        assert_eq!(stand_in(Some(&failed), false), Some(StandIn::Cannot));
        let unsupported = Media::Done(Outcome::Unsupported("image/x-icon".into()));
        assert_eq!(stand_in(Some(&unsupported), true), Some(StandIn::Cannot));
        let mut images = Images::of("m1", "s1");
        assert!(images.want_opened(PATH).is_some());
        assert_eq!(stand_in(images.get(PATH), true), Some(StandIn::Loading));
        assert_eq!(stand_in(None, true), Some(StandIn::Loading), "about to be read");
        let unreadable = i18n::text("conversation-viewer-unreadable").into_owned();
        assert_eq!(why_not(Some(&failed)), unreadable);
        let jxl = Media::Done(Outcome::Unsupported("image/jxl".into()));
        assert_eq!(why_not(Some(&jxl)), unreadable);
    }

    /// 完了の条件 6 and 7 of 4rtofl/Gasho.GPUI#695: Gasho says the same words of any image it does not show, and Gasho
    /// Canary what is the matter with one it read, or does not read on this OS.
    #[test]
    fn an_attached_image_that_was_read_or_never_is_is_not_said_to_be_gone() {
        for mime in ["image/tiff", "image/heic", "application/octet-stream"] {
            let why = why_not(Some(&Media::Done(Outcome::Unsupported(mime.into()))));
            let unreadable = i18n::text("conversation-viewer-unreadable");
            assert_eq!(why == unreadable, cfg!(not(feature = "canary")), "{mime}: {why}");
        }
    }

    #[test]
    fn the_wheel_zooms_a_drag_moves_and_fitting_shows_the_whole_image() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let image = Image::from_bytes(ImageFormat::Bmp, bmp(80, 60))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                root.detail_mut().unwrap().media.put(PATH, Outcome::Loaded(image));
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                root.measure_attached_image(Bounds::new(point(px(100.), px(50.)), size(px(40.), px(30.))), cx);
                let view = |root: &Root| root.attached_geometry().unwrap().2;
                let fitted = View {
                    scale: 0.5,
                    x: 0.,
                    y: 0.,
                };
                assert_eq!(view(root), fitted);

                // Turned up hard over the stage's middle, the image is twice as large about that point.
                root.zoom_attached_image(
                    &ScrollEvent {
                        position: point(px(120.), px(65.)),
                        delta: ScrollDelta::Lines(point(0., 30.)),
                        ..Default::default()
                    },
                    cx,
                );
                assert_eq!(
                    view(root),
                    View {
                        scale: 1.,
                        x: -20.,
                        y: -15.
                    }
                );

                let to = |x: f32, y: f32| MouseMoveEvent {
                    position: point(px(x), px(y)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Default::default(),
                };
                root.start_attached_image_drag(point(px(120.), px(65.)), cx);
                root.drag_attached_image(&to(130., 60.), cx);
                assert_eq!(
                    view(root),
                    View {
                        scale: 1.,
                        x: -10.,
                        y: -20.
                    }
                );
                // Dragged past its edge, it stops there.
                root.drag_attached_image(&to(200., 60.), cx);
                assert_eq!(view(root).x, 0.);
                root.stop_attached_image_drag(cx);
                assert!(viewer(root).unwrap().drag.is_none());

                root.fit_attached_image(cx);
                assert_eq!(view(root), fitted);

                // Opened again, it is shown whole.
                root.zoom_attached_image(
                    &ScrollEvent {
                        position: point(px(120.), px(65.)),
                        delta: ScrollDelta::Lines(point(0., 3.)),
                        ..Default::default()
                    },
                    cx,
                );
                assert!(viewer(root).unwrap().view.is_some());
                root.close_viewer(cx);
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                assert!(viewer(root).unwrap().view.is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

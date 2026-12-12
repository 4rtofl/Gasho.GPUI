//! An image the user sent, opened from its chip in the conversation over the whole window, where the wheel zooms it and
//! a drag moves it: gasho-web's `AttachmentDialog` with its `AttachedImage` (components/attachments.tsx,
//! image-preview.tsx). It is read through gasho-hub's `/media/` and kept with the images Claude sent, so that once read
//! it opens again while the working server is away. Closing it leaves the conversation where it was.

use gasho_gpui::image_view::{Point, Size, View, WHEEL_LINE, changed, fit_view, movable, move_view, wheel_factor};
use gpui::{
    Bounds, Context, CursorStyle, MouseButton, MouseDownEvent, MouseMoveEvent, ObjectFit, Pixels, RenderImage,
    ScrollEvent, SharedString, canvas, div, img, prelude::*, px, rgba,
};

use super::theme::TwText;
use super::{MediaEntry, Root, Screen, enter, icons::icon, theme::quiet_button};

/// What is said while the working server is away and the image was not read before.
const OFFLINE: &str = "working server がオフラインのため、画像を読み込めません。つながると読み込めます。";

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
}

/// What the viewer shows in the image's place while it has none to show.
#[derive(Debug, PartialEq)]
enum StandIn {
    Loading,
    /// Why it cannot be shown, and whether reading it again may help.
    Cannot {
        why: String,
        retry: bool,
    },
}

fn stand_in(entry: Option<&MediaEntry>, online: bool) -> Option<StandIn> {
    let cannot = |why: String, retry: bool| Some(StandIn::Cannot { why, retry });
    match entry {
        Some(MediaEntry::Loaded(_)) => None,
        Some(MediaEntry::Loading(_)) => Some(StandIn::Loading),
        Some(MediaEntry::Unsupported(mime)) => cannot(
            format!(
                "この形式の画像は表示できません（{}）。",
                if mime.is_empty() { "種類不明" } else { mime.as_str() }
            ),
            false,
        ),
        Some(MediaEntry::Failed(error)) if online => cannot(format!("画像を読み込めませんでした: {error}"), true),
        Some(MediaEntry::Failed(error)) => cannot(format!("画像を読み込めませんでした: {error}\n{OFFLINE}"), false),
        None if online => cannot("画像をまだ読み込んでいません。".into(), true),
        None => cannot(OFFLINE.into(), false),
    }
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
        let read = online && matches!(detail.media.get(&path), None | Some(MediaEntry::Failed(_)));
        detail.viewer = None;
        detail.attached = Some(AttachedViewer {
            path: path.clone(),
            name,
            view: None,
            stage: None,
            drag: None,
        });
        if read {
            self.spawn_media(path, cx);
        }
        cx.notify();
    }

    fn attached_geometry(&self) -> Option<(Size, Bounds<Pixels>, View)> {
        let detail = self.detail_ref()?;
        let viewer = detail.attached.as_ref()?;
        match detail.media.get(&viewer.path) {
            Some(MediaEntry::Loaded(image)) => geometry(image, viewer),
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
        self.move_attached_image(wheel_factor(up), event.position, Point::default(), cx);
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

/// The image over the whole window: its name and the close button above it, its size and how large it is shown below.
/// Esc closes it too. It comes in as gasho-web's (`attachments.tsx`): its backdrop and what it shows each fade in.
pub(super) fn render(
    entry: Option<&MediaEntry>,
    viewer: &AttachedViewer,
    online: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let image = match entry {
        Some(MediaEntry::Loaded(image)) => Some(image.clone()),
        _ => None,
    };
    let geometry = image.as_ref().and_then(|image| geometry(image, viewer));
    let stage = div()
        .id("attached-viewer-stage")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_hidden();
    let stage = match (image, stand_in(entry, online)) {
        (Some(image), _) => {
            let root = cx.entity().downgrade();
            let dragging = viewer.drag.is_some();
            stage
                .child(
                    canvas(
                        move |bounds, _, cx| {
                            cx.defer(move |cx| {
                                let _ = root.update(cx, |this, cx| this.measure_attached_image(bounds, cx));
                            });
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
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
                    .child(
                        img(image)
                            .absolute()
                            .left(px(view.x))
                            .top(px(view.y))
                            .w(px(natural.width * view.scale))
                            .h(px(natural.height * view.scale))
                            .object_fit(ObjectFit::Fill),
                    )
                })
                .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                    this.zoom_attached_image(event, cx);
                    cx.stop_propagation();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, cx| {
                        this.start_attached_image_drag(event.position, cx);
                    }),
                )
        }
        (None, stand) => {
            let (why, retry) = match stand {
                Some(StandIn::Cannot { why, retry }) => (why, retry),
                Some(StandIn::Loading) | None => ("画像を読み込み中…".to_owned(), false),
            };
            let path = viewer.path.clone();
            stage
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .px(px(56.))
                .child(
                    div()
                        .max_w(px(560.))
                        .text_center()
                        .tw_text_sm()
                        .text_color(rgba(0xffffffb3))
                        .child(why),
                )
                .when(retry, |b| {
                    b.child(
                        quiet_button("attached-viewer-retry", "再読み込み", true)
                            .on_click(cx.listener(move |this, _, _, cx| this.retry_media(&path, cx))),
                    )
                })
        }
    };
    let shown = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_2()
        .pb_3()
        .px_3()
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .py(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .px_1()
                        .tw_text_sm()
                        .child(SharedString::from(viewer.name.clone())),
                )
                .child(
                    div()
                        .id("attached-viewer-close")
                        .size(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(|b| b.bg(rgba(0xffffff1a)))
                        .child(icon("x", 20., rgba(0xffffffd9)))
                        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx))),
                ),
        )
        .child(stage)
        .children(geometry.map(|(natural, _, view)| {
            div()
                .flex_none()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_2()
                .tw_text_xs()
                .tabular_nums()
                .text_color(rgba(0xffffff99))
                .child(format!("{} × {} px", natural.width, natural.height))
                .child(
                    div()
                        .ml_auto()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(format!("{}%", (view.scale * 100.).round()))
                        .child(
                            quiet_button("attached-viewer-fit", "全体を表示", true)
                                .on_click(cx.listener(|this, _, _, cx| this.fit_attached_image(cx))),
                        ),
                )
        }));
    enter::backdrop(
        "attached-viewer-backdrop",
        div()
            .id("attached-viewer")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .flex_col()
            .text_color(rgba(0xffffffff))
            .child(enter::fade_in("attached-viewer-enter", shown)),
        rgba(0x000000e6),
    )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gasho_gpui::state::MachineInfo;
    use gpui::{Image, ImageFormat, ScrollDelta, point, size};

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
                assert!(matches!(detail.media.get(PATH), Some(MediaEntry::Loading(_))));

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
    fn an_image_not_read_says_why_and_one_read_before_opens_while_the_server_is_away() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect(root, false);
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                let detail = root.detail_ref().unwrap();
                assert!(!detail.media.contains_key(PATH), "nothing is asked of a server away");
                assert_eq!(
                    stand_in(detail.media.get(PATH), false),
                    Some(StandIn::Cannot {
                        why: OFFLINE.into(),
                        retry: false
                    })
                );
                root.close_viewer(cx);

                let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                root.detail_mut()
                    .unwrap()
                    .media
                    .make_mut()
                    .insert(PATH.into(), MediaEntry::Loaded(image));
                root.open_attached_image(PATH.into(), "shot.png".into(), cx);
                let detail = root.detail_ref().unwrap();
                assert!(matches!(detail.media.get(PATH), Some(MediaEntry::Loaded(_))));
                assert_eq!(stand_in(detail.media.get(PATH), false), None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn what_cannot_be_shown_is_said_with_its_reason() {
        let failed = MediaEntry::Failed("ファイルを読めませんでした（404）: not found".into());
        assert_eq!(
            stand_in(Some(&failed), true),
            Some(StandIn::Cannot {
                why: "画像を読み込めませんでした: ファイルを読めませんでした（404）: not found".into(),
                retry: true
            })
        );
        assert!(matches!(
            stand_in(Some(&failed), false),
            Some(StandIn::Cannot { why, retry: false }) if why.contains("404") && why.contains("オフライン")
        ));
        assert_eq!(
            stand_in(Some(&MediaEntry::Unsupported("image/x-icon".into())), true),
            Some(StandIn::Cannot {
                why: "この形式の画像は表示できません（image/x-icon）。".into(),
                retry: false
            })
        );
        assert_eq!(stand_in(Some(&MediaEntry::Loading(1)), true), Some(StandIn::Loading));
        assert!(matches!(
            stand_in(None, true),
            Some(StandIn::Cannot { retry: true, .. })
        ));
    }

    #[test]
    fn the_wheel_zooms_a_drag_moves_and_fitting_shows_the_whole_image() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let image = Image::from_bytes(ImageFormat::Bmp, bmp(80, 60))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                root.detail_mut()
                    .unwrap()
                    .media
                    .make_mut()
                    .insert(PATH.into(), MediaEntry::Loaded(image));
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

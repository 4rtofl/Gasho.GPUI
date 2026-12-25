// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The blocks of code in Mermaid of the conversation, and of a Markdown's file, drawn as the diagrams they say, with
//! the ways to see the text, to see the diagram over the whole window and to save it. One that says none is its text,
//! under why. Each is read once, as it is first drawn, one after the other, and is its text until then.

use std::collections::HashMap;
use std::sync::Arc;

use gasho_gpui::image_view::{Point, Size, fit_scale};
use gasho_gpui::markdown::is_mermaid;
use gpui::{
    AnyElement, App, Context, Div, Entity, Render, RenderImage, SharedString, Stateful, Task, Window, canvas, div, img,
    prelude::*, px,
};

use super::super::Root;
use super::super::anim::Hovered;
use super::super::conversation_pick::Path;
use super::super::detail::VisualTurn;
use super::super::dock_panel::panel_button;
use super::super::files_panel::view_toggle;
use super::super::focus_ring::Ringed;
use super::super::icons::icon;
use super::super::markdown_view::Md;
use super::super::tab_stops::act;
use super::super::theme::{FOREGROUND, MUTED_FG, RADIUS_XL, SURFACE_RAISED, TwText, border, rgb};
use super::super::tooltip;
use super::diagram::{self, Drawing, Reading, read_apart};
use super::mermaid::GROUND;
use super::views::only_text;

/// What a diagram that is no file is called.
const NAME: &str = "Mermaid の図";
/// The most room one takes in a text.
const ROOM: Size = Size {
    width: 800.,
    height: 480.,
};
/// The pixels painted for each of its own there: those of a screen of twice the density.
const PIXELS: f32 = 2.;

/// The diagrams of the open session's texts.
#[derive(Default)]
pub(super) struct Fences {
    /// Those read, by their text.
    read: HashMap<SharedString, Fence>,
    reading: Option<(SharedString, Reading)>,
}

struct Fence {
    /// What it says, or why it is shown as its text alone.
    says: Result<(Arc<Drawing>, Entity<Picture>), SharedString>,
    /// It is shown as its text.
    source: bool,
}

#[cfg(all(test, target_os = "linux"))]
impl Fences {
    pub(super) fn is_empty(&self) -> bool {
        self.read.is_empty()
    }

    pub(super) fn is_reading(&self, code: &str) -> bool {
        self.reading.as_ref().is_some_and(|(text, _)| **text == *code)
    }
}

/// A diagram in a text, painted once: narrower, the text draws it smaller.
struct Picture {
    /// As large as it is shown where the text has the room.
    size: Size,
    painted: Option<Arc<RenderImage>>,
    _painting: Task<()>,
}

impl Picture {
    fn new(drawing: Arc<Drawing>, cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx: &mut App| {
            if let Some(image) = this.painted.take() {
                cx.defer(move |cx| cx.drop_image(image, None));
            }
        })
        .detach();
        let scale = fit_scale(drawing.size, ROOM);
        let size = Size {
            width: drawing.size.width * scale,
            height: drawing.size.height * scale,
        };
        let painted = cx
            .background_executor()
            .spawn(async move { drawing.picture(Point::default(), drawing.size, scale * PIXELS) });
        let painting = cx.spawn(async move |this, cx| {
            let painted = painted.await;
            this.update(cx, |this, cx| {
                this.painted = painted;
                cx.notify();
            })
            .ok();
        });
        Self {
            size,
            painted: None,
            _painting: painting,
        }
    }
}

impl Render for Picture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "diagram-picture".into())
            .w_full()
            .max_w(px(self.size.width))
            .aspect_ratio(self.size.width / self.size.height)
            .children(self.painted.clone().map(|image| img(image).size_full()))
    }
}

/// The block of code `code` in `lang` as the diagram it says; none where it is drawn as any other.
pub(in crate::ui) fn render(
    key: &str,
    lang: &str,
    code: &str,
    open: Option<bool>,
    md: &Md,
    path: &Path,
) -> Option<AnyElement> {
    // While the agent writes, one whose fence is not closed is not all there.
    let being_written = open == Some(true) && md.visual_turn == VisualTurn::Streaming;
    if !is_mermaid(lang) || being_written || code.trim().is_empty() {
        return None;
    }
    let text = || md.code_block(key, lang, code, path).into_any_element();
    let Some(fence) = md.detail.file_viewing.fences.read.get(code) else {
        return Some(
            div()
                .relative()
                .min_w_0()
                .child(text())
                .child(ask(code, md.cx))
                .into_any_element(),
        );
    };
    let shown = div().min_w_0().flex().flex_col().gap_2();
    Some(match &fence.says {
        Err(why) => shown.child(only_text(why)).child(text()).into_any_element(),
        Ok((drawing, picture)) => {
            let body = if fence.source {
                text()
            } else {
                div()
                    .min_w_0()
                    .p_3()
                    .flex()
                    .justify_center()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(rgb(GROUND))
                    .child(picture.clone())
                    .into_any_element()
            };
            shown
                .child(body)
                .child(tools(key, code, fence.source, drawing, md))
                .into_any_element()
        }
    })
}

/// Has the diagram `code` says read, once it is drawn.
fn ask(code: &str, cx: &Context<Root>) -> impl IntoElement + use<> {
    let root = cx.entity().downgrade();
    let code = SharedString::from(code.to_owned());
    canvas(
        move |_, _, cx| {
            cx.defer(move |cx| {
                root.update(cx, |root, cx| root.read_fence(code, cx)).ok();
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// Under the diagram: how it is shown, and what can be done with it.
fn tools(key: &str, code: &str, source: bool, drawing: &Arc<Drawing>, md: &Md) -> impl IntoElement + use<> {
    let code = SharedString::from(code.to_owned());
    let inks = [FOREGROUND(), MUTED_FG(), SURFACE_RAISED()];
    let toggle = view_toggle(
        &format!("{key}-diagram"),
        "diagram-source",
        source,
        inks,
        |half, source| {
            let code = code.clone();
            let id = format!("{key}-diagram-source-{source}");
            pressed(half, id, md, move |root, cx| root.show_fence(&code, source, cx))
                // Their box cuts what is drawn out of it.
                .inset()
                .into_any_element()
        },
    );
    let on_viewer = md.on_viewer.is_some();
    let button = |name: &'static str, tip: &'static str, mark: &'static str, label: &'static str| {
        panel_button(SharedString::from(format!("{key}-{name}")), true)
            .debug_selector(move || name.into())
            .tooltip(tooltip::said(tip.into(), on_viewer))
            .child(icon(mark, 14., MUTED_FG()))
            .child(label)
    };
    let large = button("diagram-large", "ウィンドウ全体で見る", "maximize", "大きく見る");
    let save = button(
        "diagram-save",
        "図を PNG の画像で、この端末に保存する",
        "download",
        "画像で保存",
    );
    let (opened, saved) = (drawing.clone(), drawing.clone());
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(toggle)
        .child(
            pressed(large, format!("{key}-diagram-large"), md, move |root, cx| {
                root.open_diagram(opened.clone(), NAME.into(), cx);
            })
            .button_outline(),
        )
        .child(
            pressed(save, format!("{key}-diagram-save"), md, move |root, cx| {
                root.save_fence(saved.clone(), cx);
            })
            .button_outline(),
        )
}

/// `button`, which the keys come to as to the others of the text (`id`), doing `f`.
fn pressed(
    button: Hovered<Stateful<Div>>,
    id: String,
    md: &Md,
    f: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> Ringed<Hovered<Stateful<Div>>> {
    md.stop(id)
        .button(button, Some(act(md.cx, move |root, _, cx| f(root, cx))))
}

impl Root {
    /// Reads the diagram `code` says, unless it was, or another is being read: it is asked for again as it is drawn.
    pub(super) fn read_fence(&mut self, code: SharedString, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let fences = &mut detail.file_viewing.fences;
        if fences.reading.is_some() || fences.read.contains_key(&code) {
            return;
        }
        let of = code.clone();
        let reading = read_apart(code.clone(), cx, move |root, read, cx| root.fence_read(of, read, cx));
        fences.reading = Some((code, reading));
    }

    fn fence_read(&mut self, code: SharedString, read: Result<Arc<Drawing>, SharedString>, cx: &mut Context<Self>) {
        let says = read.map(|drawing| {
            let picture = cx.new(|cx| Picture::new(drawing.clone(), cx));
            (drawing, picture)
        });
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let fences = &mut detail.file_viewing.fences;
        fences.reading = None;
        fences.read.insert(code, Fence { says, source: false });
        self.fences_changed(cx);
    }

    fn show_fence(&mut self, code: &str, source: bool, cx: &mut Context<Self>) {
        let fences = self.detail_mut().map(|detail| &mut detail.file_viewing.fences);
        if let Some(fence) = fences.and_then(|fences| fences.read.get_mut(code)) {
            fence.source = source;
            self.fences_changed(cx);
        }
    }

    /// The conversation is drawn again by itself only as what `parts.rs` keeps of it changes.
    fn fences_changed(&self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    fn save_fence(&mut self, drawing: Arc<Drawing>, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.error = None;
        detail.notice = None;
        let id = detail.id;
        cx.notify();
        let saving = diagram::save(drawing, NAME, cx);
        cx.spawn(async move |this, cx| {
            let Some(saved) = saving.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if let Some(detail) = this.detail_mut().filter(|detail| detail.id == id) {
                    match saved {
                        Ok(said) => detail.notice = Some(said),
                        Err(said) => detail.error = Some(said),
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

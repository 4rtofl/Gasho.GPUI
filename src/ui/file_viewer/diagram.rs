// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A diagram as the window has it: a Mermaid's text read by a process of its own (`mermaid.rs`), painted away from the
//! window as large as it is seen, and saved as a picture.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use gasho_gpui::i18n;
use gasho_gpui::image_view::{Point, Size};
use gpui::{App, Context, RenderImage, SharedString, Task};
use resvg::tiny_skia::{Color, Pixmap, Transform};
use resvg::usvg;

use super::super::{Root, default_download_dir};
use super::formats::{Contents, Format, Why};
use super::local::local_name;
use super::mermaid::{self, Diagram, GROUND, STACK};
use super::reader::{self, Failure};

/// How many times as large as it is laid out a diagram is saved, and the most pixels of a side.
const SAVED_SCALE: f32 = 2.;
const SAVED_SIDE: f32 = 8192.;

pub(super) struct Drawing {
    pub(super) text: SharedString,
    /// As it is laid out: what a scale of 1 shows.
    pub(super) size: Size,
    svg: String,
    /// `svg` read, as it is first painted: a large one takes longer than a frame.
    tree: OnceLock<Option<usvg::Tree>>,
}

impl Drawing {
    pub(super) fn new(diagram: Diagram) -> Arc<Self> {
        Arc::new(Self {
            text: diagram.text.into(),
            size: Size {
                width: diagram.width,
                height: diagram.height,
            },
            svg: diagram.svg,
            tree: OnceLock::new(),
        })
    }

    /// Its part `size` large from `from` on, with `scale` pixels for each of its own, on a thread with the room that one
    /// group in another takes: those the app does its work on have little of it, and one that runs out ends the app.
    fn painted(&self, from: Point, size: Size, scale: f32) -> Option<Pixmap> {
        std::thread::scope(|scope| {
            let painting = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || self.paint(from, size, scale));
            painting.ok()?.join().ok()?
        })
    }

    fn paint(&self, from: Point, size: Size, scale: f32) -> Option<Pixmap> {
        // Its letters are shapes: it needs no font.
        let read = || usvg::Tree::from_str(&self.svg, &mermaid::options()).ok();
        let tree = self.tree.get_or_init(read).as_ref()?;
        let side = |length: f32| (length * scale).ceil().max(1.) as u32;
        let mut pixmap = Pixmap::new(side(size.width), side(size.height))?;
        let [_, red, green, blue] = GROUND.to_be_bytes();
        pixmap.fill(Color::from_rgba8(red, green, blue, 0xff));
        let to = Transform::from_scale(scale, scale).pre_translate(-from.x, -from.y);
        resvg::render(tree, to, &mut pixmap.as_mut());
        Some(pixmap)
    }

    /// As [`Self::painted`], for the window to draw.
    pub(super) fn picture(&self, from: Point, size: Size, scale: f32) -> Option<Arc<RenderImage>> {
        let pixmap = self.painted(from, size, scale)?;
        let (width, height) = (pixmap.width(), pixmap.height());
        let mut pixels = pixmap.take();
        // gpui's are BGRA. None is see-through, the ground being under them all.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let image = image::RgbaImage::from_raw(width, height, pixels)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
    }

    fn png(&self) -> Option<Vec<u8>> {
        let scale = SAVED_SCALE.min(SAVED_SIDE / self.size.width.max(self.size.height));
        self.painted(Point::default(), self.size, scale)?.encode_png().ok()
    }
}

/// What is said of a diagram saved, or of one that could not be.
pub(super) type Saved = Result<SharedString, SharedString>;

/// Asks where to save the diagram called `name`, and writes it there as a PNG: what came of it, once somewhere was
/// picked.
pub(super) fn save(drawing: Arc<Drawing>, name: &str, cx: &App) -> Task<Option<Saved>> {
    let suggested = local_name(&Path::new(name).with_extension("png").to_string_lossy());
    let picked = cx.prompt_for_new_path(&default_download_dir(), Some(&suggested));
    cx.spawn(async move |cx| {
        let to = match picked.await {
            Ok(Ok(Some(to))) => to,
            Ok(Ok(None)) | Err(_) => return None,
            Ok(Err(e)) => {
                let error = [("error", e.to_string().into())];
                return Some(Err(i18n::text_with("viewer-diagram-no-dialog", error).into()));
            }
        };
        let path = to.clone();
        let written = cx.background_executor().spawn(async move {
            let png = drawing
                .png()
                .ok_or_else(|| i18n::text("viewer-diagram-no-picture").into_owned())?;
            std::fs::write(path, png).map_err(|e| e.to_string())
        });
        Some(match written.await {
            Ok(()) => {
                let file = [("file", to.display().to_string().into())];
                Ok(i18n::text_with("viewer-diagram-saved", file).into())
            }
            Err(e) => Err(i18n::text_with("viewer-diagram-not-saved", [("error", e.into())]).into()),
        })
    })
}

/// Why a Mermaid whose reading `failure` ended is shown as a text alone.
pub(super) fn not_drawn(failure: &Failure) -> Why {
    match failure {
        Failure::TimedOut => Why::DiagramTooLong,
        Failure::Crashed | Failure::Stopped => Why::DiagramFailed,
    }
}

/// A Mermaid's text being read, which stops as this is dropped.
pub(super) struct Reading {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Reads `text`, a Mermaid's, by a process of its own, and gives `then` its diagram, or why it is shown as a text alone.
pub(super) fn read_apart(
    text: SharedString,
    cx: &Context<Root>,
    then: impl FnOnce(&mut Root, Result<Arc<Drawing>, Why>, &mut Context<Root>) + 'static,
) -> Reading {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let command = Format::by_id(mermaid::FORMAT).map(|format| reader::command(format, 0));
    // A thread of its own waits for that one: all else done apart from the window shares few, on Linux no more than there
    // are processors.
    let executor = cx.background_executor().scheduler_executor();
    let read = executor.spawn_dedicated(move |_| async move {
        let bytes = Arc::new(text.as_bytes().to_vec());
        match command.map(|command| reader::read(command, bytes, reader::WITHIN, &stopped)) {
            Some(Ok(Contents::Mermaid(diagram))) => Ok(Drawing::new(diagram)),
            Some(Ok(Contents::OnlyText { why, .. })) => Err(why),
            Some(Err(failure)) => Err(not_drawn(&failure)),
            _ => Err(Why::DiagramFailed),
        }
    });
    let task = cx.spawn(async move |this, cx| {
        let read = read.await;
        this.update(cx, |this, cx| then(this, read, cx)).ok();
    });
    Reading { stop, _task: task }
}

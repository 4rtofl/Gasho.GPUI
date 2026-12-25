// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Jupyter Notebook drawn as its cells, in the Viewer and in the file panel: Markdown as the conversation draws it,
//! code in its box with the number of its run beside it, and its results under it.
//!
//! The cells are of any height, and all are laid out once to know it. From then on only those near what is seen are,
//! with room left for the others, until the width changes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::file_text::decode_base64;
use gasho_gpui::markdown::{Block, Html, parse};
use gpui::{
    AnyElement, App, Context, FontStyle, FontWeight, HighlightStyle, Hsla, Image, ImageFormat, Pixels, Render,
    RenderImage, Rgba, SMOOTH_SVG_SCALE_FACTOR, ScrollHandle, SharedString, SvgRenderer, Task, UnderlineStyle,
    WeakEntity, Window, canvas, div, img, prelude::*, px,
};

use super::super::conversation_pick::TextPicks;
use super::super::detail::{markdown_body, markdown_body_on_viewer};
use super::super::files_panel::{LINE_HEIGHT, TEXT_SIZE, sideways};
use super::super::fonts::is_cjk;
use super::super::lazy_rows::lazy_rows;
use super::super::rich_text::{Inlines, Piece, rich_text};
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::{
    AMBER, AMBER_200, AMBER_300, BLUE_300, BLUE_400, CYAN_200, CYAN_300, EMERALD_300, EMERALD_400, FOREGROUND, MONO,
    MUTED_FG, RADIUS_MD, RED_300, RED_400, RED_500, TwText, VIOLET_300, VIOLET_400, rgb, soft,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, terminal};
use super::ansi::{Color, Style, Written};
use super::json_pane::Place;
use super::notebook::{Cell, CellKind, Notebook, Output, Picture, Tone};

/// How far around what is seen the cells are drawn, and their pictures kept decoded, in heights of the box.
const DRAWN: f32 = 1.;
const KEPT: f32 = 3.;
const PADDING: f32 = 12.;
/// Under each cell.
const GAP: f32 = 16.;
/// The column of the numbers: `[1234]` fits in it.
const NUMBERS: f32 = 44.;
/// Left and right of the lines of a result, as of the code over it.
const LINE_PADDING: f32 = 14.;
/// The least lightness of a color of a text that is not of the theme: a notebook may be made on a white ground.
const LIGHTNESS: f32 = 0.6;
/// The box of a picture whose size is not known yet.
const UNKNOWN_SIZE: f32 = 120.;

pub(super) struct NotebookPane {
    /// What draws the Markdown and the code, as it does those of the conversation.
    root: WeakEntity<Root>,
    place: Place,
    cells: Vec<DrawnCell>,
    left_out: usize,
    /// The pictures near what is seen, by the places of their cell and of theirs among its outputs.
    pictures: HashMap<(usize, usize), Shown>,
    /// Where the Markdown and the code were drawn, as what draws them asks for: nothing is picked of them.
    picks: TextPicks,
    scroll: ScrollHandle,
    laid: Rc<RefCell<Laid>>,
}

struct DrawnCell {
    kind: &'static str,
    number: Option<SharedString>,
    blocks: Vec<Block>,
    outputs: Vec<DrawnOutput>,
}

enum DrawnOutput {
    Lines(Tone, Rc<Lines>),
    Markdown(Vec<Block>),
    Picture {
        picture: Arc<Picture>,
        /// How large it is drawn, once it is known.
        size: Option<(f32, f32)>,
    },
    Said(SharedString),
}

enum Shown {
    Reading { _task: Task<()> },
    Drawn(Arc<RenderImage>),
    Failed,
}

/// How the cells were laid out last.
struct Laid {
    /// The width at which the heights of them all are known, if they are.
    width: Option<Pixels>,
    heights: Vec<f32>,
}

/// A text by its lines, never wrapped.
struct Lines {
    written: Written,
    /// Where each is in the text.
    lines: Vec<Range<usize>>,
    widest: usize,
}

impl NotebookPane {
    pub(super) fn new(notebook: Notebook, place: Place, root: WeakEntity<Root>, cx: &Context<Self>) -> Self {
        cx.on_release(|this, cx| {
            for (_, shown) in this.pictures.drain() {
                shown.release(cx);
            }
        })
        .detach();
        let Notebook {
            language,
            cells,
            left_out,
            ..
        } = notebook;
        let cells: Vec<_> = cells.into_iter().map(|cell| DrawnCell::new(cell, &language)).collect();
        let laid = Laid {
            width: None,
            heights: vec![0.; cells.len()],
        };
        Self {
            root,
            place,
            cells,
            left_out,
            pictures: HashMap::new(),
            picks: TextPicks::default(),
            scroll: ScrollHandle::new(),
            laid: Rc::new(RefCell::new(laid)),
        }
    }

    pub(super) fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    /// The cells in what is seen and in `by` heights of the box above and under it, once their heights are known.
    fn around(&self, by: f32) -> Option<Range<usize>> {
        let laid = self.laid.borrow();
        laid.width?;
        let seen = f32::from(self.scroll.bounds().size.height);
        let end = laid.heights.iter().sum::<f32>();
        // Scrolled past the end, it is put back only as it is laid out.
        let top = (-f32::from(self.scroll.offset().y)).clamp(0., (end - seen).max(0.));
        Some(cells_between(&laid.heights, top - by * seen, top + seen + by * seen))
    }

    /// Decodes the pictures near what is seen, away from the window, and lets go of the others.
    fn read_pictures(&mut self, cx: &mut Context<Self>) {
        let Some(near) = self.around(KEPT) else {
            return;
        };
        let away: Vec<_> = (self.pictures.keys().copied())
            .filter(|(cell, _)| !near.contains(cell))
            .collect();
        for at in away {
            if let Some(shown) = self.pictures.remove(&at) {
                cx.defer(|cx| shown.release(cx));
            }
        }
        for cell in near {
            for (output, drawn) in self.cells[cell].outputs.iter().enumerate() {
                let at = (cell, output);
                let DrawnOutput::Picture { picture, .. } = drawn else {
                    continue;
                };
                if self.pictures.contains_key(&at) {
                    continue;
                }
                let (picture, svg) = (picture.clone(), cx.svg_renderer());
                let decoded = cx.background_executor().spawn(async move { decode(&picture, svg) });
                let task = cx.spawn(async move |this, cx| {
                    let decoded = decoded.await;
                    this.update(cx, |this, cx| this.picture_read(at, decoded, cx)).ok();
                });
                self.pictures.insert(at, Shown::Reading { _task: task });
            }
        }
    }

    fn picture_read(&mut self, at: (usize, usize), decoded: Option<Arc<RenderImage>>, cx: &mut Context<Self>) {
        let drawn = &mut self.cells[at.0].outputs[at.1];
        if let (Some(image), DrawnOutput::Picture { picture, size }) = (&decoded, drawn)
            && size.is_none()
        {
            let scale = if picture.is_svg() { SMOOTH_SVG_SCALE_FACTOR } else { 1. };
            let natural = image.size(0);
            *size = Some((natural.width.0 as f32 / scale, natural.height.0 as f32 / scale));
        }
        self.pictures.insert(at, decoded.map_or(Shown::Failed, Shown::Drawn));
        cx.notify();
    }

    fn render_cell(&self, i: usize, detail: &Detail, cx: &Context<Root>) -> AnyElement {
        let cell = &self.cells[i];
        let (n, kind) = (i + 1, cell.kind);
        let key = match self.place.within {
            Some(_) => format!("panel-file-notebook-{i}"),
            None => format!("file-viewer-notebook-{i}"),
        };
        let number = cell.number.clone().map(|number| {
            let selector = format!("notebook-number {n} {number}");
            div().debug_selector(move || selector).child(number)
        });
        let source = (!cell.blocks.is_empty()).then(|| self.markdown(&key, &cell.blocks, detail, cx));
        let outputs = cell
            .outputs
            .iter()
            .enumerate()
            .map(|(j, output)| self.render_output((i, j), output, &key, detail, cx));
        let laid = self.laid.clone();
        div()
            .id(("notebook-cell", i))
            .debug_selector(move || format!("notebook-cell {n} {kind}"))
            .relative()
            .flex_none()
            .flex()
            .gap_2()
            .pb(px(GAP))
            .child(
                // On the line of the language over the code.
                div()
                    .flex_none()
                    .w(px(NUMBERS))
                    .pt(px(9.))
                    .text_right()
                    .whitespace_nowrap()
                    .font_family(MONO)
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_color(MUTED_FG())
                    .children(number),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(source)
                    .children(outputs),
            )
            .child(
                canvas(
                    move |bounds, _, _| laid.borrow_mut().heights[i] = bounds.size.height.into(),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }

    fn markdown(&self, key: &str, blocks: &[Block], detail: &Detail, cx: &Context<Root>) -> AnyElement {
        match self.place.within {
            Some(_) => markdown_body(key, blocks, detail, 1., &self.picks, cx),
            None => markdown_body_on_viewer(key, blocks, detail, &self.picks, &self.scroll, cx),
        }
    }

    fn render_output(
        &self,
        at: (usize, usize),
        output: &DrawnOutput,
        cell_key: &str,
        detail: &Detail,
        cx: &Context<Root>,
    ) -> AnyElement {
        let part = |known: String| {
            let selector = format!("notebook-output {}.{} {known}", at.0 + 1, at.1 + 1);
            div()
                .id(("notebook-output", at.1))
                .debug_selector(move || selector)
                .flex_none()
                .min_w_0()
        };
        let said = |said: &SharedString| {
            part(format!("said: {said}"))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(said.clone())
        };
        match output {
            DrawnOutput::Lines(tone, lines) => {
                let tone_name = match tone {
                    Tone::Plain => "text",
                    Tone::Warning => "warning",
                    Tone::Error => "error",
                };
                part(format!("{tone_name}: {}", lines.first())).child(render_lines(*tone, lines))
            }
            DrawnOutput::Markdown(blocks) => {
                let key = format!("{cell_key}-output-{}", at.1);
                part("markdown".to_owned()).child(self.markdown(&key, blocks, detail, cx))
            }
            DrawnOutput::Picture { size, .. } => {
                let image = match self.pictures.get(&at) {
                    Some(Shown::Failed) => return said(&"画像を表示できませんでした。".into()).into_any_element(),
                    Some(Shown::Drawn(image)) => Some(img(image.clone()).size_full()),
                    Some(Shown::Reading { .. }) | None => None,
                };
                let known = if image.is_some() { "picture" } else { "picture to come" };
                let sheet = match *size {
                    Some((width, height)) => div().w_full().max_w(px(width)).aspect_ratio(width / height),
                    None => div().size(px(UNKNOWN_SIZE)),
                };
                // On paper, whatever the theme: a figure with no ground of its own has black axes.
                let sheet = sheet.bg(rgb(0xffffff)).children(image);
                part(known.to_owned()).w_full().flex().child(sheet)
            }
            DrawnOutput::Said(why) => said(why),
        }
        .into_any_element()
    }
}

impl Render for NotebookPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.read_pictures(cx);
        self.picks.forget_drawn();
        let all = 0..self.cells.len();
        let drawn = self.around(DRAWN).unwrap_or_else(|| all.clone());
        let room = |cells: Range<usize>| {
            let height = self.laid.borrow().heights[cells].iter().sum::<f32>();
            div().flex_none().h(px(height))
        };
        let (above, below) = (room(0..drawn.start), room(drawn.end..all.end));
        let cells = self.root.update(cx, |root, cx| -> Vec<AnyElement> {
            let Some(detail) = root.detail_ref() else {
                return Vec::new();
            };
            drawn.clone().map(|i| self.render_cell(i, detail, cx)).collect()
        });
        let left_out = match (all.end, self.left_out) {
            (0, 0) => Some("セルがありません。".to_owned()),
            (_, 0) => None,
            (_, count) => Some(format!("大きいので、残りの {count} 個のセルは表示していません。")),
        };
        let (pane, laid, measured) = (cx.entity().downgrade(), self.laid.clone(), drawn == all);
        div()
            .debug_selector(|| "notebook".into())
            .flex_initial()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            .child(
                div()
                    .id("notebook-cells")
                    .flex_initial()
                    .min_h_0()
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .p(px(PADDING))
                            .child(above)
                            .children(cells.unwrap_or_default())
                            .child(below)
                            .children(left_out.map(|said| {
                                let selector = format!("notebook-said {said}");
                                div()
                                    .debug_selector(move || selector)
                                    .tw_text_sm()
                                    .text_color(MUTED_FG())
                                    .child(said)
                            }))
                            // After the cells, whose heights are then known.
                            .child(
                                canvas(
                                    move |bounds, _, cx| {
                                        let mut laid = laid.borrow_mut();
                                        let width = bounds.size.width;
                                        if laid.width != Some(width) {
                                            laid.width = measured.then_some(width);
                                            cx.defer(move |cx| {
                                                pane.update(cx, |_, cx| cx.notify()).ok();
                                            });
                                        }
                                    },
                                    |_, _, _, _| {},
                                )
                                .flex_none()
                                .w_full()
                                .h_0(),
                            ),
                    )
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

/// The cells of `heights`, one under another, that are in part between `top` and `bottom`.
fn cells_between(heights: &[f32], top: f32, bottom: f32) -> Range<usize> {
    let mut end = 0_f32;
    let ends: Vec<f32> = heights
        .iter()
        .map(|height| {
            end += height;
            end
        })
        .collect();
    let first = ends.partition_point(|&end| end <= top);
    let last = ends.partition_point(|&end| end < bottom);
    first..(last + 1).clamp(first, heights.len())
}

impl DrawnCell {
    fn new(cell: Cell, language: &str) -> Self {
        let (kind, number, blocks) = match cell.kind {
            CellKind::Markdown => ("markdown", None, parse(&cell.source, Html::Skip)),
            CellKind::Raw => ("raw", None, Vec::new()),
            CellKind::Code { number } => {
                let number = number.map_or_else(|| "[ ]".to_owned(), |number| format!("[{number}]"));
                let code = (!cell.source.is_empty()).then(|| Block::CodeBlock {
                    lang: language.to_owned(),
                    code: cell.source,
                    open: None,
                });
                ("code", Some(number.into()), code.into_iter().collect())
            }
        };
        Self {
            kind,
            number,
            blocks,
            outputs: cell.outputs.into_iter().map(DrawnOutput::new).collect(),
        }
    }
}

impl DrawnOutput {
    fn new(output: Output) -> Self {
        match output {
            Output::Text { tone, written } => Self::Lines(tone, Rc::new(Lines::new(written))),
            Output::Markdown(text) => Self::Markdown(parse(&text, Html::Skip)),
            Output::Picture(picture) => Self::Picture {
                size: picture.size,
                picture: Arc::new(picture),
            },
            Output::Said(said) => Self::Said(said.into()),
        }
    }
}

impl Shown {
    fn release(self, cx: &mut App) {
        if let Self::Drawn(image) = self {
            cx.drop_image(image, None);
        }
    }
}

fn decode(picture: &Picture, svg: SvgRenderer) -> Option<Arc<RenderImage>> {
    let format = ImageFormat::from_mime_type(&picture.mime)?;
    let bytes = if picture.is_svg() {
        picture.data.clone().into_bytes()
    } else {
        decode_base64(&picture.data)?
    };
    Image::from_bytes(format, bytes).to_image_data(svg).ok()
}

impl Lines {
    fn new(written: Written) -> Self {
        let mut lines = Vec::new();
        let mut start = 0;
        for line in written.text.split_terminator('\n') {
            lines.push(start..start + line.len());
            start += line.len() + 1;
        }
        // CJK is wider than the others, by about this much.
        let width = |line: &Range<usize>| -> usize {
            let line = written.text[line.clone()].chars();
            line.map(|c| if is_cjk(c) { 5 } else { 3 }).sum()
        };
        let widest = (0..lines.len()).max_by_key(|&i| width(&lines[i])).unwrap_or_default();
        Self { written, lines, widest }
    }

    fn first(&self) -> &str {
        self.lines.first().map_or("", |line| &self.written.text[line.clone()])
    }

    fn line(&self, i: usize) -> Option<Inlines> {
        let line = self.lines.get(i)?;
        let marks = &self.written.marks;
        let first = marks.partition_point(|mark| mark.end <= line.start);
        let pieces = marks[first..]
            .iter()
            .take_while(|mark| mark.start < line.end)
            .map(|mark| Piece {
                range: mark.start - line.start..mark.end - line.start,
                style: highlight(mark.style),
                mono: false,
            })
            .collect();
        Some(Inlines {
            text: self.written.text[line.clone()].to_owned().into(),
            pieces,
            ..Default::default()
        })
    }
}

/// The lines of a result, only those in view made: they scroll sideways, and up and down with the cells.
fn render_lines(tone: Tone, lines: &Rc<Lines>) -> impl IntoElement + use<> {
    let (count, widest, lines) = (lines.lines.len(), lines.widest, lines.clone());
    let rows = move |rows: Range<usize>, _: &mut Window, _: &mut App| -> Vec<AnyElement> {
        rows.filter_map(|i| {
            let line = rich_text(("notebook-line", i), Rc::new(lines.line(i)?));
            Some(
                div()
                    .h(px(LINE_HEIGHT))
                    .px(px(LINE_PADDING))
                    .child(line)
                    .into_any_element(),
            )
        })
        .collect()
    };
    sideways("notebook-lines")
        .py(px(6.))
        .rounded(px(RADIUS_MD))
        .map(|b| match tone {
            Tone::Plain => b,
            Tone::Warning => b.bg(soft(AMBER)),
            Tone::Error => b.bg(soft(RED_500)).text_color(rgb(RED_300)),
        })
        .font_family(MONO)
        .text_size(px(TEXT_SIZE))
        .line_height(px(LINE_HEIGHT))
        .whitespace_nowrap()
        .child(lazy_rows(count, rows).width_from(move |_, _| widest))
}

fn highlight(style: Style) -> HighlightStyle {
    let text = |color: Color| {
        let mut drawn = Hsla::from(drawn_color(color));
        if !matches!(color, Color::Indexed(0..=15)) {
            drawn.l = drawn.l.max(LIGHTNESS);
        }
        drawn
    };
    HighlightStyle {
        color: style.text.map(text),
        // Under a text of any of the colors.
        background_color: (style.ground).map(|color| Hsla::from(drawn_color(color)).opacity(0.25)),
        font_weight: style.bold.then_some(FontWeight::SEMIBOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The first 16 colors are the theme's, as light as its texts are.
fn drawn_color(color: Color) -> Rgba {
    match color {
        Color::Indexed(0 | 8) => MUTED_FG(),
        Color::Indexed(1) => rgb(RED_400),
        Color::Indexed(2) => rgb(EMERALD_400),
        Color::Indexed(3) => rgb(AMBER_300),
        Color::Indexed(4) => rgb(BLUE_400),
        Color::Indexed(5) => rgb(VIOLET_400),
        Color::Indexed(6) => rgb(CYAN_300),
        Color::Indexed(7 | 15) => FOREGROUND(),
        Color::Indexed(9) => rgb(RED_300),
        Color::Indexed(10) => rgb(EMERALD_300),
        Color::Indexed(11) => rgb(AMBER_200),
        Color::Indexed(12) => rgb(BLUE_300),
        Color::Indexed(13) => rgb(VIOLET_300),
        Color::Indexed(14) => rgb(CYAN_200),
        Color::Indexed(n) => rgb(terminal::color(vt100::Color::Idx(n), 0)),
        Color::Rgb(r, g, b) => rgb(terminal::color(vt100::Color::Rgb(r, g, b), 0)),
    }
}

#[cfg(test)]
mod tests {
    use super::cells_between;

    #[test]
    fn the_cells_seen_in_part_are_those_between() {
        let heights = [10., 20., 30., 40.];
        assert_eq!(cells_between(&heights, -50., 5.), 0..1);
        assert_eq!(cells_between(&heights, 10., 30.), 1..2);
        assert_eq!(cells_between(&heights, 29., 61.), 1..4);
        assert_eq!(cells_between(&heights, 90., 500.), 3..4);
        assert_eq!(cells_between(&[], 0., 100.), 0..0);
    }
}

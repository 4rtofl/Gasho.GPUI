// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A font in the Viewer: what it says of itself, a field to type a text in, and the text, or the characters it is shown
//! with at first, in the font at several sizes. The characters are drawn as shapes, from the outlines `font.rs` reads.

use std::mem;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use gasho_gpui::i18n;
use gpui::{
    App, AvailableSpace, BorderStyle, Bounds, Context, Div, Element, ElementId, Entity, EntityInputHandler,
    FillOptions, FillRule, Focusable, FontWeight, GlobalElementId, InspectorElementId, KeyDownEvent, LayoutId,
    PathBuilder, PathStyle, Pixels, Point, Render, ScrollHandle, SharedString, Style, Subscription, Task, Window, div,
    point, prelude::*, px, relative, size,
};

use super::super::input::{InputEvent, TextInput};
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::reveal;
use super::super::theme::{FOREGROUND, MUTED_FG, TwText};
use super::super::touch::ScrollsDown as _;
use super::font::{Font, Glyph, Line, Segment, Specimen, Wrap};
use super::formats::{Contents, Format};
use super::text::scroll_by;
use super::{NOT_SHOWN, reader};

/// The sizes the specimen is shown at, in px.
const SIZES: [f32; 4] = [14., 20., 32., 48.];
/// The least height of a row, to the size of its characters.
const ROW: f32 = 1.35;
/// The box in place of a character the font lacks, to the size: its height, and the room at its sides.
const MISSING_HEIGHT: f32 = 0.72;
const MISSING_ROOM: f32 = 0.08;
const MAX_TYPED: usize = 500;
/// The room around what the pane shows.
const PADDING: f32 = 16.;

/// The field of the specimen's text. The Viewer keeps it beside the pane, for the window to leave the keys to it.
pub(super) fn field(cx: &mut App) -> Entity<TextInput> {
    cx.new(|cx| {
        TextInput::new(false, "", i18n::text("viewer-font-field"), cx)
            .field()
            .wrapped()
            .max_chars(MAX_TYPED)
            .pass_tab()
    })
}

/// What is picked of the field: from where, and where the cursor is, in UTF-16.
#[derive(Clone, Copy, PartialEq)]
struct Picked {
    from: usize,
    cursor: usize,
}

pub(super) struct FontPane {
    format: &'static Format,
    /// The file's bytes, which each text typed is read with.
    bytes: Arc<Vec<u8>>,
    /// Set as the Viewer closes.
    stop: Arc<AtomicBool>,
    name: SharedString,
    facts: [(SharedString, SharedString); 3],
    /// What was read last, or why it was not.
    specimen: Result<Arc<Specimen>, SharedString>,
    field: Entity<TextInput>,
    _typed: Subscription,
    /// The text `specimen` is of, or that is being read: the font's own characters when there is none.
    text: String,
    reading: Option<Task<()>>,
    pub(super) scroll: ScrollHandle,
    /// Whether the field had the keys as the pane was drawn last, and what was picked of it.
    typing: bool,
    picked: Option<Picked>,
    /// Whether the key pressed last in the pane picks all of the field.
    picks_all: bool,
    /// Whether its text was edited since the pane was drawn, and since the row of its cursor was brought into view.
    edited: bool,
    follows: bool,
}

impl FontPane {
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        font: Font,
        field: Entity<TextInput>,
        stop: Arc<AtomicBool>,
        cx: &mut Context<Self>,
    ) -> Self {
        let typed = cx.subscribe(&field, |this, _, event, cx| {
            if !matches!(event, InputEvent::Edited) {
                return;
            }
            this.edited = true;
            cx.notify();
            // One text is read at a time: what is typed meanwhile, once that is done.
            if this.reading.is_none() {
                this.read(cx);
            }
        });
        let said =
            |said: Option<String>| said.map_or_else(|| i18n::text("viewer-font-not-said").into(), SharedString::from);
        Self {
            format,
            bytes,
            stop,
            name: font.name().into(),
            facts: [
                (i18n::text("viewer-font-weight").into(), font.weight().into()),
                (i18n::text("viewer-font-maker").into(), said(font.maker())),
                (i18n::text("viewer-font-license").into(), said(font.license)),
            ],
            specimen: Ok(Arc::new(font.specimen)),
            field,
            _typed: typed,
            text: String::new(),
            reading: None,
            scroll: ScrollHandle::new(),
            typing: false,
            picked: None,
            picks_all: false,
            edited: false,
            follows: false,
        }
    }

    /// Reads the font again with the text of the field, if it is not the one read last.
    fn read(&mut self, cx: &mut Context<Self>) {
        let text: String = (self.field.read(cx).text().chars())
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        if text == self.text {
            return;
        }
        self.text.clone_from(&text);
        let command = reader::command(self.format, text.len());
        let (bytes, stop) = (self.bytes.clone(), self.stop.clone());
        let read = cx.background_executor().spawn(async move {
            let bytes = [bytes.as_slice(), text.as_bytes()].concat();
            reader::read(command(), Arc::new(bytes), reader::WITHIN, &stop)
        });
        self.reading = Some(cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                this.specimen = match read {
                    Ok(Contents::Font(font)) => Ok(Arc::new(font.specimen)),
                    Ok(Contents::Refused(why)) => Err(i18n::text(&why).into()),
                    Ok(_) => Err(i18n::text(NOT_SHOWN).into()),
                    Err(failure) => Err(failure.said().into()),
                };
                this.reading = None;
                this.read(cx);
                cx.notify();
            })
            .ok();
        }));
    }

    fn picked(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Picked> {
        let picked = (self.field).update(cx, |field, cx| field.selected_text_range(true, window, cx))?;
        Some(if picked.reversed {
            Picked {
                from: picked.range.end,
                cursor: picked.range.start,
            }
        } else {
            Picked {
                from: picked.range.start,
                cursor: picked.range.end,
            }
        })
    }

    /// Where the row of the field with the cursor, `at` in its text, was drawn last, with the room the field has around
    /// its rows.
    fn row_of(&self, at: usize, window: &mut Window, cx: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let cursor = (self.field).update(cx, |field, cx| {
            field.bounds_for_range(at..at, Bounds::default(), window, cx)
        })?;
        Some(cursor.dilate(px(8.)))
    }

    fn render_facts(&self) -> Div {
        let selector = format!("font-name {}", self.name);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .debug_selector(move || selector)
                    .tw_text_lg()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.name.clone()),
            )
            .children(self.facts.iter().map(|(label, said)| {
                let selector = format!("font-fact {label} {said}");
                div()
                    .debug_selector(move || selector)
                    .flex()
                    .gap_2()
                    .tw_text_xs()
                    .child(div().flex_none().w(px(72.)).text_color(MUTED_FG()).child(label.clone()))
                    .child(div().flex_1().min_w_0().child(said.clone()))
            }))
    }

    fn render_specimen(&self) -> Div {
        let note = |id: &str, note: SharedString| {
            let selector = format!("{id} {note}");
            div()
                .debug_selector(move || selector)
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(note)
        };
        let specimen = match &self.specimen {
            Ok(specimen) => specimen,
            Err(why) => return note("font-said", why.clone()),
        };
        div()
            .flex()
            .flex_col()
            .gap_4()
            .children(notes(specimen).into_iter().map(|said| note("font-note", said)))
            .children(SIZES.map(|size| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .debug_selector(move || format!("font-size {size}"))
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(format!("{size}px")),
                    )
                    .child(Sample {
                        specimen: specimen.clone(),
                        size,
                    })
            }))
    }
}

impl Render for FontPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let typing = self.field.read(cx).focus_handle(cx).is_focused(window);
        let picked = self.picked(window, cx);
        // The keys bring the cursor into view as they come to it and as they move it, but for those that pick all of the
        // text. What is pressed stays under the pointer, which may go on to pick more of it.
        let moved =
            typing && (!self.typing || (picked != self.picked && !self.picks_all)) && window.last_input_was_keyboard();
        if (mem::take(&mut self.follows) || moved)
            && let Some(row) = picked.and_then(|picked| self.row_of(picked.cursor, window, cx))
        {
            reveal(row, [&self.scroll]);
        }
        (self.typing, self.picked) = (typing, picked);
        // The field grows by a row as a long text is typed, which is known once it is drawn.
        if mem::take(&mut self.edited) {
            self.follows = true;
            cx.on_next_frame(window, |_, _, cx| cx.notify());
        }
        div()
            .debug_selector(|| "font-pane".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                this.picks_all = keystroke.key == "a" && keystroke.modifiers.secondary(cx);
            }))
            // The field, of one line, leaves them: they scroll what it is in, as a page in a browser.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if matches!(keystroke.key.as_str(), "pageup" | "pagedown")
                    && !keystroke.modifiers.modified()
                    && !this.field.read(cx).is_composing()
                    && scroll_by(&this.scroll, &keystroke.key)
                {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id("font-scroll")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p(px(PADDING))
                            .child(self.render_facts())
                            .child(
                                div()
                                    .debug_selector(|| "font-field".into())
                                    .w_full()
                                    .max_w(px(480.))
                                    .child(self.field.clone()),
                            )
                            .child(self.render_specimen()),
                    )
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

/// What the specimen does not show as the font has it.
fn notes(specimen: &Specimen) -> Vec<SharedString> {
    let mut notes = Vec::new();
    if !specimen.absent.is_empty() {
        let kinds: Vec<_> = specimen.absent.iter().map(|kind| i18n::text(kind)).collect();
        let kinds = kinds.join(&*i18n::text("viewer-font-separator"));
        notes.push(i18n::text_with("viewer-font-absent", [("kinds", kinds.into())]).into());
    }
    let mut glyphs = specimen.lines.iter().flat_map(|line| &line.glyphs);
    if glyphs.any(|glyph| glyph.outline.is_none()) {
        notes.push(i18n::text("viewer-font-missing").into());
    }
    if specimen.colored {
        notes.push(i18n::text("viewer-font-colored").into());
    }
    notes
}

/// The specimen at one size, its lines going on in as many rows as the width there is asks for.
struct Sample {
    specimen: Arc<Specimen>,
    size: f32,
}

fn row_height(specimen: &Specimen, size: f32) -> f32 {
    size * ((specimen.ascent + specimen.descent) / specimen.units).max(ROW)
}

/// The room to leave at the left and at the right of the rows, for what is drawn past their ends to be cut nowhere: none
/// for most fonts, whose characters keep to the pane's own.
fn margins(specimen: &Specimen, size: f32) -> [f32; 2] {
    (specimen.reach).map(|reach| (reach * size / specimen.units - PADDING).max(0.))
}

fn is_space(specimen: &Specimen, glyph: &Glyph) -> bool {
    (glyph.outline.and_then(|outline| specimen.outlines.get(outline))).is_some_and(|outline| outline.is_empty())
}

/// The rows of the lines, in `width` px at `size`: the line of each, and which of its glyphs.
fn rows(specimen: &Specimen, width: f32, size: f32) -> Vec<(&Line, Range<usize>)> {
    let width = width * specimen.units / size;
    let mut rows = Vec::new();
    for line in &specimen.lines {
        let (mut start, mut at, mut end) = (0, 0, 0.);
        let (mut free, mut tight) = (None, None);
        while let Some(glyph) = line.glyphs.get(at) {
            match glyph.wrap {
                _ if at == start => {}
                Wrap::Free => free = Some(at),
                Wrap::Tight => tight = Some(at),
                Wrap::Never => {}
            }
            end += glyph.advance as f32;
            // A space may stand past the end of a row.
            if end > width
                && !is_space(specimen, glyph)
                && let Some(next) = free.or(tight)
            {
                rows.push((line, start..next));
                (start, at, end) = (next, next, 0.);
                (free, tight) = (None, None);
                continue;
            }
            at += 1;
        }
        rows.push((line, start..at));
    }
    rows
}

/// The glyphs of a row of `line` from the left, in the order UAX #9 (L1 and L2) puts them in.
fn from_the_left<'a>(specimen: &Specimen, line: &'a Line, glyphs: Range<usize>) -> Vec<&'a Glyph> {
    let glyphs = &line.glyphs[glyphs];
    // The spaces a row ends with are at its end, whatever is read before them.
    let written = (glyphs.iter()).rposition(|glyph| !is_space(specimen, glyph));
    let written = written.map_or(0, |last| last + 1);
    let mut placed: Vec<(u8, &Glyph)> = (glyphs.iter().enumerate())
        .map(|(at, glyph)| (if at < written { glyph.level } else { line.rtl.into() }, glyph))
        .collect();
    let deepest = placed.iter().map(|(level, _)| *level).max().unwrap_or(0);
    for depth in (1..=deepest).rev() {
        for part in placed.chunk_by_mut(|(a, _), (b, _)| (*a >= depth) == (*b >= depth)) {
            if part[0].0 >= depth {
                part.reverse();
            }
        }
    }
    placed.into_iter().map(|(_, glyph)| glyph).collect()
}

/// What a row is drawn as, in the window: the outlines of its characters, and a box for each that the font lacks.
#[derive(Debug, Clone, Default)]
pub(super) struct Ink {
    pub(super) outlines: Vec<Segment>,
    pub(super) missing: Vec<Bounds<Pixels>>,
}

#[cfg(test)]
thread_local! {
    /// What was drawn last of the rows in view, by the size and the row.
    pub(super) static PAINTED: std::cell::RefCell<std::collections::BTreeMap<(u32, usize), Ink>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

impl Ink {
    /// The glyphs `glyphs` of `line` at `size` in a row `width` wide, whose baseline starts at `start`.
    fn of(specimen: &Specimen, line: &Line, glyphs: Range<usize>, size: f32, width: f32, start: Point<Pixels>) -> Self {
        let scale = size / specimen.units;
        let (mut left, base) = (f32::from(start.x), f32::from(start.y));
        let glyphs = from_the_left(specimen, line, glyphs);
        if line.rtl {
            // It ends at the right, where it is read from.
            left += width - glyphs.iter().map(|glyph| glyph.advance as f32 * scale).sum::<f32>();
        }
        let mut ink = Self::default();
        for glyph in glyphs {
            let advance = glyph.advance as f32 * scale;
            match glyph.outline {
                Some(outline) => {
                    let (x, y) = (left + glyph.x as f32 * scale, base - glyph.y as f32 * scale);
                    let placed = |[along, up]: [f32; 2]| [x + along * scale, y - up * scale];
                    let outline = specimen.outlines.get(outline).into_iter().flatten();
                    ink.outlines.extend(outline.map(|segment| match *segment {
                        Segment::Move(to) => Segment::Move(placed(to)),
                        Segment::Line(to) => Segment::Line(placed(to)),
                        Segment::Quad(by, to) => Segment::Quad(placed(by), placed(to)),
                        Segment::Cubic(a, b, to) => Segment::Cubic(placed(a), placed(b), placed(to)),
                        Segment::Close => Segment::Close,
                    }));
                }
                None => ink.missing.push(Bounds::new(
                    point(px(left + MISSING_ROOM * size), px(base - MISSING_HEIGHT * size)),
                    gpui::size(px(advance - 2. * MISSING_ROOM * size), px(MISSING_HEIGHT * size)),
                )),
            }
            left += advance;
        }
        ink
    }

    fn paint(&self, window: &mut Window) {
        for &missing in &self.missing {
            window.paint_quad(gpui::outline(missing, MUTED_FG(), BorderStyle::Solid));
        }
        // Where the parts of a character lie over each other, both are filled, as every font is drawn.
        let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions {
            fill_rule: FillRule::NonZero,
        }));
        let at = |[x, y]: [f32; 2]| point(px(x), px(y));
        for segment in &self.outlines {
            match *segment {
                Segment::Move(to) => path.move_to(at(to)),
                Segment::Line(to) => path.line_to(at(to)),
                Segment::Quad(by, to) => path.curve_to(at(to), at(by)),
                Segment::Cubic(a, b, to) => path.cubic_bezier_to(at(to), at(a), at(b)),
                Segment::Close => path.close(),
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, FOREGROUND());
        }
    }
}

impl Element for Sample {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.width = relative(1.).into();
        let (specimen, at) = (self.specimen.clone(), self.size);
        let layout = window.request_measured_layout(style, move |known, available, _, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let within = width.map_or(f32::MAX, f32::from) - margins(&specimen, at).iter().sum::<f32>();
            let rows = rows(&specimen, within, at).len();
            size(width.unwrap_or_default(), px(row_height(&specimen, at) * rows as f32))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let specimen = &self.specimen;
        let scale = self.size / specimen.units;
        let height = row_height(specimen, self.size);
        let baseline = (height + (specimen.ascent - specimen.descent) * scale) / 2.;
        let [before, after] = margins(specimen, self.size);
        let width = f32::from(bounds.size.width) - (before + after);
        let view = window.content_mask().bounds;
        for (row, (line, glyphs)) in rows(specimen, width, self.size).into_iter().enumerate() {
            let top = bounds.top() + px(height * row as f32);
            // A character may be drawn past its row, into the next.
            if top + px(height * 2.) < view.top() || top - px(height) > view.bottom() {
                continue;
            }
            // On the edge of a pixel, as gpui draws its text: the feet of the characters are blurred elsewhere.
            let start = point(bounds.left() + px(before), window.pixel_snap(top + px(baseline)));
            let ink = Ink::of(specimen, line, glyphs, self.size, width, start);
            ink.paint(window);
            #[cfg(test)]
            PAINTED.with_borrow_mut(|painted| painted.insert((self.size as u32, row), ink));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of `text` in a font whose characters are all 1 wide: a `_` is a space, before which a line does not go
    /// on, but after which it does.
    fn specimen(text: &str) -> Specimen {
        let glyph = |(at, c): (usize, char)| Glyph {
            outline: Some(usize::from(c == '_')),
            advance: 1,
            x: 0,
            y: 0,
            level: 0,
            wrap: if at > 0 && text.as_bytes()[at - 1] == b'_' {
                Wrap::Free
            } else {
                Wrap::Tight
            },
        };
        Specimen {
            units: 1.,
            ascent: 1.,
            descent: 0.,
            reach: [0.; 2],
            outlines: vec![vec![Segment::Close], vec![]],
            lines: vec![Line {
                rtl: false,
                glyphs: text.char_indices().map(glyph).collect(),
            }],
            absent: vec![],
            colored: false,
        }
    }

    #[test]
    fn a_line_goes_on_in_the_next_row_after_a_word_or_inside_one_longer_than_a_row() {
        for (text, width, expected) in [
            ("ab_cd", 5., &["ab_cd"][..]),
            ("ab_cd", 4., &["ab_", "cd"][..]),
            ("ab_cd", 2., &["ab_", "cd"][..]),
            ("abcde", 2., &["ab", "cd", "e"][..]),
            ("a_bcdef", 3., &["a_", "bcd", "ef"][..]),
            // Not even one character fits.
            ("abc", 0.5, &["a", "b", "c"][..]),
            ("", 5., &[""][..]),
        ] {
            let specimen = specimen(text);
            let rows: Vec<&str> = rows(&specimen, width, 1.)
                .into_iter()
                .map(|(_, glyphs)| &text[glyphs])
                .collect();
            assert_eq!(rows, expected, "{text} in {width}");
        }
    }

    #[test]
    fn a_line_read_from_the_right_starts_there() {
        let mut specimen = specimen("ab");
        specimen.outlines[0] = vec![Segment::Move([0., 0.])];
        specimen.lines[0].glyphs[0].advance = 3;
        let starts = |specimen: &Specimen| {
            Ink::of(specimen, &specimen.lines[0], 0..2, 10., 100., point(px(5.), px(0.))).outlines
        };
        assert_eq!(starts(&specimen), [Segment::Move([5., 0.]), Segment::Move([35., 0.])]);
        specimen.lines[0].rtl = true;
        for glyph in &mut specimen.lines[0].glyphs {
            glyph.level = 1;
        }
        // The second is at the left of the first, which ends at the right of the row.
        assert_eq!(starts(&specimen), [Segment::Move([65., 0.]), Segment::Move([75., 0.])]);
    }

    /// The characters of `text` in the font of the tests, as a row shows them from the left at 100px, told by how wide they
    /// are drawn: A 40px, B 20px, ا 10px and ب 50px.
    fn seen(text: &str) -> Vec<f32> {
        let mut file = include_bytes!("../../../tests/fixtures/font/sample.ttf").to_vec();
        file.extend_from_slice(text.as_bytes());
        let Contents::Font(font) = super::super::font::read(file, text.len()) else {
            panic!("it is a font");
        };
        let specimen = font.specimen;
        let line = &specimen.lines[0];
        let row = Ink::of(
            &specimen,
            line,
            0..line.glyphs.len(),
            100.,
            1000.,
            point(px(0.), px(0.)),
        );
        let mut drawn: Vec<[f32; 2]> = Vec::new();
        for segment in &row.outlines {
            match (*segment, drawn.last_mut()) {
                (Segment::Move([x, _]), _) => drawn.push([x, x]),
                (Segment::Line([x, _]), Some([left, right])) => (*left, *right) = (left.min(x), right.max(x)),
                _ => {}
            }
        }
        drawn.sort_by(|a, b| a[0].total_cmp(&b[0]));
        drawn.iter().map(|[left, right]| (right - left).round()).collect()
    }

    #[test]
    fn words_read_from_the_left_and_from_the_right_are_each_in_their_order() {
        assert_eq!(seen("AB"), [40., 20.]);
        assert_eq!(seen("اب"), [50., 10.]);
        // The one read first is at the left when it is read from the left, and at the right when from the right.
        assert_eq!(seen("AB با"), [40., 20., 10., 50.]);
        assert_eq!(seen("با AB"), [40., 20., 10., 50.]);
        assert_eq!(seen("AB با B"), [40., 20., 10., 50., 20.]);
    }
}

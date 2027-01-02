// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text field the platform's IME writes into: each field is an entity that takes keys while focused, and hands
//! the IME its text, selection and where to show its window through `gpui::EntityInputHandler`.

use std::{cell::RefCell, ops::Range, rc::Rc};

use gasho_gpui_primitives::md_looks::{self, LineStyle, Look};
use gasho_gpui_primitives::text_edit::TextBuffer;
use gpui::{
    App, AvailableSpace, Bounds, ClipboardEntry, ClipboardItem, ContentMask, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Font, FontStyle, FontWeight,
    GlobalElementId, HorizontalMap, Image, KeyDownEvent, Keystroke, LayoutDirection, LayoutId, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, ScrollHandle, SharedString,
    StrikethroughStyle, Style, Subscription, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine,
    div, fill, point, prelude::*, px, relative, size,
};

use crate::fonts::cjk_in_sans;
use crate::md_input::{self, DisplayLine};
use crate::theme::{
    BACKGROUND, FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, MUTED_ON_GRAY, NEUTRAL_500, RADIUS_LG, RADIUS_MD, RADIUS_XL,
    RING, SUBTLE_FG, SUBTLE_ON_GRAY, SURFACE, TwText, alpha, border, border_hover, has_input_focus_border,
    input_border, input_focus_border, overlay, rgb, well, with_ring,
};
use crate::touch::{self, ScrollsAcross as _, ScrollsDown as _};
use crate::{focus_ring, reading, texts};

mod touch_menu;

pub fn clipboard_images(item: ClipboardItem) -> Vec<Image> {
    item.into_entries()
        .filter_map(|entry| match entry {
            ClipboardEntry::Image(image) if !image.bytes.is_empty() => Some(image),
            _ => None,
        })
        .collect()
}

/// How tall the message box grows, its room above and below the text in it (gasho-web's `PromptInput`, `maxHeight`:
/// the height of CodeMirror's content, which has the room in it).
const PROMPT_MAX_HEIGHT: f32 = 224.;
/// The text of a clipboard's entries, a line each, trimmed, without the empty ones.
fn clipboard_lines(item: &ClipboardItem) -> Vec<String> {
    item.entries()
        .iter()
        .filter_map(|entry| match entry {
            ClipboardEntry::String(text) => Some(text.text()),
            _ => None,
        })
        .flat_map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether a paste into the message box attaches the clipboard's images: not when it has text as well (gasho-web's
/// `pastedFiles`), as a spreadsheet puts a picture of the cells copied beside their text.
pub fn pastes_images(item: &ClipboardItem) -> bool {
    let image = item
        .entries()
        .iter()
        .any(|entry| matches!(entry, ClipboardEntry::Image(image) if !image.bytes.is_empty()));
    image && clipboard_lines(item).is_empty()
}

/// The files a paste into the message box attaches, copied in a file manager, where the platform gives them: none
/// when the clipboard has text besides their names, one a line (gasho-web's `pastedFiles`). gpui on Linux gives no
/// files from the clipboard.
pub fn pasted_paths(item: &ClipboardItem) -> Vec<std::path::PathBuf> {
    let paths: Vec<std::path::PathBuf> = item
        .entries()
        .iter()
        .filter_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
            _ => None,
        })
        .flatten()
        .collect();
    let mut lines = clipboard_lines(item);
    if paths.is_empty() || lines.is_empty() {
        return paths;
    }
    let mut names: Vec<String> = paths
        .iter()
        .filter_map(|p| p.file_name())
        .map(|n| n.to_string_lossy().trim().to_owned())
        .collect();
    lines.sort();
    names.sort();
    if lines == names { paths } else { Vec::new() }
}

/// What a field asks of the screen it is on.
pub enum InputEvent {
    /// Enter (in a field that sends with a modifier: Ctrl+Enter, ⌘+Enter on macOS), the IME not composing.
    Submit,
    /// Tab, or Shift+Tab with `back`.
    Tab { back: bool },
    /// A key the screen takes while it shows a list over the field (the "/" and ":" lists of the message box).
    Nav(Nav),
    /// ↑/↓ history recall requested from the first/last line of the prompt box.
    History(HistoryNav),
    /// User directly edited the text (typing, paste, backspace/delete, newline): exits history browsing.
    Edited,
    /// Images pasted from the clipboard into the prompt box.
    PasteImages(RefCell<Vec<Image>>),
    /// Files copied in a file manager pasted into the prompt box ([`pasted_paths`]).
    PastePaths(RefCell<Vec<std::path::PathBuf>>),
    /// The field lost the focus (`onBlur`), once it has been drawn.
    Blur,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryNav {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    /// Tab: the row chosen in the list, or its first.
    Tab,
    /// Enter: the row chosen in the list (the "/" list sends what was typed while none is chosen).
    Enter,
    Close,
}

/// What Ctrl+K deleted last, which Ctrl+Y puts in on macOS (NSTextView's kill buffer): one for all the fields, as macOS
/// keeps one for an app, and apart from the clipboard.
#[derive(Default)]
struct Killed(String);

impl gpui::Global for Killed {}

/// Whether a key is one the fields leave to the window: the app's, which knows what its keys do.
struct LeftToWindow(fn(&Keystroke, &mut App) -> bool);

impl gpui::Global for LeftToWindow {}

/// Has the fields leave to the window the keys `left` says are its own, from now on.
pub fn leave_to_window(left: fn(&Keystroke, &mut App) -> bool, cx: &mut App) {
    cx.set_global(LeftToWindow(left));
}

fn left_to_window(keystroke: &Keystroke, cx: &mut App) -> bool {
    let left = cx.try_global::<LeftToWindow>().map(|told| told.0);
    left.is_some_and(|left| left(keystroke, cx))
}

/// The arrow macOS's Ctrl+N or Ctrl+P stands for, with Shift kept (NSTextView's `moveDown:` and `moveUp:`).
fn arrow_of(keystroke: &Keystroke) -> Option<Keystroke> {
    let m = keystroke.modifiers;
    if !m.control || m.alt || m.platform || m.function {
        return None;
    }
    let key = match keystroke.key.as_str() {
        "n" => "down",
        "p" => "up",
        _ => return None,
    };
    Some(Keystroke {
        modifiers: Modifiers {
            shift: m.shift,
            ..Modifiers::default()
        },
        key: key.into(),
        key_char: None,
    })
}

pub struct TextInput {
    focus: FocusHandle,
    buffer: TextBuffer,
    placeholder: Placeholder,
    /// The text as last painted, to find a place in it by the mouse or for the IME.
    layout: Option<Layout>,
    /// The text as shaped for painting, kept until it is to be painted otherwise.
    shapes: RefCell<Shapes>,
    /// Font and bounds from the most recent paint, used to re-shape on demand if a key/IME/pointer event arrives
    /// after text changed and invalidated `layout` before the next paint.
    last_paint: Option<PaintMetrics>,
    /// Visual row chosen by vertical movement or pointer click, breaking ties at soft-wrap boundaries where the end of
    /// one wrapped row and the start of the next share the same UTF-8 byte offset.
    visual_line: Option<usize>,
    /// Whether the mouse, pressed in the field, is selecting.
    selecting: bool,
    /// The word or the line a double or a triple click selected: dragging from it selects whole ones.
    selecting_from: Option<(Range<usize>, Unit)>,
    /// The scrolling of a multiline field taller than it may grow.
    scroll: ScrollHandle,
    /// The scrolling of what a file's editor is in, which grows with its text: that, not the editor, scrolls to the
    /// cursor's line (gasho-web's `Editor`).
    outer_scroll: Option<ScrollHandle>,
    /// Whether the cursor moved or the text changed since the last paint: the field then scrolls to the cursor.
    follow_cursor: bool,
    /// Where the mouse pressed what the field took the place of: the cursor goes there as the text is first painted.
    pressed: Option<Point<Pixels>>,
    /// A code in a small field ([`Self::small_code`]).
    small_code: bool,
    /// The name of a chat of Just Chat ([`Self::chat_name`]).
    chat_name: bool,
    /// The clone palette's box ([`Self::palette_box`]).
    palette_box: bool,
    /// Drawn without a box of its own, in a box of the screen's (the palette's search box).
    bare: bool,
    /// The field of gasho-web's search box (`IOSSearchBar`): `text-sm`, with no room above and below it, its
    /// placeholder `text-muted-foreground`.
    search: bool,
    address: bool,
    comment: bool,
    /// gasho-web's `FIELD` of the settings: `rounded-lg border border-border px-2.5 py-1.5`.
    field: bool,
    /// The `INPUT` of gasho-web's dialogs that add an account: `rounded-lg border border-border px-3 py-2`.
    form: bool,
    /// `font-mono text-xs`.
    mono: bool,
    /// `font-mono` at the size it has.
    font_mono: bool,
    /// Room kept at its right for a button over it (`pr-9`).
    right_room: f32,
    /// Its text is drawn as dots, and not copied (`type="password"`).
    masked: bool,
    /// The message box: drawn without a box of its own, a little larger.
    prompt: bool,
    /// A file editor, with the chosen line wrapping.
    editor_wrap: Option<bool>,
    /// The room there is for the message, on a device used by touch ([`Self::set_room`]).
    room: Option<Pixels>,
    /// Enter puts in a line break, and Ctrl+Enter (⌘+Enter) sends.
    send_with_modifier: bool,
    /// The Enter pressed last was with ⌘ or Ctrl.
    entered_with_modifier: bool,
    /// How high a field of lines grows with its text, in the place of the 160 px it does.
    max_height: Option<Pixels>,
    /// Enter sends, Shift+Enter (Alt+Enter) puts in a line break, and Ctrl+Enter (⌘+Enter) sends too: gasho-web's
    /// `PromptInput` on a desktop (`enter = enterToSend ?? finePointer`).
    enter_sends: bool,
    /// Nothing can be typed or chosen in it (gasho-web's `disabled`: CodeMirror's `editable` off, while the working
    /// server is offline, and an `input`'s while its dialog waits).
    read_only: bool,
    // The question card owns the Tab order because it also contains buttons and choices.
    question: bool,
    /// It lies on a gray ground, which its placeholder is told apart from in Light ([`SUBTLE_ON_GRAY`]).
    on_gray: bool,
    /// Its one line is wrapped to its width ([`Self::wrapped`]).
    wrapped: bool,
    /// Tab in it is left to the window ([`Self::pass_tab`]).
    pass_tab: bool,
    /// The screen shows a list over the field: ↑↓, Tab, Enter and Esc go to it.
    intercept: bool,
    /// The message box shows its Markdown formatted (gasho-web's `markdownLooks`), but for a shell command.
    markdown: bool,
    /// Whether the field had the focus as it was last drawn: away from it, every mark of the Markdown is hidden.
    focused: bool,
    /// What says [`InputEvent::Blur`]: made as the field is first drawn, where the window is known.
    blur: Option<Subscription>,
    /// Whether a Ctrl+K adds what it deletes to what the one before it kept: nothing but deleting came between them,
    /// as NSTextView's.
    kill_appends: bool,
    /// Touched since it took the focus or another screen opened: until then, a device used by touch keeps its keyboard
    /// down ([`touch`]).
    touched: bool,
    /// Where a long press opened its menu ([`touch_menu`]).
    touch_menu: Option<touch::menu::Opened>,
}

/// A shaped logical line inside [`Layout`]: painted by GPUI in production, or a faithful GPUI wrap-boundary model in
/// headless tests (where GPUI cannot open a platform window without a display server).
enum LayoutLine {
    Painted(Box<WrappedLine>),
    /// A line of the message box with its Markdown formatted: what is drawn of it, shaped, and where it is in the
    /// line's room.
    Styled(Box<StyledLine>),
    #[cfg(all(test, target_os = "linux"))]
    TestWrapped {
        len: usize,
        /// `(byte_offset, unwrapped_x)` for each character start, plus `(len, total_width)`.
        stops: Vec<(usize, Pixels)>,
        /// Byte offsets where soft wraps occur (matching `WrappedLineLayout::wrap_boundaries`).
        boundaries: Vec<usize>,
    },
}

/// A line drawn with its Markdown formatted: its text's marks left out ([`DisplayLine`]), set in by a quote's border
/// or a code block's room.
struct StyledLine {
    inner: LayoutLine,
    line: DisplayLine,
    /// From the left of the field to the text, and from the text to its right.
    left: Pixels,
    right: Pixels,
    /// Room above the first row and under the last (a code block's `-first` and `-last`).
    top: Pixels,
    bottom: Pixels,
    /// The line's font size: an empty fence is as tall as it.
    font_size: Pixels,
    /// How wide its text's room is, where it is drawn the other way round than the field: code in a message read from
    /// right to left.
    turned: Option<Pixels>,
}

impl StyledLine {
    /// The side its text is drawn from in a field drawn from that of `field`.
    fn direction(&self, field: LayoutDirection) -> LayoutDirection {
        if self.turned.is_some() {
            LayoutDirection::LeftToRight
        } else {
            field
        }
    }

    /// A place in its text's room for one in the field's coordinates, and the other way round.
    fn across(&self, at: Point<Pixels>) -> Point<Pixels> {
        point(self.turned.map_or(at.x, |width| width - at.x), at.y)
    }

    /// The fence of a code block, its marks hidden, is a sliver (gasho-web's `cm-md-fence`, `lineHeight: 0.25rem`):
    /// the browser draws the empty line as tall as its font, 12.9px in the code's 0.86em of 15px.
    fn row_height(&self, line_height: Pixels) -> Pixels {
        if self.line.style.fence {
            self.font_size.min(line_height)
        } else {
            line_height
        }
    }

    fn offset(&self) -> Point<Pixels> {
        point(self.left, self.top)
    }
}

/// How each line of a style is set in its room (gasho-web's `editorTheme`).
fn line_room(style: &LineStyle) -> (Pixels, Pixels, Pixels, Pixels) {
    let mut left = px(0.);
    let mut right = px(0.);
    if style.quote {
        // `borderLeft: 2px`, `paddingLeft: 0.75rem`.
        left = px(14.);
    }
    if style.code_block {
        // `padding: 0 0.75rem`, within a quote's border.
        left = if style.quote { px(14.) } else { px(12.) };
        right = px(12.);
    }
    let top = if style.code_block && style.code_first {
        px(4.)
    } else {
        px(0.)
    };
    let bottom = if style.code_block && style.code_last {
        px(4.)
    } else {
        px(0.)
    };
    (left, right, top, bottom)
}

/// gasho-web's `cm-md-h1` (`1.25em`), `cm-md-h2` (`1.125em`) and `cm-md-codeblock` (`0.86em`).
fn line_font_size(style: &LineStyle, font_size: Pixels) -> Pixels {
    match style.heading {
        1 => font_size * 1.25,
        2 => font_size * 1.125,
        _ if style.code_block => font_size * 0.86,
        _ => font_size,
    }
}

/// The runs of what is drawn of a line starting at `start` of the text: its line's style and its marks, the selection
/// on the accent's ground, the IME's text being composed underlined.
fn line_runs(
    line: &DisplayLine,
    font: &Font,
    start: usize,
    selected: &Range<usize>,
    marked: Option<&Range<usize>>,
) -> Vec<TextRun> {
    let end = start + line.len;
    let shown = |r: &Range<usize>| -> Option<Range<usize>> {
        let (from, to) = (r.start.max(start), r.end.min(end));
        (from < to).then(|| line.to_shown(from - start)..line.to_shown(to - start))
    };
    let selected = shown(selected);
    let marked = marked.and_then(shown);
    let mut cuts = vec![0, line.shown.len()];
    cuts.extend(line.marks.iter().flat_map(|(r, _)| [r.start, r.end]));
    cuts.extend(selected.iter().chain(marked.iter()).flat_map(|r| [r.start, r.end]));
    cuts.sort_unstable();
    cuts.dedup();
    let style = line.style;
    let mut base = font.clone();
    if style.heading > 0 {
        base.weight = FontWeight::SEMIBOLD;
    }
    if style.code_block {
        base.family = MONO.into();
    }
    let base_color = if style.quote { MUTED_FG() } else { FOREGROUND() };
    let mut runs: Vec<TextRun> = cuts
        .windows(2)
        .filter(|cut| cut[0] < cut[1])
        .map(|cut| {
            let (from, to) = (cut[0], cut[1]);
            let marks = line
                .marks
                .iter()
                .find(|(r, _)| r.start <= from && to <= r.end)
                .map(|(_, m)| *m)
                .unwrap_or_default();
            let mut font = base.clone();
            if marks.strong {
                font.weight = FontWeight::BOLD;
            }
            if marks.emphasis {
                font.style = FontStyle::Italic;
            }
            if marks.code {
                font.family = MONO.into();
            }
            let color = if marks.strikethrough || marks.bullet {
                MUTED_FG()
            } else {
                base_color
            };
            let mut run = TextRun {
                len: to - from,
                font,
                color: rgb(color).into(),
                background_color: None,
                underline: marks.link.then(|| UnderlineStyle {
                    color: Some(NEUTRAL_500().into()),
                    thickness: px(1.),
                    wavy: false,
                }),
                strikethrough: marks.strikethrough.then(|| StrikethroughStyle {
                    color: Some(MUTED_FG().into()),
                    thickness: px(1.),
                }),
            };
            if selected.as_ref().is_some_and(|r| r.start <= from && to <= r.end) {
                run.background_color = Some(overlay(0x33).into());
            }
            if marked.as_ref().is_some_and(|r| r.start <= from && to <= r.end) {
                run.underline = Some(UnderlineStyle {
                    color: Some(FOREGROUND().into()),
                    thickness: px(1.),
                    wavy: false,
                });
            }
            run
        })
        .collect();
    if runs.is_empty() {
        runs.push(TextRun {
            len: 0,
            font: base,
            color: rgb(base_color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }
    cjk_in_sans(&line.shown, runs)
}

impl LayoutLine {
    fn len(&self) -> usize {
        match self {
            Self::Styled(line) => line.line.len,
            Self::Painted(line) => line.len(),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { len, .. } => *len,
        }
    }

    fn row_count(&self) -> usize {
        match self {
            Self::Styled(line) => line.inner.row_count(),
            Self::Painted(line) => line.wrap_boundaries().len() + 1,
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { boundaries, .. } => boundaries.len() + 1,
        }
    }

    /// How wide the line is, unwrapped.
    fn width(&self) -> Pixels {
        match self {
            Self::Styled(line) => line.inner.width() + line.left + line.right,
            Self::Painted(line) => line.width(),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { stops, .. } => stops.last().map_or(px(0.), |&(_, x)| x),
        }
    }

    fn painted(&self) -> Option<&WrappedLine> {
        match self {
            Self::Styled(_) => None,
            Self::Painted(line) => Some(line),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { .. } => None,
        }
    }

    fn wrap_boundary_offset(&self, boundary_ix: usize) -> Option<usize> {
        match self {
            Self::Styled(line) => line
                .inner
                .wrap_boundary_offset(boundary_ix)
                .map(|at| line.line.to_text(at)),
            Self::Painted(line) if !line.is_left_to_right() => {
                let (row, _) = line.row_extents().into_iter().nth(boundary_ix + 1)?;
                Some(row.start)
            }
            Self::Painted(line) => {
                let boundary = line.wrap_boundaries().get(boundary_ix)?;
                let run = line.runs().get(boundary.run_ix)?;
                let glyph = run.glyphs.get(boundary.glyph_ix)?;
                Some(glyph.index)
            }
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { boundaries, .. } => boundaries.get(boundary_ix).copied(),
        }
    }

    /// How tall the line is drawn, its rows and its room.
    fn height(&self, line_height: Pixels) -> Pixels {
        match self {
            Self::Styled(line) => line.top + line.row_height(line_height) * line.inner.row_count() as f32 + line.bottom,
            _ => line_height * self.row_count() as f32,
        }
    }

    /// Where the row `row` of the line is drawn, from the line's top.
    fn row_top(&self, row: usize, line_height: Pixels) -> Pixels {
        match self {
            Self::Styled(line) => line.top + line.row_height(line_height) * row as f32,
            _ => line_height * row as f32,
        }
    }

    /// The row a point at `y` from the line's top is on.
    fn row_at(&self, y: Pixels, line_height: Pixels) -> usize {
        let (y, height) = match self {
            Self::Styled(line) => (y - line.top, line.row_height(line_height)),
            _ => (y, line_height),
        };
        ((y / height).floor().max(0.) as usize).min(self.row_count() - 1)
    }

    /// Whether what comes first is on the left throughout it, in a field drawn from the side `direction` says.
    fn is_left_to_right(&self, direction: LayoutDirection) -> bool {
        match self {
            Self::Styled(line) => line.turned.is_none() && line.inner.is_left_to_right(direction),
            Self::Painted(line) => direction == LayoutDirection::LeftToRight && line.is_left_to_right(),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { .. } => true,
        }
    }

    /// The part of the line that is on the row `row`.
    fn row_range(&self, row: usize) -> Range<usize> {
        let start = row.checked_sub(1).and_then(|before| self.wrap_boundary_offset(before));
        start.unwrap_or(0)..self.wrap_boundary_offset(row).unwrap_or(self.len())
    }

    /// Where the cursor goes at `index` on the row `row`, which holds it or ends at it, from where the line starts.
    fn position_in_row(
        &self,
        row: usize,
        index: usize,
        line_height: Pixels,
        direction: LayoutDirection,
    ) -> Option<Point<Pixels>> {
        match self {
            Self::Styled(line) => line
                .inner
                .position_in_row(
                    row,
                    line.line.to_shown(index),
                    line.row_height(line_height),
                    line.direction(direction),
                )
                .map(|at| line.across(at) + line.offset()),
            Self::Painted(line) => line.caret_position_in_row(row, index, line_height, direction),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { .. } => {
                let at = self.position_for_index(index, line_height, direction)?;
                let top = line_height * row as f32;
                Some(point(if at.y == top { at.x } else { px(0.) }, top))
            }
        }
    }

    /// Where the cursor goes at `index`, from where the line starts in a field drawn from the side `direction` says:
    /// at the end of a row rather than at the start of the next one.
    fn position_for_index(
        &self,
        index: usize,
        line_height: Pixels,
        direction: LayoutDirection,
    ) -> Option<Point<Pixels>> {
        match self {
            Self::Styled(line) => line
                .inner
                .position_for_index(
                    line.line.to_shown(index),
                    line.row_height(line_height),
                    line.direction(direction),
                )
                .map(|at| line.across(at) + line.offset()),
            Self::Painted(line) => line.caret_position(index, line_height, direction),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { len, stops, boundaries } => {
                let x_for = |idx: usize| {
                    stops
                        .iter()
                        .find_map(|&(b, x)| (b == idx).then_some(x))
                        .unwrap_or_else(|| stops.last().map_or(px(0.), |&(_, x)| x))
                };
                let mut line_start_ix = 0;
                for (ix, line_end_ix) in boundaries.iter().copied().chain([*len]).enumerate() {
                    let line_y = line_height * ix as f32;
                    if index < line_start_ix {
                        break;
                    } else if index > line_end_ix {
                        line_start_ix = line_end_ix;
                        continue;
                    } else {
                        return Some(point(x_for(index) - x_for(line_start_ix), line_y));
                    }
                }
                None
            }
        }
    }

    fn closest_index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
        direction: LayoutDirection,
    ) -> Result<usize, usize> {
        match self {
            Self::Styled(line) => {
                let height = line.row_height(line_height);
                let mut at = line.across(position - line.offset());
                let rows = height * line.inner.row_count() as f32;
                at.y = at.y.clamp(px(0.), (rows - px(1.)).max(px(0.)));
                line.inner
                    .closest_index_for_position(at, height, line.direction(direction))
                    .map(|i| line.line.to_text(i))
                    .map_err(|i| line.line.to_text(i))
            }
            Self::Painted(line) => Ok(line.closest_caret_index(position, line_height, direction)),
            #[cfg(all(test, target_os = "linux"))]
            Self::TestWrapped { len, stops, boundaries } => {
                let x_for = |idx: usize| {
                    stops
                        .iter()
                        .find_map(|&(b, x)| (b == idx).then_some(x))
                        .unwrap_or_else(|| stops.last().map_or(px(0.), |&(_, x)| x))
                };
                let wrapped_line_ix = (position.y / line_height) as usize;
                let line_start_ix = if wrapped_line_ix > 0 {
                    let Some(&b) = boundaries.get(wrapped_line_ix - 1) else {
                        return Err(0);
                    };
                    b
                } else {
                    0
                };
                let line_end_ix = boundaries.get(wrapped_line_ix).copied().unwrap_or(*len);
                let start_x = x_for(line_start_ix);
                let end_x = x_for(line_end_ix);
                let unwrapped_x = position.x + start_x;
                if unwrapped_x < start_x {
                    return Err(line_start_ix);
                }
                if unwrapped_x >= end_x {
                    return Err(line_end_ix);
                }
                let mut prev_idx = line_start_ix;
                let mut prev_x = start_x;
                for &(idx, x) in stops {
                    if idx < line_start_ix || idx > line_end_ix {
                        continue;
                    }
                    if x >= unwrapped_x {
                        return Ok(if x - unwrapped_x < unwrapped_x - prev_x {
                            idx
                        } else {
                            prev_idx
                        });
                    }
                    prev_idx = idx;
                    prev_x = x;
                }
                Ok(line_end_ix)
            }
        }
    }
}

/// What a double or a triple click selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Word,
    Line,
}

impl Unit {
    fn at(self, buffer: &TextBuffer, offset: usize) -> Range<usize> {
        match self {
            Self::Word => buffer.word_at(offset),
            Self::Line => buffer.line_with_break_at(offset),
        }
    }
}

/// The side a field's text is drawn from, and where the coordinates it is drawn in are in the window: a field drawn
/// from left to right on a screen read from right to left has its own.
#[derive(Clone, Copy, Default)]
struct Flow {
    direction: LayoutDirection,
    map: HorizontalMap,
}

impl Flow {
    fn of(window: &Window) -> Self {
        Self {
            direction: window.layout_direction(),
            map: window.horizontal_map(),
        }
    }
}

#[derive(Clone)]
struct PaintMetrics {
    flow: Flow,
    origin: Point<Pixels>,
    /// How far the text of a field of one line went sideways ([`sent_across`]).
    across: Pixels,
    width: Pixels,
    font_size: Pixels,
    line_height: Pixels,
    font: gpui::Font,
}

/// The lines of a field as painted: one for each line of its text, wrapped to the field's width.
struct Layout {
    lines: Rc<[LayoutLine]>,
    flow: Flow,
    origin: Point<Pixels>,
    line_height: Pixels,
    /// Whether the placeholder was painted in place of the empty text.
    placeholder: bool,
}

impl Layout {
    /// The widest line, unwrapped.
    fn width(&self) -> Pixels {
        self.lines.iter().map(LayoutLine::width).max().unwrap_or_default()
    }

    fn height(&self, line: &LayoutLine) -> Pixels {
        line.height(self.line_height)
    }

    fn total_visual_lines(&self) -> usize {
        if self.placeholder || self.lines.is_empty() {
            return 1;
        }
        self.lines.iter().map(LayoutLine::row_count).sum::<usize>().max(1)
    }

    /// The lines that are between `from` and `to` when the first is painted at `top`, with where each is painted.
    fn lines_between(&self, top: Pixels, from: Pixels, to: Pixels) -> impl Iterator<Item = (Pixels, &LayoutLine)> {
        let mut bottom = top;
        self.lines
            .iter()
            .map(move |line| {
                let at = bottom;
                bottom += self.height(line);
                (at, bottom, line)
            })
            .skip_while(move |&(_, bottom, _)| bottom <= from)
            .take_while(move |&(at, _, _)| at < to)
            .map(|(at, _, line)| (at, line))
    }

    fn wrap_boundary_offset(line: &LayoutLine, boundary_ix: usize) -> Option<usize> {
        line.wrap_boundary_offset(boundary_ix)
    }

    fn is_on_first_visual_line(&self, offset: usize, preferred_row: Option<usize>) -> bool {
        self.placeholder || self.position_with_row(offset, preferred_row).1 == 0
    }

    fn is_on_last_visual_line(&self, offset: usize, preferred_row: Option<usize>) -> bool {
        self.placeholder || self.position_with_row(offset, preferred_row).1 + 1 >= self.total_visual_lines()
    }

    /// Where the UTF-8 offset is from the origin, and which visual row (`0..total_visual_lines`) it lies on.
    /// `preferred_row` breaks soft-wrap boundary ties where the end of row `r` and start of row `r + 1` share an offset.
    fn position_with_row(&self, offset: usize, preferred_row: Option<usize>) -> (Point<Pixels>, usize) {
        if self.placeholder {
            return (point(px(0.), px(0.)), 0);
        }
        let mut start = 0;
        let mut base_row = 0;
        let mut y = px(0.);
        for line in self.lines.iter() {
            let rows = line.row_count();
            let end = start + line.len();
            if offset <= end {
                let local = offset - start;
                if let Some(pref) = preferred_row
                    && pref >= base_row
                    && pref < base_row + rows
                {
                    let sub = pref - base_row;
                    if sub > 0
                        && Self::wrap_boundary_offset(line, sub - 1) == Some(local)
                        && let Some(at) = line.position_in_row(sub, local, self.line_height, self.flow.direction)
                    {
                        return (point(at.x, y + at.y), pref);
                    }
                }
                let at = line
                    .position_for_index(local, self.line_height, self.flow.direction)
                    .unwrap_or_default();
                let sub = line.row_at(at.y, self.line_height);
                return (point(at.x, y + at.y), base_row + sub);
            }
            start = end + 1;
            base_row += rows;
            y += self.height(line);
        }
        (point(px(0.), y), base_row.saturating_sub(1))
    }

    /// Where the UTF-8 offset is, from the origin.
    fn position(&self, offset: usize) -> Point<Pixels> {
        self.position_with_row(offset, None).0
    }

    /// The UTF-8 offset and visual row closest to a point from the origin.
    fn offset_and_row(&self, at: Point<Pixels>) -> (usize, usize) {
        if self.placeholder || self.lines.is_empty() {
            return (0, 0);
        }
        let mut start = 0;
        let mut base_row = 0;
        let mut y = px(0.);
        let last = self.lines.len().saturating_sub(1);
        for (i, line) in self.lines.iter().enumerate() {
            let rows = line.row_count();
            let height = self.height(line);
            if at.y < y + height || i == last {
                let mut local = point(at.x, at.y - y);
                if local.y < px(0.) {
                    local.y = px(0.);
                }
                if local.y >= height {
                    local.y = height - px(1.);
                }
                let sub = line.row_at(local.y, self.line_height).min(rows - 1);
                let index = line
                    .closest_index_for_position(local, self.line_height, self.flow.direction)
                    .unwrap_or_else(|index| index);
                return (start + index, base_row + sub);
            }
            start += line.len() + 1;
            base_row += rows;
            y += height;
        }
        (0, 0)
    }

    /// The line that the visual row `row` is of, where it starts in the text, and which of its rows it is.
    fn line_of_row(&self, row: usize) -> Option<(&LayoutLine, usize, usize)> {
        let mut start = 0;
        let mut base = 0;
        for line in self.lines.iter() {
            let rows = line.row_count();
            if row < base + rows {
                return Some((line, start, row - base));
            }
            start += line.len() + 1;
            base += rows;
        }
        None
    }

    /// The part of the text that is on the visual row `row`.
    fn row_range(&self, row: usize) -> Option<Range<usize>> {
        let (line, start, sub) = self.line_of_row(row)?;
        let range = line.row_range(sub);
        Some(start + range.start..start + range.end)
    }

    /// The offset of `text` where the cursor goes next from `cursor` on the visual row `row`, to the screen's right with
    /// `right`, or none at that end of the row.
    ///
    /// Where letters read from left to right and from right to left meet, the places on the screen do not go as the
    /// offsets do, and two offsets may share one.
    fn beside(&self, text: &str, cursor: usize, row: usize, right: bool) -> Option<usize> {
        let (line, start, sub) = self.line_of_row(row)?;
        let range = line.row_range(sub);
        let x = |index: usize| {
            let at = line.position_in_row(sub, index, self.line_height, self.flow.direction)?;
            Some(match self.flow.direction {
                LayoutDirection::LeftToRight => at.x,
                LayoutDirection::RightToLeft => -at.x,
            })
        };
        let from = x(cursor.checked_sub(start)?)?;
        let mut next: Option<(Pixels, usize)> = None;
        let row = &text[start + range.start..start + range.end];
        let offsets = row.char_indices().map(|(at, _)| at).chain([row.len()]);
        for index in offsets.map(|at| range.start + at) {
            let away = if right { x(index)? - from } else { from - x(index)? };
            // The places of one offset told twice may differ by a rounding.
            if away < px(0.01) {
                continue;
            }
            let offset = start + index;
            let nearer = next.is_none_or(|(known, at)| {
                away < known - px(0.01) || away < known + px(0.01) && offset.abs_diff(cursor) < at.abs_diff(cursor)
            });
            if nearer {
                next = Some((away, offset));
            }
        }
        next.map(|(_, offset)| offset)
    }

    fn offset_on_visual_row(&self, x: Pixels, target_row: usize) -> (usize, usize) {
        let clamped = target_row.min(self.total_visual_lines().saturating_sub(1));
        self.offset_and_row(point(x, self.row_middle(clamped)))
    }

    /// The middle of the visual row `row`, from the origin.
    fn row_middle(&self, row: usize) -> Pixels {
        let mut base = 0;
        let mut y = px(0.);
        for line in self.lines.iter() {
            let rows = line.row_count();
            if row < base + rows {
                let top = line.row_top(row - base, self.line_height);
                let bottom = if row - base + 1 < rows {
                    line.row_top(row - base + 1, self.line_height)
                } else {
                    self.height(line)
                };
                return y + (top + bottom) * 0.5;
            }
            base += rows;
            y += self.height(line);
        }
        self.line_height * row as f32 + self.line_height * 0.5
    }

    /// The UTF-8 offset closest to a point from the origin.
    #[allow(dead_code)]
    fn offset(&self, at: Point<Pixels>) -> usize {
        self.offset_and_row(at).0
    }
}

/// What a field's text was shaped from, and the lines shaped at each width it was laid out at: the layout and the
/// painting of each frame take them as they are while none of it changes.
/// What the looks of the Markdown come from: the buffer's version and the selection, none away from the field.
type LooksKey = (u64, Option<Range<usize>>);

#[derive(Default)]
struct Shapes {
    /// The text as of the buffer's version, copied once for each change rather than each time it is shaped.
    text: Option<(u64, SharedString)>,
    /// The Markdown of the text as of the buffer's version, parsed.
    tree: Option<(u64, Option<::markdown::mdast::Node>)>,
    /// How the Markdown looks for the version and the selection (none away from the field), none when nothing of
    /// it is drawn otherwise than typed.
    looks: Option<(LooksKey, Option<Rc<[Look]>>)>,
    from: Option<ShapedFrom>,
    /// By the width they are wrapped to: the layout may measure the field at another width than it is painted at.
    lines: Vec<(Option<Pixels>, Shaped)>,
}

#[derive(Clone, PartialEq)]
struct ShapedFrom {
    version: u64,
    /// What the runs differ by: the selection (none while nothing is selected) and the text being composed.
    selected: Range<usize>,
    marked: Option<Range<usize>>,
    /// The placeholder, while it is painted in place of the text.
    placeholder: Option<SharedString>,
    font: Font,
    font_size: Pixels,
    direction: LayoutDirection,
    /// How its Markdown looks, which the cursor moved may change.
    looks: Option<Rc<[Look]>>,
}

#[derive(Clone)]
struct Shaped {
    lines: Rc<[LayoutLine]>,
    /// The rows the lines take, wrapped.
    rows: usize,
    /// The widest line, unwrapped.
    width: Pixels,
}

impl Shaped {
    /// How tall the lines are drawn.
    fn height(&self, line_height: Pixels) -> Pixels {
        if self.lines.iter().any(|line| matches!(line, LayoutLine::Styled(_))) {
            return self
                .lines
                .iter()
                .map(|line| line.height(line_height))
                .sum::<Pixels>()
                .max(line_height);
        }
        line_height * self.rows.max(1) as f32
    }
}

impl EventEmitter<InputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// What a field says while it is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placeholder {
    /// These words.
    Words(SharedString),
    /// The text of this id, in the language the screens are in as the field is drawn: the app's fields are made once,
    /// and the language may change after.
    Text(&'static str),
}

impl<T: Into<SharedString>> From<T> for Placeholder {
    fn from(words: T) -> Self {
        Self::Words(words.into())
    }
}

impl Placeholder {
    fn words(&self) -> SharedString {
        match self {
            Self::Words(words) => words.clone(),
            Self::Text(id) => texts::text(id),
        }
    }
}

impl TextInput {
    /// A field; a `multiline` one keeps line breaks, put in with Shift+Enter.
    pub fn new(multiline: bool, text: &str, placeholder: impl Into<Placeholder>, cx: &mut Context<Self>) -> Self {
        let mut buffer = TextBuffer::new(multiline);
        buffer.set_text(text);
        Self {
            focus: cx.focus_handle(),
            buffer,
            placeholder: placeholder.into(),
            layout: None,
            shapes: RefCell::default(),
            last_paint: None,
            visual_line: None,
            selecting: false,
            selecting_from: None,
            scroll: ScrollHandle::new(),
            outer_scroll: None,
            follow_cursor: false,
            pressed: None,
            small_code: false,
            chat_name: false,
            palette_box: false,
            bare: false,
            search: false,
            address: false,
            comment: false,
            field: false,
            form: false,
            mono: false,
            font_mono: false,
            right_room: 0.,
            masked: false,
            prompt: false,
            editor_wrap: None,
            room: None,
            send_with_modifier: false,
            entered_with_modifier: false,
            max_height: None,
            enter_sends: false,
            read_only: false,
            question: false,
            on_gray: false,
            wrapped: false,
            pass_tab: false,
            intercept: false,
            markdown: false,
            focused: false,
            blur: None,
            kill_appends: false,
            touched: false,
            touch_menu: None,
        }
    }

    /// Where it was last drawn: the box of a field of several lines, the text of one of one line.
    #[cfg(any(test, feature = "test-support"))]
    pub fn bounds(&self) -> Option<Bounds<Pixels>> {
        if self.buffer.is_multiline() {
            return Some(self.scroll.bounds());
        }
        let text = self.last_paint.as_ref()?;
        Some(Bounds::new(text.origin, size(text.width, text.line_height)))
    }

    /// Whether a device used by touch has its keyboard up for the field.
    pub fn typed_in(&self, window: &Window) -> bool {
        touch::on() && self.touched && self.focus.is_focused(window)
    }

    /// Where it is typed in, drawn at `bounds`: in all of it, but on the cursor's line of a file's editor, which is as
    /// high as its text.
    fn typed_at(&self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        match &self.layout {
            Some(layout) if self.editor_wrap.is_some() => {
                let (at, _) = layout.position_with_row(self.buffer.cursor(), self.visual_line);
                Bounds::new(layout.origin + at, size(px(1.), layout.line_height))
            }
            _ => bounds,
        }
    }

    /// Whether a device used by touch has its keyboard up for the field while it has the focus.
    pub fn set_touched(&mut self, touched: bool) {
        self.touched = touched;
    }

    /// The message box of the session screen: no box of its own; Enter sends, Shift+Enter puts in a line break.
    pub fn prompt(mut self) -> Self {
        self.prompt = true;
        self.enter_sends = true;
        self.markdown = true;
        self
    }

    /// Whether the message box shows its Markdown formatted: not for a shell command (gasho-web's `shellMode`).
    pub fn set_markdown(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.prompt;
        if self.markdown != on {
            self.markdown = on;
            self.layout = None;
            cx.notify();
        }
    }

    /// Enter puts in a line break, and Ctrl+Enter (⌘+Enter) sends.
    pub fn send_with_modifier(mut self) -> Self {
        self.send_with_modifier = true;
        self
    }

    /// Whether Enter breaks the line in a field of lines, and Ctrl+Enter (⌘+Enter) sends; or Enter sends, and
    /// Shift+Enter breaks the line.
    pub fn set_send_with_modifier(&mut self, on: bool) {
        self.send_with_modifier = on;
    }

    /// Whether the Enter that sent last ([`InputEvent::Submit`]) was with ⌘ or Ctrl.
    pub fn sent_with_modifier(&self) -> bool {
        self.entered_with_modifier
    }

    pub fn set_max_height(&mut self, max: Pixels) {
        self.max_height = Some(max);
    }

    /// Typing and pasting make it no longer than `max` UTF-16 units from now on.
    pub fn set_max_len(&mut self, max: Option<usize>) {
        self.buffer.set_max_len(max);
    }

    /// [`Self::set_read_only`], and Tab passes it over.
    pub fn set_disabled(&mut self, on: bool) {
        if self.read_only != on {
            self.read_only = on;
            self.focus = self.focus.clone().tab_stop(!on);
        }
    }

    /// Whether the message box, or a comment's, sends only with Ctrl+Enter (⌘+Enter), Enter putting in a line break
    /// (「Ctrl+Enter で送信する」), rather than with Enter too (gasho-web's `enterToSend`).
    pub fn set_ctrl_enter_send(&mut self, on: bool) {
        if self.prompt || self.comment {
            self.send_with_modifier = on;
            self.enter_sends = !on;
        }
    }

    pub fn is_ctrl_enter_send(&self) -> bool {
        self.send_with_modifier && !self.enter_sends
    }

    pub fn question(mut self) -> Self {
        self.send_with_modifier = true;
        self.question = true;
        self.on_gray = true;
        self
    }

    /// For a field on a gray ground.
    pub fn on_gray(mut self) -> Self {
        self.on_gray = true;
        self
    }

    pub fn editor(text: &str, wrap: bool, cx: &mut Context<Self>) -> Self {
        let mut input = Self::new(true, "", "", cx);
        input.buffer = TextBuffer::file();
        input.buffer.set_text(text);
        input.buffer.move_to(0, false);
        input.editor_wrap = Some(wrap);
        input
    }

    /// The editor is in `scroll`, which scrolls to the cursor's line as the editor grows with its text.
    pub fn set_outer_scroll(&mut self, scroll: ScrollHandle) {
        self.outer_scroll = Some(scroll);
    }

    pub fn set_editor_wrap(&mut self, wrap: bool, cx: &mut Context<Self>) {
        self.editor_wrap = Some(wrap);
        self.layout = None;
        self.visual_line = None;
        if wrap {
            self.scroll.set_offset(point(px(0.), self.scroll.offset().y));
        }
        self.changed(cx);
    }

    /// What the field says while it is empty.
    pub fn set_placeholder(&mut self, placeholder: impl Into<Placeholder>, cx: &mut Context<Self>) {
        let placeholder = placeholder.into();
        if self.placeholder != placeholder {
            self.placeholder = placeholder;
            cx.notify();
        }
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn placeholder(&self) -> SharedString {
        self.placeholder.words()
    }

    /// Where its text was last painted, in what font and at what size.
    #[cfg(any(test, feature = "test-support"))]
    pub fn painted(&self) -> Option<(Point<Pixels>, &gpui::Font, Pixels)> {
        self.last_paint.as_ref().map(|p| (p.origin, &p.font, p.font_size))
    }

    /// Whether the keys of a list over the field go to the screen.
    pub fn set_intercept(&mut self, on: bool) {
        self.intercept = on;
    }

    /// Whether nothing can be typed in it: it takes no focus, keys nor text then, and the pointer over it is the
    /// arrow.
    pub fn set_read_only(&mut self, on: bool) {
        self.read_only = on;
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Drawn without a box of its own.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// The field of gasho-web's search box, drawn bare in it: `text-sm`, with a `text-muted-foreground` placeholder.
    pub fn search(mut self) -> Self {
        self.bare = true;
        self.search = true;
        self
    }

    /// The address of the IntegratedBrowser, drawn bare in its box: 13px, 20 a line.
    #[cfg(feature = "canary")]
    pub fn address(mut self) -> Self {
        self.bare = true;
        self.address = true;
        self
    }

    /// A comment on a page of the IntegratedBrowser, drawn bare in its bubble: 14px, 20 a line, and scrolled in the 52px
    /// it has there.
    #[cfg(feature = "canary")]
    pub fn comment(mut self) -> Self {
        self.bare = true;
        self.comment = true;
        self
    }

    /// The field of gasho-web's settings (`FIELD`): `rounded-lg border border-border bg-background px-2.5 py-1.5 text-sm
    /// focus:border-border-hover`.
    pub fn field(mut self) -> Self {
        self.field = true;
        self
    }

    /// The `INPUT` of gasho-web's dialogs that add an account (`rounded-lg border border-border bg-background px-3 py-2
    /// text-sm focus:border-border-hover`).
    pub fn form(mut self) -> Self {
        self.form = true;
        self
    }

    /// In monospace, `text-xs` (`font-mono text-xs`).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// In monospace at the size it has (`font-mono`).
    pub fn font_mono(mut self) -> Self {
        self.font_mono = true;
        self
    }

    /// `room` px kept at its right, under a button laid over it.
    pub fn right_room(mut self, room: f32) -> Self {
        self.right_room = room;
        self
    }

    /// Whether its text is drawn as dots, and kept from the clipboard (`type="password"`, or `"text"` once shown).
    pub fn set_masked(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.masked != on {
            self.masked = on;
            *self.shapes.get_mut() = Shapes::default();
            self.layout = None;
            cx.notify();
        }
    }

    /// Typing and pasting make it no longer than `max` UTF-16 units (an input's `maxLength`).
    pub fn max_len(mut self, max: usize) -> Self {
        self.buffer.set_max_len(Some(max));
        self
    }

    /// A field Tab comes to among the other controls of the window that it reaches (gpui's tab stops), as a browser's
    /// does: Tab in it still goes on as [`InputEvent::Tab`] says.
    pub fn tab_stop(mut self) -> Self {
        self.focus = self.focus.clone().tab_stop(true);
        self
    }

    /// [`Self::tab_stop`] whose Tab is left to the window, which takes it as it takes it from the screen's other
    /// controls, instead of saying it as [`InputEvent::Tab`].
    pub fn pass_tab(mut self) -> Self {
        self.pass_tab = true;
        self.tab_stop()
    }

    /// A field of one line that grows with its text, for all of it to show, instead of sending it sideways.
    pub fn wrapped(mut self) -> Self {
        self.wrapped = true;
        self
    }

    /// At most `max` characters typed or pasted in (HTML's `maxLength`).
    pub fn max_chars(mut self, max: usize) -> Self {
        self.buffer.set_max_chars(max);
        self
    }

    /// A small field of a code (`h-7 rounded-md px-2 font-mono text-xs`): the one a login asks for.
    pub fn small_code(mut self) -> Self {
        self.small_code = true;
        self
    }

    /// The field of a chat's name, as gasho-web's Just Chat's `INPUT` with `maxLength={200}`: `h-7 rounded-md border
    /// border-border px-2 text-sm focus-visible:ring-2 focus-visible:ring-ring/50`.
    pub fn chat_name(mut self) -> Self {
        self.chat_name = true;
        self.max_len(200)
    }

    /// The box of the clone palette, drawn bare in it: `font-mono text-[15px]`, with a `placeholder:font-sans
    /// placeholder:text-muted-foreground` placeholder. Tab goes round it and the ×s before it.
    pub fn palette_box(mut self) -> Self {
        self.bare = true;
        self.palette_box = true;
        self.tab_stop()
    }

    /// Puts the cursor where the mouse pressed, `at`, once the text is painted: the field comes in the place of what was
    /// pressed.
    pub fn press_once_drawn(&mut self, at: Point<Pixels>) {
        self.pressed = Some(at);
    }

    /// Selects the whole text, as a field does once its dialog opens with it (`input.select()`).
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.buffer.select_all();
        self.changed(cx);
    }

    pub fn text(&self) -> &str {
        self.buffer.text()
    }

    /// The same as before while [`Self::text`] is the same.
    pub fn version(&self) -> u64 {
        self.buffer.version()
    }

    /// The selection, as byte offsets in [`Self::text`]: empty at the cursor when nothing is selected.
    pub fn selected_range(&self) -> Range<usize> {
        self.buffer.selected_range()
    }

    /// Whether the IME is converting text not committed yet: none of it is to be sent.
    pub fn is_composing(&self) -> bool {
        self.buffer.is_composing()
    }

    /// Where what the IME is converting starts, as a byte offset in [`Self::text`].
    pub fn composing_from(&self) -> Option<usize> {
        self.buffer.marked_range().map(|range| range.start)
    }

    /// Where the cursor is, as a byte offset in [`Self::text`].
    pub fn cursor(&self) -> usize {
        self.buffer.cursor()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.buffer.set_text(text);
        self.layout = None;
        self.visual_line = None;
        self.changed(cx);
    }

    pub fn set_text_at(&mut self, text: &str, cursor: usize, cx: &mut Context<Self>) {
        self.buffer.set_text_at(text, cursor);
        self.layout = None;
        self.visual_line = None;
        self.changed(cx);
    }

    fn shape_window_lines(
        window: &mut Window,
        text: SharedString,
        font_size: Pixels,
        runs: &[TextRun],
        wrap_width: Option<Pixels>,
    ) -> Vec<LayoutLine> {
        window
            .text_system()
            .shape_text(text, font_size, runs, wrap_width, None)
            .map(|lines| lines.into_iter().map(|l| LayoutLine::Painted(Box::new(l))).collect())
            .unwrap_or_default()
    }

    fn ensure_layout_with(
        &mut self,
        shape: impl FnMut(SharedString, Pixels, &[TextRun], Option<Pixels>) -> Vec<LayoutLine>,
    ) {
        if self.layout.is_some() {
            return;
        }
        let Some(metrics) = self.last_paint.clone() else {
            return;
        };
        let wrap = self.wraps();
        if wrap && metrics.width <= px(0.) {
            return;
        }
        let shaped = self.shaped_with(
            metrics.font,
            metrics.font_size,
            wrap.then_some(metrics.width),
            metrics.flow.direction,
            shape,
        );
        self.layout = Some(Layout {
            lines: shaped.lines,
            flow: metrics.flow,
            origin: metrics.origin - point(metrics.across, px(0.)),
            line_height: metrics.line_height,
            placeholder: self.buffer.text().is_empty(),
        });
    }

    /// Whether its lines are wrapped to its width: not in a field of one line, but for one that is [`Self::wrapped`],
    /// nor in a file's editor that does not.
    fn wraps(&self) -> bool {
        self.editor_wrap.unwrap_or(self.wrapped || self.buffer.is_multiline())
    }

    /// Whether it is a field of one line whose text, laid out as `layout`, is longer than its `room`.
    fn goes_sideways(&self, layout: &Layout, room: Pixels) -> bool {
        !self.wraps() && self.editor_wrap.is_none() && layout.width() + CURSOR > room
    }

    /// How far its text, laid out as `layout`, goes sideways in the field's `room` from where it was last painted
    /// ([`sent_across`]): as it is painted, and as the IME is told of it before that.
    fn across(&self, layout: &Layout, room: Pixels, focused: bool) -> Pixels {
        // From its start away from the field, as in a browser, and while the place pressed is yet to be found in it.
        if !focused || self.pressed.is_some() || !self.goes_sideways(layout, room) {
            return px(0.);
        }
        let width = layout.width();
        let was = self.last_paint.as_ref().map_or(px(0.), |metrics| metrics.across);
        // What is being written shows too where there is room: its other end is past the cursor where it reads the
        // other way than the text, as a word of English at the end of Arabic does.
        let written = layout.position(self.being_written().start).x;
        let was = sent_across(was, written, width, room);
        let cursor = layout.position_with_row(self.buffer.cursor(), self.visual_line).0;
        sent_across(was, cursor.x, width, room)
    }

    /// `bounds` of a part of the text of a field of one line, for the IME to show its candidates by: where they will
    /// be painted, which may not be where [`Self::layout`] has them yet, and what is seen of them in the field. A part
    /// out of view is at the end of the field it is past.
    fn seen_by_ime(&self, bounds: Bounds<Pixels>, focused: bool) -> Bounds<Pixels> {
        let (Some(layout), Some(metrics)) = (&self.layout, &self.last_paint) else {
            return bounds;
        };
        if self.wraps() || self.editor_wrap.is_some() {
            return bounds;
        }
        let sent = self.across(layout, metrics.width, focused) - metrics.across;
        let (start, end) = (metrics.origin.x, metrics.origin.x + metrics.width);
        let left = (bounds.left() - sent).min(end - px(2.)).max(start);
        let right = (bounds.right() - sent).min(end).max(left + px(2.));
        Bounds::from_corners(point(left, bounds.top()), point(right, bounds.bottom()))
    }

    /// What is being written at the cursor: the text being composed, or the word at the text's end.
    fn being_written(&self) -> Range<usize> {
        let cursor = self.buffer.cursor();
        match self.buffer.marked_range() {
            Some(marked) => marked,
            None if cursor == self.buffer.text().len() => self.buffer.word_at(cursor),
            None => cursor..cursor,
        }
    }

    /// The text shaped as it is painted, wrapped to `wrap_width`: shaped again by `shape` only once the text, the
    /// selection, the text being composed or the font has changed since.
    fn shaped_with(
        &self,
        font: Font,
        font_size: Pixels,
        wrap_width: Option<Pixels>,
        direction: LayoutDirection,
        mut shape: impl FnMut(SharedString, Pixels, &[TextRun], Option<Pixels>) -> Vec<LayoutLine>,
    ) -> Shaped {
        let selected = self.buffer.selected_range();
        let mut shapes = self.shapes.borrow_mut();
        let looks = self.markdown_looks(&mut shapes);
        let from = ShapedFrom {
            version: self.buffer.version(),
            selected: if selected.is_empty() { 0..0 } else { selected },
            marked: self.buffer.marked_range(),
            placeholder: self.buffer.text().is_empty().then(|| self.placeholder.words()),
            font,
            font_size,
            direction,
            looks,
        };
        if shapes.from.as_ref() != Some(&from) {
            shapes.lines.clear();
        } else if let Some((_, shaped)) = shapes.lines.iter().find(|(width, _)| *width == wrap_width) {
            return shaped.clone();
        }
        let lines = match &from.looks {
            Some(looks) => self.shape_markdown(looks, &from.font, font_size, wrap_width, direction, &mut shape),
            None => {
                let (text, runs, _) = self.runs_with_font(&mut shapes, &from.font);
                shape(text, font_size, &runs, wrap_width)
            }
        };
        let shaped = Shaped {
            rows: lines.iter().map(LayoutLine::row_count).sum(),
            width: lines.iter().map(LayoutLine::width).max().unwrap_or_default(),
            lines: lines.into(),
        };
        if shapes.lines.len() == 2 {
            shapes.lines.remove(0);
        }
        shapes.lines.push((wrap_width, shaped.clone()));
        shapes.from = Some(from);
        shaped
    }

    /// How the message box's Markdown looks now, or none while it is drawn as typed (gasho-web's `previewLooks`):
    /// parsed once for each change of the text, and looked at again as the cursor moves or the focus goes.
    fn markdown_looks(&self, shapes: &mut Shapes) -> Option<Rc<[Look]>> {
        let text = self.buffer.text();
        if !self.markdown || text.is_empty() {
            return None;
        }
        let version = self.buffer.version();
        let selection = self.focused.then(|| self.buffer.selected_range());
        let key = (version, selection.clone());
        if let Some((known, looks)) = &shapes.looks
            && *known == key
        {
            return looks.clone();
        }
        if shapes.tree.as_ref().is_none_or(|(known, _)| *known != version) {
            shapes.tree = Some((version, md_looks::parse(text)));
        }
        let looks = shapes
            .tree
            .as_ref()
            .and_then(|(_, tree)| tree.as_ref())
            .map(|tree| md_looks::looks(tree, text, selection.as_ref().map(std::slice::from_ref)))
            .filter(|looks| !looks.is_empty())
            .map(Rc::from);
        shapes.looks = Some((key, looks.clone()));
        looks
    }

    /// The lines of the message box with its Markdown formatted: each shaped on its own, in its line's size and room.
    fn shape_markdown(
        &self,
        looks: &[Look],
        font: &Font,
        font_size: Pixels,
        wrap_width: Option<Pixels>,
        direction: LayoutDirection,
        shape: &mut impl FnMut(SharedString, Pixels, &[TextRun], Option<Pixels>) -> Vec<LayoutLine>,
    ) -> Vec<LayoutLine> {
        let text = self.buffer.text();
        let selected = self.buffer.selected_range();
        let marked = self.buffer.marked_range();
        let mut lines = Vec::new();
        let mut start = 0;
        for line in md_input::display_lines(text, looks) {
            let end = start + line.len;
            let (left, right, top, bottom) = line_room(&line.style);
            let size = line_font_size(&line.style, font_size);
            let runs = line_runs(&line, font, start, &selected, marked.as_ref());
            let wrap = wrap_width.map(|width| (width - left - right).max(px(1.)));
            let Some(inner) = shape(line.shown.clone().into(), size, &runs, wrap).into_iter().next() else {
                return Vec::new();
            };
            let turned = line.style.code_block && direction == LayoutDirection::RightToLeft;
            lines.push(LayoutLine::Styled(Box::new(StyledLine {
                inner,
                line,
                turned: wrap.filter(|_| turned),
                left,
                right,
                top,
                bottom,
                font_size: size,
            })));
            start = end + 1;
        }
        lines
    }

    fn shaped(
        &self,
        window: &mut Window,
        font: Font,
        font_size: Pixels,
        wrap_width: Option<Pixels>,
        direction: LayoutDirection,
    ) -> Shaped {
        self.shaped_with(
            font,
            font_size,
            wrap_width,
            direction,
            |text, font_size, runs, wrap_width| Self::shape_window_lines(window, text, font_size, runs, wrap_width),
        )
    }

    /// Whether its text is drawn from left to right on screens read from right to left too, as a browser's `dir="ltr"`
    /// for code and `dir="auto"` for the rest: what is in it, or its placeholder, starts with a letter read so.
    fn stays_left_to_right(&self) -> bool {
        let code = self.mono || self.font_mono || self.small_code || self.palette_box || self.masked;
        let text = self.buffer.text();
        let read = if text.is_empty() {
            LayoutDirection::of_text(&self.placeholder.words())
        } else if code {
            None
        } else {
            LayoutDirection::of_text(text)
        };
        read.map_or(code, |direction| direction == LayoutDirection::LeftToRight)
    }

    fn ensure_layout(&mut self, window: &mut Window) {
        self.ensure_layout_with(|text, font_size, runs, wrap_width| {
            Self::shape_window_lines(window, text, font_size, runs, wrap_width)
        });
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mac = cfg!(target_os = "macos");
        // Pressed again as the arrow, Ctrl+N and Ctrl+P do what it does in the field and around it: a list's choice,
        // the prompts sent.
        if let Some(arrow) = self.arrow_for(&event.keystroke, mac) {
            cx.stop_propagation();
            window.defer(cx, move |window, cx| {
                window.dispatch_keystroke(arrow, cx);
            });
            return;
        }
        self.key_down_with(event, mac, cx, |text, font_size, runs, wrap_width| {
            Self::shape_window_lines(window, text, font_size, runs, wrap_width)
        });
    }

    /// The arrow to press in place of `keystroke` ([`arrow_of`]) on macOS: none while the IME is composing, which
    /// takes the key.
    fn arrow_for(&self, keystroke: &Keystroke, mac: bool) -> Option<Keystroke> {
        arrow_of(keystroke).filter(|_| mac && !self.buffer.is_composing())
    }

    #[cfg(all(test, target_os = "linux"))]
    fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        self.key_down_with(event, false, cx, |_, _, _, _| Vec::new());
    }

    /// A key pressed as on macOS.
    #[cfg(all(test, target_os = "linux"))]
    fn mac_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        self.key_down_with(event, true, cx, |_, _, _, _| Vec::new());
    }

    /// `mac`: the keys are macOS's.
    fn key_down_with(
        &mut self,
        event: &KeyDownEvent,
        mac: bool,
        cx: &mut Context<Self>,
        shape: impl FnMut(SharedString, Pixels, &[TextRun], Option<Pixels>) -> Vec<LayoutLine>,
    ) {
        if self.read_only {
            return;
        }
        self.ensure_layout_with(shape);
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let shift = modifiers.shift;
        // An iPhone's keyboard has both ⌘ and Ctrl.
        let secondary = if mac {
            modifiers.platform
        } else {
            modifiers.control || (touch::on() && modifiers.platform)
        };
        if keystroke.key == "enter" {
            self.entered_with_modifier = secondary;
        }
        let plain = !modifiers.modified();
        let plain_or_shift = !(Modifiers {
            shift: false,
            ..modifiers
        })
        .modified();
        let editor = self.editor_wrap.is_some();
        // By word: Ctrl, or ⌥ on macOS, where ⌘ goes to the line's end (CodeMirror's `standardKeymap`).
        let word = if mac { modifiers.alt } else { modifiers.control };
        let line_edge = mac && modifiers.platform;
        let text_edge = line_edge && !modifiers.alt && !modifiers.control;
        // macOS's Emacs keys, as NSTextView's (AppKit's `StandardKeyBinding.dict`): Ctrl with a letter, and Shift with
        // those that move. Ctrl+N and Ctrl+P are pressed as ↓ and ↑ ([`Self::arrow_for`]).
        let emacs = mac
            && modifiers.control
            && !modifiers.alt
            && !modifiers.platform
            && !modifiers.function
            && matches!(
                keystroke.key.as_str(),
                "a" | "b" | "d" | "e" | "f" | "h" | "k" | "o" | "t" | "y"
            );
        let kill_appends = self.kill_appends;
        let at_first_line = self.layout.as_ref().map_or_else(
            || self.buffer.is_on_first_line(),
            |l| l.is_on_first_visual_line(self.buffer.cursor(), self.visual_line),
        );
        let at_last_line = self.layout.as_ref().map_or_else(
            || self.buffer.is_on_last_line(),
            |l| l.is_on_last_visual_line(self.buffer.cursor(), self.visual_line),
        );
        let nav = match keystroke.key.as_str() {
            _ if !self.intercept || self.buffer.is_composing() => None,
            "up" if plain => Some(Nav::Up),
            "down" if plain => Some(Nav::Down),
            "tab" if plain => Some(Nav::Tab),
            "enter" if plain => Some(Nav::Enter),
            "escape" if plain => Some(Nav::Close),
            _ => None,
        };
        if let Some(nav) = nav {
            cx.emit(InputEvent::Nav(nav));
            cx.stop_propagation();
            return;
        }
        let cursor_before = self.buffer.cursor();
        let selection_before = self.buffer.selected_range();
        let version_before = self.buffer.version();
        let mut keep_visual_line = false;
        match keystroke.key.as_str() {
            // The window's back and forward: a browser's field leaves them to it.
            _ if left_to_window(keystroke, cx) => return,
            _ if emacs && self.buffer.is_composing() => return,
            "a" if emacs => self.buffer.move_to_paragraph_start(shift),
            "e" if emacs => self.buffer.move_to_paragraph_end(shift),
            "b" if emacs => self.buffer.move_left(shift),
            "f" if emacs => self.buffer.move_right(shift),
            "d" if emacs && !shift => self.buffer.delete(),
            "h" if emacs && !shift => self.buffer.backspace(),
            "k" if emacs && !shift => self.kill(kill_appends, cx),
            "y" if emacs && !shift => self.yank(cx),
            "t" if emacs && !shift => self.buffer.transpose(),
            "o" if emacs && !shift && self.buffer.is_multiline() => self.buffer.open_line(),
            // The IME's own, if it did not take it: it would send what is still being converted.
            "enter" if self.buffer.is_composing() => {}
            // Holding the key that confirmed a conversion must not submit the answer.
            "enter" if self.question && secondary && event.is_held => {}
            "enter" if editor && !secondary => self.buffer.insert("\n"),
            "enter" if self.enter_sends && (secondary || !shift && !modifiers.alt) => cx.emit(InputEvent::Submit),
            "enter" if self.enter_sends && self.buffer.is_multiline() => self.buffer.insert("\n"),
            "enter" if shift && self.buffer.is_multiline() => self.buffer.insert("\n"),
            "enter" if self.send_with_modifier && secondary => cx.emit(InputEvent::Submit),
            "enter" if self.send_with_modifier && self.buffer.is_multiline() => self.buffer.insert("\n"),
            "enter" => cx.emit(InputEvent::Submit),
            "tab" if editor && plain => self.buffer.insert("\t"),
            "tab" if self.question || self.pass_tab => return,
            "tab" => cx.emit(InputEvent::Tab { back: shift }),
            "escape" if editor => {
                cx.stop_propagation();
                return;
            }
            key @ ("left" | "right") if line_edge => {
                keep_visual_line = self.move_to_row_edge(self.is_onward(key), shift);
            }
            key @ ("left" | "right") if word && self.is_onward(key) => self.buffer.move_word_right(shift),
            "left" | "right" if word => self.buffer.move_word_left(shift),
            key @ ("left" | "right") => keep_visual_line = self.move_beside(key, shift),
            "up" | "down" | "pageup" | "pagedown" if self.buffer.is_composing() => return,
            "up" if text_edge => self.buffer.move_to(0, shift),
            "down" if text_edge => self.buffer.move_to(self.buffer.text().len(), shift),
            "pageup" | "pagedown" if (editor || self.prompt || self.question) && plain_or_shift => {
                keep_visual_line = self.move_by_page(keystroke.key == "pagedown", shift);
            }
            // gasho-web's: ↑ recalls only from the very start of the text, ↓ only from its very end. On the first (last)
            // line, they first go to the start (end), as CodeMirror's.
            "up" if self.prompt && plain && self.buffer.selected_range().is_empty() && self.buffer.cursor() == 0 => {
                cx.emit(InputEvent::History(HistoryNav::Up));
                cx.stop_propagation();
                return;
            }
            "down"
                if self.prompt
                    && plain
                    && self.buffer.selected_range().is_empty()
                    && self.buffer.cursor() == self.buffer.text().len() =>
            {
                cx.emit(InputEvent::History(HistoryNav::Down));
                cx.stop_propagation();
                return;
            }
            "up" if self.prompt && plain_or_shift && at_first_line => self.buffer.move_to(0, shift),
            "down" if self.prompt && plain_or_shift && at_last_line => {
                let end = self.buffer.text().len();
                self.buffer.move_to(end, shift);
            }
            "up" | "down" if (editor || self.prompt || self.question) && plain_or_shift => {
                if let Some(layout) = &self.layout {
                    let (at, row) = layout.position_with_row(self.buffer.cursor(), self.visual_line);
                    let total = layout.total_visual_lines();
                    let target_row = if keystroke.key == "up" {
                        row.saturating_sub(1)
                    } else {
                        (row + 1).min(total.saturating_sub(1))
                    };
                    let (offset, landed_row) = layout.offset_on_visual_row(at.x, target_row);
                    self.buffer.move_to(offset, shift);
                    self.visual_line = Some(landed_row);
                    keep_visual_line = true;
                } else if keystroke.key == "up" {
                    let before = &self.buffer.text()[..self.buffer.cursor()];
                    if let Some(nl) = before.rfind('\n') {
                        self.buffer.move_to(nl, shift);
                    }
                } else {
                    let cur = self.buffer.cursor();
                    let after = &self.buffer.text()[cur..];
                    if let Some(rel) = after.find('\n') {
                        self.buffer.move_to(cur + rel + 1, shift);
                    }
                }
            }
            "home" if secondary => self.buffer.move_to(0, shift),
            "end" if secondary => self.buffer.move_to(self.buffer.text().len(), shift),
            "home" => keep_visual_line = self.move_to_row_edge(false, shift),
            "end" => keep_visual_line = self.move_to_row_edge(true, shift),
            "backspace" if word => self.buffer.delete_word_backward(),
            "delete" if word => self.buffer.delete_word_forward(),
            "backspace" if line_edge => self.delete_to_row_edge(false),
            "delete" if line_edge => self.delete_to_row_edge(true),
            "backspace" => self.buffer.backspace(),
            "delete" => self.buffer.delete(),
            // CodeMirror's `historyKeymap`: Ctrl+Z, and Ctrl+Shift+Z or Ctrl+Y (⌘+Shift+Z on macOS).
            "z" if secondary && shift => {
                self.buffer.redo();
            }
            "z" if secondary => {
                self.buffer.undo();
            }
            "y" if secondary && !mac => {
                self.buffer.redo();
            }
            "a" if secondary => self.buffer.select_all(),
            // A password's text is not copied, as a browser keeps it.
            "c" | "x" if secondary && self.masked => {}
            "c" if secondary => {
                if let Some(text) = self.buffer.selected_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                }
            }
            "x" if secondary => {
                if let Some(text) = self.buffer.cut() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "v" if secondary => {
                if let Some(item) = cx.read_from_clipboard() {
                    let paths = if self.prompt { pasted_paths(&item) } else { Vec::new() };
                    if !paths.is_empty() {
                        cx.emit(InputEvent::PastePaths(RefCell::new(paths)));
                        cx.stop_propagation();
                        return;
                    }
                    if self.prompt && pastes_images(&item) {
                        cx.emit(InputEvent::PasteImages(RefCell::new(clipboard_images(item))));
                        cx.stop_propagation();
                        return;
                    }
                    if let Some(text) = item.text() {
                        self.buffer.paste(&text);
                    }
                }
            }
            // A character typed: the platform gives it to the IME, or to `replace_text_in_range`.
            _ => return,
        }
        let edited = self.buffer.version() != version_before;
        if !keep_visual_line
            && (edited || self.buffer.cursor() != cursor_before || self.buffer.selected_range() != selection_before)
        {
            self.visual_line = None;
        }
        if edited {
            self.layout = None;
            self.edited(cx);
        }
        cx.stop_propagation();
        self.changed(cx);
        self.kill_appends = match keystroke.key.as_str() {
            "k" if emacs => true,
            "d" | "h" if emacs => kill_appends,
            "backspace" | "delete" => kill_appends,
            _ => false,
        };
    }

    /// Ctrl+K on macOS: deletes to the end of the line, keeping what it deleted for Ctrl+Y, after what the Ctrl+K
    /// before it kept with `appends`. A password's text is not kept, as it is not copied.
    fn kill(&mut self, appends: bool, cx: &mut Context<Self>) {
        let Some(deleted) = self.buffer.delete_to_paragraph_end() else {
            return;
        };
        if self.masked {
            return;
        }
        let killed = &mut cx.default_global::<Killed>().0;
        if !appends {
            killed.clear();
        }
        killed.push_str(&deleted);
    }

    /// Ctrl+Y on macOS: puts what Ctrl+K kept in place of the selection (NSTextView's `yank:`).
    fn yank(&mut self, cx: &mut Context<Self>) {
        if let Some(Killed(text)) = cx.try_global::<Killed>() {
            self.buffer.paste(text);
        }
    }

    /// Whether `key`, ← or →, goes on in the text on the cursor's line: → does in one read from left to right, ← in the
    /// others, which the first letter of the line tells, or else the side the field is drawn from.
    fn is_onward(&self, key: &str) -> bool {
        let Some(layout) = self.layout.as_ref().filter(|layout| !layout.placeholder) else {
            return key == "right";
        };
        let (_, row) = layout.position_with_row(self.buffer.cursor(), self.visual_line);
        let turned = match layout.line_of_row(row) {
            Some((LayoutLine::Styled(line), ..)) => line.turned.is_some(),
            _ => false,
        };
        let (start, end) = self.line_at_cursor();
        let read = if turned {
            LayoutDirection::LeftToRight
        } else {
            LayoutDirection::of_text(&self.buffer.text()[start..end]).unwrap_or(layout.flow.direction)
        };
        (key == "right") == (read == LayoutDirection::LeftToRight)
    }

    /// ← and →: to the character that shows on that side, or from a selection, without `extend`, to its end on that
    /// side. Whether the cursor's row is kept, as [`Self::move_to_row_edge`]'s.
    fn move_beside(&mut self, key: &str, extend: bool) -> bool {
        let right = key == "right";
        let cursor = self.buffer.cursor();
        let turned = self
            .layout
            .as_ref()
            .filter(|layout| !layout.placeholder)
            .and_then(|layout| {
                let (_, row) = layout.position_with_row(cursor, self.visual_line);
                let (line, ..) = layout.line_of_row(row)?;
                (!line.is_left_to_right(layout.flow.direction)).then_some((layout, row))
            });
        let Some((layout, row)) = turned else {
            if right {
                self.buffer.move_right(extend);
            } else {
                self.buffer.move_left(extend);
            }
            return false;
        };
        let onward = self.is_onward(key);
        let selected = self.buffer.selected_range();
        if !extend && !selected.is_empty() {
            let (start, end) = (layout.position(selected.start), layout.position(selected.end));
            let toward_end = if start.y == end.y && start.x != end.x {
                right == ((end.x > start.x) == (layout.flow.direction == LayoutDirection::LeftToRight))
            } else {
                onward
            };
            let to = if toward_end { selected.end } else { selected.start };
            self.buffer.move_to(to, false);
            return false;
        }
        let (to, row) = if let Some(to) = layout.beside(self.buffer.text(), cursor, row, right) {
            (to, row)
        } else {
            // Past that end of the row: to the row under it, or to the one over it.
            let next = if onward { Some(row + 1) } else { row.checked_sub(1) };
            let Some((row, range)) = next.and_then(|row| Some((row, layout.row_range(row)?))) else {
                return self.visual_line.is_some();
            };
            (if onward { range.start } else { range.end }, row)
        };
        self.buffer.move_to(to, extend);
        self.visual_line = Some(row);
        true
    }

    /// Where the line the cursor is on starts and ends.
    fn line_at_cursor(&self) -> (usize, usize) {
        let cursor = self.buffer.cursor();
        let text = self.buffer.text();
        let start = text[..cursor].rfind('\n').map_or(0, |at| at + 1);
        let end = text[cursor..].find('\n').map_or(text.len(), |at| cursor + at);
        (start, end)
    }

    /// The row the cursor is on as wrapped, and where it starts and ends: its line's before the text is drawn.
    fn row_at_cursor(&self) -> (usize, usize, usize) {
        let (line_start, line_end) = self.line_at_cursor();
        let row = self.layout.as_ref().filter(|l| !l.placeholder).map(|layout| {
            let (_, row) = layout.position_with_row(self.buffer.cursor(), self.visual_line);
            let range = layout.row_range(row).unwrap_or(line_start..line_end);
            (
                row,
                range.start.clamp(line_start, line_end),
                range.end.clamp(line_start, line_end),
            )
        });
        row.unwrap_or((0, line_start, line_end))
    }

    /// ⌘+Backspace and ⌘+Delete on macOS: deletes the selection, or to the start or the end of the row the cursor is on
    /// as wrapped, or there as Backspace and Delete do (CodeMirror's `deleteLineBoundaryBackward`/`Forward`).
    fn delete_to_row_edge(&mut self, end: bool) {
        let cursor = self.buffer.cursor();
        let (_, start, row_end) = self.row_at_cursor();
        if end && row_end > cursor {
            self.buffer.delete_to(row_end);
        } else if end {
            self.buffer.delete();
        } else if start < cursor {
            self.buffer.delete_to(start);
        } else {
            self.buffer.backspace();
        }
    }

    /// PageUp and PageDown: as far as the field shows, or to the start or the end of a text shorter than that from the
    /// cursor; from a selection, without `extend`, to its start or end (CodeMirror's `cursorPageUp`/`Down`). The field
    /// scrolls as far, so that the cursor stays where it is in it. Whether the cursor's row is kept, as
    /// [`Self::move_to_row_edge`]'s.
    fn move_by_page(&mut self, down: bool, extend: bool) -> bool {
        let selected = self.buffer.selected_range();
        if !extend && !selected.is_empty() {
            self.buffer
                .move_to(if down { selected.end } else { selected.start }, false);
            return false;
        }
        let scroll = self.outer_scroll.as_ref().unwrap_or(&self.scroll);
        let furthest = scroll.max_offset().y;
        let to = self.layout.as_ref().filter(|_| furthest > px(0.)).and_then(|layout| {
            let (from, _) = layout.position_with_row(self.buffer.cursor(), self.visual_line);
            // CodeMirror's `pageInfo`: 5px less than what shows.
            let page = (scroll.bounds().size.height - px(5.)).max(layout.line_height);
            let y = if down {
                from.y + layout.line_height + page
            } else {
                from.y - page
            };
            let height: Pixels = layout.lines.iter().map(|line| layout.height(line)).sum();
            if y < px(0.) || y > height {
                return None;
            }
            let (offset, row) = layout.offset_and_row(point(from.x, y));
            let (to, _) = layout.position_with_row(offset, Some(row));
            Some((offset, row, to.y - from.y))
        });
        let Some((offset, row, moved)) = to else {
            let edge = if down { self.buffer.text().len() } else { 0 };
            self.buffer.move_to(edge, extend);
            return false;
        };
        let mut at = scroll.offset();
        at.y = (at.y - moved).clamp(-furthest, px(0.));
        scroll.set_offset(at);
        self.buffer.move_to(offset, extend);
        self.visual_line = Some(row);
        true
    }

    /// Home and End: to the start or the end of the row the cursor is on as wrapped (CodeMirror's
    /// `cursorLineBoundaryBackward`/`Forward`), Home to after a line's indent first. Whether the cursor's row is kept
    /// for where it is drawn: the end of a row is where the next one starts.
    fn move_to_row_edge(&mut self, end: bool, extend: bool) -> bool {
        let cursor = self.buffer.cursor();
        let text = self.buffer.text();
        let (line_start, line_end) = self.line_at_cursor();
        let (row, start, row_end) = self.row_at_cursor();
        if end {
            self.buffer.move_to(row_end, extend);
            self.visual_line = self.layout.is_some().then_some(row);
            return self.visual_line.is_some();
        }
        let indent = text[line_start..line_end].len() - text[line_start..line_end].trim_start().len();
        let target = if start == line_start && indent > 0 && cursor != line_start + indent {
            line_start + indent
        } else {
            start
        };
        self.buffer.move_to(target, extend);
        self.visual_line = (self.layout.is_some() && target == start).then_some(row);
        self.visual_line.is_some()
    }

    /// Writes the whole text, the cursor at `cursor`, as an edit Ctrl+Z takes back: an emoji put in place of its name.
    pub fn edit_text_at(&mut self, text: &str, cursor: usize, cx: &mut Context<Self>) {
        let before = self.buffer.version();
        self.buffer.edit_text_at(text, cursor);
        self.layout = None;
        self.visual_line = None;
        if self.buffer.version() != before {
            self.edited(cx);
        }
        self.changed(cx);
    }

    pub fn room(&self) -> Option<Pixels> {
        self.room
    }

    /// There is `room` for the message now: less than there was, the cursor's line is kept in view.
    pub fn set_room(&mut self, room: Pixels, cx: &mut Context<Self>) {
        self.follow_cursor |= self.room.is_none_or(|was| room < was);
        self.room = Some(room);
        cx.notify();
    }

    /// The person changed what is in the field.
    fn edited(&self, cx: &mut Context<Self>) {
        focus_ring::acted(cx);
        cx.emit(InputEvent::Edited);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.kill_appends = false;
        let shapes = self.shapes.get_mut();
        if shapes
            .text
            .as_ref()
            .is_some_and(|(version, _)| *version != self.buffer.version())
        {
            shapes.text = None;
            shapes.lines.clear();
        }
        self.follow_cursor = true;
        cx.notify();
    }

    /// Scrolls the field so that the line whose top is at `top`, as painted now, is in view, painting it again.
    fn scroll_to(&self, at: Point<Pixels>, line_height: Pixels, window: &mut Window) {
        if let Some(outer) = self.outer_scroll.as_ref().filter(|_| self.editor_wrap.is_some()) {
            // The editor is as high as its text: what it is in scrolls the line into view.
            let mut offset = outer.offset();
            let before = offset.y;
            offset.y = follow(offset.y, at.y, line_height, outer.bounds(), -outer.max_offset().y);
            if offset.y != before {
                outer.set_offset(offset);
                window.on_next_frame(|window, _| window.refresh());
            }
        }
        let view = self.scroll.bounds();
        let mut offset = self.scroll.offset();
        let before = offset;
        if self.outer_scroll.is_none() || self.editor_wrap.is_none() {
            offset.y = follow(offset.y, at.y, line_height, view, -self.scroll.max_offset().y);
        }
        if self.editor_wrap == Some(false) {
            if at.x + px(8.) > view.right() {
                offset.x -= at.x + px(8.) - view.right();
            } else if at.x < view.left() {
                offset.x += view.left() - at.x + px(8.);
            }
            offset.x = offset.x.clamp(-self.scroll.max_offset().x, px(0.));
        }
        if offset != before {
            self.scroll.set_offset(offset);
            window.on_next_frame(|window, _| window.refresh());
        }
    }

    /// The button pressed on it, or on the frame it is drawn in: it has the keys, and what is written nearest there is
    /// where the person types.
    pub fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        self.touched = true;
        window.focus(&self.focus, cx);
        touch::ask_keyboard(window);
        self.ensure_layout(window);
        self.selecting = true;
        self.selecting_from = None;
        // CodeMirror's: a double click selects the word, a triple click the line.
        let unit = match event.click_count {
            2 => Some(Unit::Word),
            n if n >= 3 => Some(Unit::Line),
            _ => None,
        };
        let at = self.in_text(event.position, window);
        match unit {
            Some(unit) if !event.modifiers.shift => self.select_unit_at(at, unit, cx),
            _ => self.mouse_to(at, event.modifiers.shift, cx),
        }
    }

    /// Where the mouse is among the text, for where an event of the field's box says it is.
    fn in_text(&self, position: Point<Pixels>, window: &Window) -> Point<Pixels> {
        self.layout.as_ref().map_or(position, |layout| {
            window.horizontal_map().point_in(layout.flow.map, position)
        })
    }

    /// Selects the word or the line at `position`, and keeps it for a drag from it.
    fn select_unit_at(&mut self, position: Point<Pixels>, unit: Unit, cx: &mut Context<Self>) {
        let Some(layout) = &self.layout else {
            return;
        };
        let (offset, row) = layout.offset_and_row(position - layout.origin);
        let range = unit.at(&self.buffer, offset);
        self.buffer.select(range.clone(), false);
        self.visual_line = Some(row);
        self.selecting_from = Some((range, unit));
        self.changed(cx);
    }

    /// Whether the mouse, pressed in the field, is selecting its text.
    pub fn selecting(&self) -> bool {
        self.selecting
    }

    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
        self.selecting_from = None;
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.selecting {
            self.ensure_layout(window);
            self.mouse_to(self.in_text(event.position, window), true, cx);
        }
    }

    fn mouse_to(&mut self, position: Point<Pixels>, extend: bool, cx: &mut Context<Self>) {
        if let Some(layout) = &self.layout {
            let (offset, row) = layout.offset_and_row(position - layout.origin);
            if let Some((from, unit)) = self.selecting_from.clone().filter(|_| extend) {
                let to = unit.at(&self.buffer, offset);
                if to.start < from.start {
                    self.buffer.select(to.start..from.end, true);
                } else {
                    self.buffer.select(from.start..to.end.max(from.end), false);
                }
                self.visual_line = Some(row);
                self.changed(cx);
                return;
            }
            self.buffer.move_to(offset, extend);
            self.visual_line = Some(row);
            self.changed(cx);
        }
    }

    /// The text to paint, and how each part of it looks: the selection on the accent's ground, the IME's text being
    /// composed underlined.
    fn runs_with_font(&self, shapes: &mut Shapes, font: &Font) -> (SharedString, Vec<TextRun>, bool) {
        let run = |len: usize, color: gpui::Rgba| TextRun {
            len,
            font: font.clone(),
            color: rgb(color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let text = self.buffer.text();
        if text.is_empty() {
            let placeholder = self.placeholder.words();
            let color = match (self.search || self.palette_box, self.on_gray) {
                (true, false) => MUTED_FG(),
                (true, true) => MUTED_ON_GRAY(),
                (false, false) => SUBTLE_FG(),
                (false, true) => SUBTLE_ON_GRAY(),
            };
            let mut runs = vec![run(placeholder.len(), color)];
            if self.palette_box {
                runs[0].font.family = crate::fonts::sans().into();
            }
            let runs = cjk_in_sans(&placeholder, runs);
            return (placeholder, runs, true);
        }
        let selected = self.buffer.selected_range();
        let marked = self.buffer.marked_range();
        let mut cuts = vec![0, text.len(), selected.start, selected.end];
        cuts.extend(marked.iter().flat_map(|m| [m.start, m.end]));
        cuts.sort_unstable();
        cuts.dedup();
        let runs = cuts
            .windows(2)
            .map(|cut| {
                let (start, end) = (cut[0], cut[1]);
                // A password's text keeps its place, unseen: its dots are drawn over it.
                let mut run = run(end - start, FOREGROUND());
                if self.masked {
                    run.color = gpui::transparent_black();
                }
                if selected.start <= start && end <= selected.end {
                    run.background_color = Some(overlay(0x33).into());
                }
                if marked.as_ref().is_some_and(|m| m.start <= start && end <= m.end) {
                    run.underline = Some(UnderlineStyle {
                        color: Some(FOREGROUND().into()),
                        thickness: px(1.),
                        wavy: false,
                    });
                }
                run
            })
            .collect();
        let runs = cjk_in_sans(text, runs);
        let version = self.buffer.version();
        let text = match &shapes.text {
            Some((known, text)) if *known == version => text.clone(),
            _ => shapes.text.insert((version, text.to_owned().into())).1.clone(),
        };
        (text, runs, false)
    }
    fn apply_replace_text(&mut self, range_utf16: Option<Range<usize>>, text: &str, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let before = self.buffer.version();
        self.buffer.replace_text_in_range(range_utf16, text);
        if self.buffer.version() != before {
            self.layout = None;
            self.visual_line = None;
            self.edited(cx);
        }
        self.changed(cx);
    }

    fn apply_replace_and_mark_text(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        let before = self.buffer.version();
        self.buffer
            .replace_and_mark_text_in_range(range_utf16, new_text, new_selected_range_utf16);
        if self.buffer.version() != before {
            self.layout = None;
            self.visual_line = None;
            self.edited(cx);
        }
        self.changed(cx);
    }
    fn bounds_for_utf16_range(&self, range_utf16: Range<usize>) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let range = self.buffer.range_from_utf16(&range_utf16);
        let preferred = (range.is_empty() && range.start == self.buffer.cursor())
            .then_some(self.visual_line)
            .flatten();
        let start = layout.position_with_row(range.start, preferred).0;
        let end = if range.is_empty() {
            start
        } else {
            layout.position(range.end)
        };
        let (left, width) = if end.y == start.y && end.x != start.x {
            (start.x.min(end.x), (end.x - start.x).abs())
        } else {
            (start.x, px(2.))
        };
        Some(Bounds::new(
            layout.origin + point(left, start.y),
            size(width, layout.line_height),
        ))
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let (text, actual) = self.buffer.text_for_range(&range_utf16);
        *adjusted_range = Some(actual);
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.buffer.range_to_utf16(&self.buffer.selected_range()),
            reversed: self.buffer.selection_reversed(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.buffer
            .marked_range()
            .map(|range| self.buffer.range_to_utf16(&range))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.buffer.unmark_text();
        self.visual_line = None;
        self.changed(cx);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_replace_text(range_utf16, text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.apply_replace_and_mark_text(range_utf16, new_text, new_selected_range_utf16, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        self.ensure_layout(window);
        let bounds = self.bounds_for_utf16_range(range_utf16)?;
        Some(self.seen_by_ime(bounds, self.focus.is_focused(window)))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.ensure_layout(window);
        let layout = self.layout.as_ref()?;
        let offset = layout.offset(point - layout.origin);
        Some(self.buffer.offset_to_utf16(offset))
    }

    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        self.touched || !touch::on()
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        // Away from the field, every mark of its Markdown is hidden (gasho-web's `view.hasFocus`).
        self.focused = focused;
        if self.blur.is_none() {
            self.blur = Some(cx.on_blur(&self.focus, window, |this, _, cx| {
                this.touched = false;
                if this.touch_menu.take().is_some() {
                    cx.notify();
                }
                cx.emit(InputEvent::Blur);
            }));
        }
        let multiline = self.buffer.is_multiline();
        let text = TextElement { input: cx.entity() };
        let text = if self.stays_left_to_right() {
            reading::left_to_right(text)
        } else {
            text.into_any_element()
        };
        let field = div()
            .id(ElementId::from(("text-input", cx.entity_id().as_u64() as usize)))
            .key_context("TextInput")
            .track_focus(&self.focus)
            // Chromium's `input:disabled { cursor: default }`.
            .cursor(if self.read_only {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            })
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .w_full()
            .min_w_0()
            .px_3()
            .py_2()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(if focused {
                input_focus_border(border_hover())
            } else {
                input_border()
            })
            .bg(BACKGROUND())
            .text_color(FOREGROUND())
            .tw_text_sm()
            // `h-7 px-2 text-xs`: 28 high, its 16 of a line in the middle of its border.
            .when(self.small_code, |b| {
                b.h(px(28.)).px_2().py(px(5.)).font_family(MONO).tw_text_xs()
            })
            // 28 high, the 20 of a line in the middle of its border.
            .when(self.chat_name, |b| {
                b.h(px(28.)).px_2().py(px(3.)).map(|b| {
                    if focused && has_input_focus_border() {
                        b.border_color(input_focus_border(border()))
                    } else {
                        b.border_color(border())
                            .when(focused, |b| b.shadow(with_ring(Vec::new(), 2., alpha(RING(), 0x80))))
                    }
                })
            })
            .when(self.bare, |b| {
                b.px_0().border_0().bg(gpui::transparent_black()).tw_text_base()
            })
            .when(self.search, |b| b.py_0().tw_text_sm())
            .when(self.address, |b| b.py_0().text_size(px(13.)).line_height(px(20.)))
            // `text-[15px]` on lines of `text-sm`'s ratio, which it takes from the dialog.
            .when(self.palette_box, |b| {
                b.py_0()
                    .font_family(MONO)
                    .text_size(px(15.))
                    .line_height(px(15. * 1.25 / 0.875))
            })
            .when(self.field, |b| {
                b.px(px(10.))
                    .py(px(6.))
                    .rounded(px(RADIUS_LG))
                    .border_color(if focused {
                        input_focus_border(border_hover())
                    } else {
                        border()
                    })
            })
            .when(self.form, |b| {
                b.rounded(px(RADIUS_LG)).border_color(if focused {
                    input_focus_border(border_hover())
                } else {
                    border()
                })
            })
            .when(self.mono, |b| b.font_family(MONO).tw_text_xs())
            .when(self.font_mono, |b| b.font_family(MONO))
            .when(self.right_room > 0., |b| b.pr(px(self.right_room)))
            // The field of a question's own answer (`min-h-8 rounded-lg bg-black/30 px-2.5 py-1.5 text-[13.5px]
            // ring-1 ring-white/[0.08] focus:ring-white/20`).
            .when(self.question, |b| {
                b.min_h(px(32.))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(RADIUS_LG))
                    .border_color(if focused {
                        input_focus_border(overlay(0x33))
                    } else {
                        overlay(0x14)
                    })
                    .bg(well(0x4d))
                    .text_size(px(13.5))
                    .line_height(px(20.))
            })
            .when(self.prompt, |b| {
                b.debug_selector(|| "message-input".into())
                    .px(px(12.))
                    .py(px(8.))
                    .border_0()
                    .bg(gpui::transparent_black())
                    .text_size(px(15.))
                    .line_height(px(24.))
            })
            .when(multiline && self.editor_wrap.is_none(), |b| {
                let most = (self.max_height).unwrap_or(px(if self.prompt { PROMPT_MAX_HEIGHT } else { 160. }));
                b.max_h(self.room.map_or(most, |room| room.min(most)))
                    .scroll_down()
                    .track_scroll(&self.scroll)
            })
            .when(self.comment, |b| {
                b.h(px(52.)).py_0().text_size(px(14.)).line_height(px(20.))
            })
            // A file's editor (gasho-web's `Editor`): as high as its text, so that the panel scrolls rather than the
            // box (`rounded-xl bg-surface font-mono text-[12.5px] leading-[1.6]`); long lines not wrapped scroll
            // sideways in it.
            .when_some(self.editor_wrap, |b, wrap| {
                b.rounded(px(RADIUS_XL))
                    .bg(SURFACE())
                    .font_family(MONO)
                    .text_size(px(12.5))
                    .line_height(px(20.))
                    .track_scroll(&self.scroll)
                    .when(!wrap, |b| b.scroll_across())
            })
            .child(text);
        // A file's editor scrolls sideways as its lines go.
        let field = if self.editor_wrap.is_some() {
            reading::left_to_right(field)
        } else {
            field.into_any_element()
        };
        let field = self.held(field, cx);
        if !self.typed_in(window) {
            return field;
        }
        let input = cx.entity();
        let focus = self.focus.clone();
        touch::typed(
            field,
            move |window, _| focus.is_focused(window),
            move |bounds, cx| input.read(cx).typed_at(bounds),
        )
    }
}

/// Where a scroll at `offset` goes for the line whose top is at `top`, `height` high, to be in `view`, as far as
/// `lowest` (the most it scrolls, below 0).
fn follow(offset: Pixels, top: Pixels, height: Pixels, view: Bounds<Pixels>, lowest: Pixels) -> Pixels {
    let mut offset = offset;
    if top + height > view.bottom() {
        offset -= top + height - view.bottom() + px(8.);
    } else if top < view.top() {
        offset += view.top() - top + px(8.);
    }
    offset.max(lowest).min(px(0.))
}

/// How wide the cursor is.
const CURSOR: Pixels = px(1.5);

/// How far the text of a field of one line, `width` wide, is sent sideways in the field's `room` for the cursor at
/// `cursor` to show: no further than it has to from `was`, and not past the text's end.
fn sent_across(was: Pixels, cursor: Pixels, width: Pixels, room: Pixels) -> Pixels {
    let furthest = (width + CURSOR - room).max(px(0.));
    was.max(cursor + CURSOR - room).min(cursor).clamp(px(0.), furthest)
}

/// The field's text, selection and cursor, painted where the field gives the IME its input.
struct TextElement {
    input: Entity<TextInput>,
}

struct Prepaint {
    lines: Rc<[LayoutLine]>,
    /// How far the text goes sideways, and where it is cut then: at the ends of the field.
    across: Pixels,
    cut: Option<ContentMask<Pixels>>,
    cursor: Option<PaintQuad>,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let wrap = input.wraps();
        // A file's editor that does not wrap is as wide as its text; a field of one line is not.
        let as_wide_as_text = input.editor_wrap == Some(false);
        let text_style = window.text_style();
        let font = text_style.font();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let direction = window.layout_direction();
        let mut style = Style::default();
        if !as_wide_as_text {
            style.size.width = relative(1.).into();
        }
        let input = self.input.clone();
        let layout = window.request_measured_layout(style, move |known, available, window, cx| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let shaped = input
                .read(cx)
                .shaped(window, font.clone(), font_size, width.filter(|_| wrap), direction);
            let content_width = if as_wide_as_text {
                shaped.width + px(2.)
            } else {
                width.unwrap_or_default()
            };
            size(content_width, shaped.height(line_height))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let wrap_width = input.wraps().then_some(bounds.size.width);
        let flow = Flow::of(window);
        let shaped = input.shaped(window, text_style.font(), font_size, wrap_width, flow.direction);
        let layout = Layout {
            lines: shaped.lines,
            flow,
            origin: bounds.origin,
            line_height,
            placeholder: input.buffer.text().is_empty(),
        };
        let at = layout.position_with_row(input.buffer.cursor(), input.visual_line).0;
        let room = bounds.size.width;
        let across = input.across(&layout, room, input.focus.is_focused(window));
        let cut = input.goes_sideways(&layout, room).then(|| {
            let mut mask = window.content_mask();
            mask.bounds.origin.x = bounds.left();
            mask.bounds.size.width = room;
            mask
        });
        let cursor = input.buffer.selected_range().is_empty().then(|| {
            let origin = bounds.origin + at - point(across, px(0.));
            fill(Bounds::new(origin, size(CURSOR, line_height)), FOREGROUND())
        });
        Prepaint {
            lines: layout.lines,
            across,
            cut,
            cursor,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus = self.input.read(cx).focus.clone();
        window.handle_input(&focus, ElementInputHandler::new(bounds, self.input.clone()), cx);
        let line_height = window.line_height();
        let placeholder = self.input.read(cx).buffer.text().is_empty();
        let flow = Flow::of(window);
        let layout = Layout {
            lines: prepaint.lines.clone(),
            flow,
            origin: bounds.origin - point(prepaint.across, px(0.)),
            line_height,
            placeholder,
        };
        window.with_content_mask(prepaint.cut, |window| {
            let view = window.content_mask().bounds;
            for (y, line) in layout.lines_between(bounds.origin.y, view.top(), view.bottom()) {
                if let LayoutLine::Styled(styled) = line {
                    let height = line.height(line_height);
                    paint_styled(
                        styled,
                        point(bounds.origin.x, y),
                        bounds.size.width,
                        height,
                        line_height,
                        window,
                        cx,
                    );
                    continue;
                }
                let Some(line) = line.painted() else {
                    continue;
                };
                let origin = point(layout.origin.x, y);
                line.paint_background(origin, line_height, TextAlign::Left, None, window, cx)
                    .ok();
                line.paint(origin, line_height, TextAlign::Left, None, window, cx).ok();
            }
            if self.input.read(cx).masked && !placeholder {
                paint_dots(&layout, self.input.read(cx).buffer.text(), line_height, window);
            }
            if focus.is_focused(window)
                && let Some(cursor) = prepaint.cursor.take()
            {
                window.paint_quad(cursor);
            }
        });
        let style = window.text_style();
        let metrics = PaintMetrics {
            flow,
            origin: bounds.origin,
            across: prepaint.across,
            width: bounds.size.width,
            font_size: style.font_size.to_pixels(window.rem_size()),
            line_height,
            font: style.font(),
        };
        self.input.update(cx, |input, cx| {
            if std::mem::take(&mut input.follow_cursor) && input.buffer.is_multiline() {
                let at = bounds.origin + layout.position_with_row(input.buffer.cursor(), input.visual_line).0;
                input.scroll_to(at, line_height, window);
            }
            input.layout = Some(layout);
            input.last_paint = Some(metrics);
            if let Some(at) = input.pressed.take() {
                input.mouse_to(window.outer_horizontal_map().point_in(flow.map, at), false, cx);
                window.on_next_frame(|window, _| window.refresh());
            }
        });
    }
}

/// A password's dots: one for each character, where the character is (`type="password"`).
fn paint_dots(layout: &Layout, text: &str, line_height: Pixels, window: &mut Window) {
    let size = (line_height * 0.3).max(px(4.));
    for (at, c) in text.char_indices() {
        let from = layout.position_with_row(at, None).0;
        let to = layout.position_with_row(at + c.len_utf8(), None).0;
        // The end of a character wrapped to the next row is where that row starts.
        let width = if to.y == from.y { to.x - from.x } else { size * 2. };
        let center = layout.origin + from + point(width / 2., line_height / 2.);
        window.paint_quad(
            fill(
                Bounds::new(center - point(size / 2., size / 2.), gpui::size(size, size)),
                FOREGROUND(),
            )
            .corner_radii(size / 2.),
        );
    }
}

/// A line with its Markdown formatted: a code block's ground, a quote's border, inline code's grounds, then its text.
fn paint_styled(
    line: &StyledLine,
    origin: Point<Pixels>,
    width: Pixels,
    height: Pixels,
    line_height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    let style = line.line.style;
    // `borderLeft: 2px solid var(--border)`.
    let border_width = if style.quote { px(2.) } else { px(0.) };
    if style.code_block {
        // `backgroundColor: var(--surface-raised)`, rounded `0.5rem` at the block's ends.
        let radius = |on: bool| if on { px(8.) } else { px(0.) };
        let (top, bottom) = (radius(style.code_first), radius(style.code_last));
        window.paint_quad(
            fill(
                Bounds::new(origin + point(border_width, px(0.)), size(width - border_width, height)),
                HIGHLIGHT(),
            )
            .corner_radii(gpui::Corners {
                top_left: top,
                top_right: top,
                bottom_right: bottom,
                bottom_left: bottom,
            }),
        );
    }
    if style.quote {
        window.paint_quad(fill(Bounds::new(origin, size(border_width, height)), border()));
    }
    let Some(painted) = line.inner.painted() else {
        return;
    };
    let row_height = line.row_height(line_height);
    let text_origin = origin + line.offset();
    // Inline code's ground: `rounded-md` (0.375rem), `py-0.5` inside the row.
    let text_width = width - line.left - line.right;
    let direction = window.layout_direction();
    let plain = line.inner.is_left_to_right(direction);
    if !plain {
        let pieces = line
            .line
            .grounds
            .iter()
            .flat_map(|ground| painted.bounds_for_range(ground.clone(), row_height, line.direction(direction)));
        for piece in pieces {
            window.paint_quad(
                fill(
                    Bounds::new(
                        text_origin + piece.origin + point(px(0.), px(2.)),
                        size(piece.size.width, row_height - px(4.)),
                    ),
                    HIGHLIGHT(),
                )
                .corner_radii(px(6.)),
            );
        }
    }
    for ground in line.line.grounds.iter().filter(|_| plain) {
        let (Some(from), Some(to)) = (
            painted.position_for_index(ground.start, row_height),
            painted.position_for_index(ground.end, row_height),
        ) else {
            continue;
        };
        let mut piece = |from: Point<Pixels>, to_x: Pixels| {
            if to_x > from.x {
                let at = text_origin + point(from.x, from.y + px(2.));
                window.paint_quad(
                    fill(Bounds::new(at, size(to_x - from.x, row_height - px(4.))), HIGHLIGHT()).corner_radii(px(6.)),
                );
            }
        };
        if from.y == to.y {
            piece(from, to.x);
        } else {
            piece(from, text_width);
            piece(point(px(0.), to.y), to.x);
        }
    }
    let mut paint = |window: &mut Window| {
        painted
            .paint_background(text_origin, row_height, TextAlign::Left, None, window, cx)
            .ok();
        painted
            .paint(text_origin, row_height, TextAlign::Left, None, window, cx)
            .ok();
    };
    if line.turned.is_some() {
        window.with_left_to_right(Bounds::new(text_origin, size(text_width, height)), paint);
    } else {
        paint(window);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod key_tests;
#[cfg(all(test, target_os = "linux"))]
mod one_line_tests;
#[cfg(all(test, target_os = "linux"))]
mod reading_tests;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn clipboard_images_keep_the_original_bytes() {
        let image = Image::from_bytes(gpui::ImageFormat::Png, vec![1, 2, 3]);
        let bytes = image.bytes.as_ptr();
        let images = clipboard_images(image.into());
        assert_eq!(images[0].bytes.as_ptr(), bytes);
    }

    // gasho-web's `pastedFiles`: an image with text is the text (a spreadsheet's cells); files are taken when the text
    // is only their names.
    #[test]
    fn a_paste_with_text_besides_the_files_is_the_text() {
        let image = ClipboardEntry::Image(Image::from_bytes(gpui::ImageFormat::Png, vec![1, 2, 3]));
        let text = |t: &str| ClipboardEntry::String(gpui::ClipboardString::new(t.into()));
        let item = |entries: Vec<ClipboardEntry>| ClipboardItem { entries };
        assert!(pastes_images(&item(vec![image.clone()])));
        assert!(pastes_images(&item(vec![image.clone(), text(" \n")])));
        assert!(!pastes_images(&item(vec![image, text("A1\tB1")])));

        let files = ClipboardEntry::ExternalPaths(gpui::ExternalPaths(
            vec!["/tmp/a.pdf".into(), "/tmp/b.txt".into()].into(),
        ));
        let both = ["/tmp/a.pdf", "/tmp/b.txt"].map(std::path::PathBuf::from).to_vec();
        assert_eq!(pasted_paths(&item(vec![files.clone()])), both);
        assert_eq!(pasted_paths(&item(vec![files.clone(), text("b.txt\na.pdf")])), both);
        assert!(pasted_paths(&item(vec![files, text("ほかの文")])).is_empty());
        assert!(
            pasted_paths(&item(vec![text("/tmp/a.pdf")])).is_empty(),
            "a path written is text"
        );
    }

    fn key(keystroke: &'static str) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke::parse(keystroke).unwrap(),
            is_held: false,
            prefer_character_input: false,
        }
    }

    // gasho-web's `IOSSearchBar`: `placeholder:text-muted-foreground`; elsewhere `text-subtle-foreground`.
    #[test]
    fn a_search_box_s_placeholder_is_muted_as_gasho_web_s() {
        gpui_platform::headless().run(|cx| {
            let font = gpui::font(".SystemUIFont");
            for (search, color) in [(true, MUTED_FG()), (false, SUBTLE_FG())] {
                let field = cx.new(|cx| {
                    let field = TextInput::new(false, "", "設定を探す", cx);
                    if search { field.search() } else { field.bare() }
                });
                let (_, runs, placeholder) = field.read(cx).runs_with_font(&mut Shapes::default(), &font);
                assert!(placeholder);
                assert!(
                    runs.iter().all(|run| run.color == rgb(color).into()),
                    "search: {search}"
                );
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn with_editor(test: impl FnOnce(&mut TextInput, &mut Context<TextInput>) + 'static) {
        gpui_platform::headless().run(|cx| {
            let editor = cx.new(|cx| TextInput::editor("text", true, cx));
            editor.update(cx, test);
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn file_editor_tab_inserts_indentation() {
        with_editor(|editor, cx| {
            editor.key_down(&key("tab"), cx);
            assert_eq!(editor.text(), "\ttext");
            editor.key_down(&key("shift-tab"), cx);
            assert_eq!(editor.text(), "\ttext");
        });
    }

    #[test]
    fn file_editor_leaves_modified_arrows_to_the_window() {
        with_editor(|editor, cx| {
            for shortcut in ["ctrl-alt-up", "ctrl-alt-down", "cmd-alt-up", "cmd-alt-down"] {
                editor.key_down(&key(shortcut), cx);
                assert!(!editor.follow_cursor);
            }
            editor.key_down(&key("shift-down"), cx);
            assert!(editor.follow_cursor);
        });
    }

    #[test]
    fn a_key_the_app_says_is_the_window_s_does_nothing_in_a_field() {
        with_editor(|editor, cx| {
            let start = editor.buffer.cursor();
            leave_to_window(|keystroke, _| keystroke.key == "end", cx);
            editor.key_down(&key("end"), cx);
            assert_eq!(editor.buffer.cursor(), start);
            leave_to_window(|_, _| false, cx);
            editor.key_down(&key("end"), cx);
            assert_ne!(editor.buffer.cursor(), start);
        });
    }

    #[test]
    fn question_submit_waits_for_a_fresh_shortcut_after_ime_commit() {
        gpui_platform::headless().run(|cx| {
            let field = cx.new(|cx| TextInput::new(true, "", "", cx).question());
            let submits = std::rc::Rc::new(std::cell::Cell::new(0));
            let count = submits.clone();
            let _subscription = cx.subscribe(&field, move |_, event: &InputEvent, _| {
                if matches!(event, InputEvent::Submit) {
                    count.set(count.get() + 1);
                }
            });
            field.update(cx, |field, cx| {
                field.apply_replace_and_mark_text(None, "にほん", None, cx);
                field.key_down(&key("enter"), cx);
                field.key_down(&key("ctrl-enter"), cx);
                field.apply_replace_text(None, "日本", cx);
                field.key_down(
                    &KeyDownEvent {
                        is_held: true,
                        ..key("ctrl-enter")
                    },
                    cx,
                );
                assert_eq!(field.text(), "日本");
                field.key_down(&key("enter"), cx);
                assert_eq!(field.text(), "日本\n");
            });
            assert_eq!(submits.get(), 0);
            field.update(cx, |field, cx| field.key_down(&key("ctrl-enter"), cx));
            assert_eq!(submits.get(), 1);
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// One unwrapped line for each line of `text`, each character 10 wide.
    fn unwrapped(text: &str) -> Vec<LayoutLine> {
        text.split('\n')
            .map(|line| LayoutLine::TestWrapped {
                len: line.len(),
                stops: line
                    .char_indices()
                    .map(|(at, _)| at)
                    .chain([line.len()])
                    .enumerate()
                    .map(|(i, at)| (at, px(10. * i as f32)))
                    .collect(),
                boundaries: Vec::new(),
            })
            .collect()
    }

    // The pages' message box says what sending does on the page shown: the field paints the new placeholder, not the
    // one shaped before it, whose text and selection were the same.
    #[test]
    fn a_placeholder_set_again_is_shaped_again() {
        thread_local! {
            static IN_ENGLISH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        gpui_platform::headless().run(|cx| {
            let field = cx.new(|cx| TextInput::new(true, "", "続けて指示する", cx).prompt());
            field.update(cx, |field, cx| {
                let shape = |field: &TextInput| {
                    let shaped = std::cell::RefCell::new(None);
                    field.shaped_with(
                        gpui::font("monospace"),
                        px(14.),
                        Some(px(200.)),
                        LayoutDirection::LeftToRight,
                        |text, _, _, _| {
                            *shaped.borrow_mut() = Some(text.to_string());
                            unwrapped(&text)
                        },
                    );
                    shaped.into_inner()
                };
                assert_eq!(shape(field).as_deref(), Some("続けて指示する"));
                field.set_placeholder("続けて指示する", cx);
                assert_eq!(shape(field), None, "the same placeholder, as it was shaped");
                field.set_placeholder("割り込んで指示する", cx);
                assert_eq!(shape(field).as_deref(), Some("割り込んで指示する"));
                assert_eq!(field.placeholder(), "割り込んで指示する");
                // One of the app's own texts is in the language used as it is painted (4rtofl/Gasho.Epic#1290).
                texts::find_with(|_| {
                    if IN_ENGLISH.get() {
                        "Search languages"
                    } else {
                        "言語を探す"
                    }
                    .into()
                });
                field.set_placeholder(Placeholder::Text("language-search"), cx);
                assert_eq!(shape(field).as_deref(), Some("言語を探す"));
                IN_ENGLISH.set(true);
                assert_eq!(shape(field).as_deref(), Some("Search languages"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_text_is_shaped_again_only_once_what_it_is_painted_from_changes() {
        gpui_platform::headless().run(|cx| {
            let field = cx.new(|cx| TextInput::new(true, "ab\nc", "", cx));
            field.update(cx, |field, cx| {
                let shaped = std::rc::Rc::new(std::cell::RefCell::new(Vec::<(String, usize)>::new()));
                let shape = |field: &TextInput, size: f32, width: Option<f32>| {
                    let log = shaped.clone();
                    field.shaped_with(
                        gpui::font("monospace"),
                        px(size),
                        width.map(px),
                        LayoutDirection::LeftToRight,
                        move |text, _, _, _| {
                            log.borrow_mut().push((text.to_string(), text.as_ptr() as usize));
                            unwrapped(&text)
                        },
                    )
                };
                let count = || shaped.borrow().len();

                let first = shape(field, 14., Some(200.));
                assert_eq!((first.rows, first.width), (2, px(20.)));
                shape(field, 14., Some(200.));
                assert_eq!(count(), 1, "the same, as each frame measures and paints it");
                // Measured at another width than it is painted at, each is kept.
                shape(field, 14., None);
                shape(field, 14., Some(200.));
                shape(field, 14., None);
                assert_eq!(count(), 2);

                field.key_down(&key("left"), cx);
                field.key_down(&key("home"), cx);
                shape(field, 14., Some(200.));
                assert_eq!(count(), 2, "the cursor moved, nothing selected");

                field.key_down(&key("shift-right"), cx);
                shape(field, 14., Some(200.));
                assert_eq!(count(), 3, "selected");
                let copied = shaped.borrow()[0].1;
                assert_eq!(
                    shaped.borrow()[2],
                    ("ab\nc".into(), copied),
                    "the text copied once, until it changes"
                );

                field.apply_replace_and_mark_text(None, "に", None, cx);
                shape(field, 14., Some(200.));
                field.apply_replace_text(None, "日", cx);
                shape(field, 14., Some(200.));
                assert_eq!(count(), 5);
                assert_eq!(shaped.borrow()[4].0, "ab\n日");

                shape(field, 16., Some(200.));
                assert_eq!(count(), 6, "another font size");
                field.set_text("", cx);
                assert!(field.shapes.borrow().text.is_none());
                assert!(field.shapes.borrow().lines.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `markdownLooks`: away from the field every mark is hidden, a heading is larger; the cursor on a
    // line shows the marks it touches; a shell command is drawn as typed.
    #[test]
    fn the_message_box_draws_its_markdown_formatted() {
        gpui_platform::headless().run(|cx| {
            let text = "**太字** と `code`\n# 見出し";
            let field = cx.new(|cx| TextInput::new(true, text, "", cx).prompt());
            field.update(cx, |field, cx| {
                let shape = |field: &TextInput| {
                    let shaped = RefCell::new(Vec::new());
                    let lines = field.shaped_with(
                        gpui::font("monospace"),
                        px(16.),
                        Some(px(400.)),
                        LayoutDirection::LeftToRight,
                        |text, size, _, _| {
                            shaped.borrow_mut().push((text.to_string(), f32::from(size)));
                            unwrapped(&text)
                        },
                    );
                    (shaped.into_inner(), lines)
                };
                let room = md_input::CODE_ROOM;
                field.focused = false;
                let (shaped, lines) = shape(field);
                assert_eq!(
                    shaped,
                    [(format!("太字 と {room}code{room}"), 16.), ("見出し".into(), 20.)]
                );
                let layout = Layout {
                    flow: Flow::default(),
                    lines: lines.lines,
                    origin: point(px(0.), px(0.)),
                    line_height: px(24.),
                    placeholder: false,
                };
                // After "**太字**", two characters drawn.
                assert_eq!(layout.position("**太字**".len()), point(px(20.), px(0.)));
                assert_eq!(layout.offset(point(px(19.), px(4.))), "**太字".len());
                assert_eq!(layout.offset(point(px(0.), px(30.))), text.find("見").unwrap());

                field.focused = true;
                field.set_text_at(text, text.find('#').unwrap(), cx);
                let (shaped, _) = shape(field);
                assert_eq!(shaped[1], ("# 見出し".into(), 20.), "the cursor on the heading's line");
                assert_eq!(shaped[0].0, format!("太字 と {room}code{room}"));

                field.set_markdown(false, cx);
                let (shaped, _) = shape(field);
                assert_eq!(shaped, [(text.to_owned(), 16.)]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#1779: texts markdown-rs panics on, typed a letter at a time. The first is read with the fix
    // Cargo.toml has it with; the second is not, and is drawn as typed.
    #[test]
    fn a_text_the_markdown_parser_panics_on_is_kept_as_it_is_typed() {
        gpui_platform::headless().run(|cx| {
            for (text, drawn) in [
                ("- ```\n1. a", vec!["• ```", "1. a"]),
                ("- [\n  -|\n><", vec!["- [\n  -|\n><"]),
            ] {
                let field = cx.new(|cx| TextInput::new(true, "", "", cx).prompt());
                field.update(cx, |field, cx| {
                    field.focused = true;
                    let mut shaped = Vec::new();
                    for end in 1..=text.len() {
                        field.set_text_at(&text[..end], end, cx);
                        shaped.clear();
                        field.shaped_with(
                            gpui::font("monospace"),
                            px(16.),
                            Some(px(400.)),
                            LayoutDirection::LeftToRight,
                            |text, _, _, _| {
                                shaped.push(text.to_string());
                                unwrapped(&text)
                            },
                        );
                        assert_eq!(field.text(), &text[..end]);
                    }
                    assert_eq!(shaped, drawn);
                });
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn only_the_lines_in_view_are_painted() {
        let mut lines = unwrapped("a\nb\nc\nd");
        lines[1] = LayoutLine::TestWrapped {
            len: 1,
            stops: vec![(0, px(0.)), (1, px(10.))],
            boundaries: vec![0, 0],
        };
        let layout = Layout {
            lines: lines.into(),
            flow: Flow::default(),
            origin: point(px(0.), px(0.)),
            line_height: px(20.),
            placeholder: false,
        };
        // Rows: a at 100, b (three rows) at 120, c at 180, d at 200.
        let painted = |from: f32, to: f32| {
            layout
                .lines_between(px(100.), px(from), px(to))
                .map(|(at, line)| (f32::from(at), line.len(), line.row_count()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            painted(0., 1000.),
            [(100., 1, 1), (120., 1, 3), (180., 1, 1), (200., 1, 1)]
        );
        assert_eq!(painted(130., 185.), [(120., 1, 3), (180., 1, 1)]);
        assert_eq!(painted(120., 180.), [(120., 1, 3)]);
        assert!(painted(0., 100.).is_empty());
        assert!(painted(220., 400.).is_empty());
    }

    fn with_prompt(
        text: &str,
        test: impl FnOnce(Entity<TextInput>, &mut App, std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>) + 'static,
    ) {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::<&'static str>::new()));
        let text = text.to_owned();
        gpui_platform::headless().run(move |cx| {
            let prompt = cx.new(|cx| TextInput::new(true, &text, "", cx).prompt());
            let log = events.clone();
            cx.subscribe(&prompt, move |_, event: &InputEvent, _| {
                let tag = match event {
                    InputEvent::History(HistoryNav::Up) => "history-up",
                    InputEvent::History(HistoryNav::Down) => "history-down",
                    InputEvent::Nav(Nav::Up) => "nav-up",
                    InputEvent::Nav(Nav::Down) => "nav-down",
                    InputEvent::Nav(Nav::Tab) => "nav-tab",
                    InputEvent::Nav(Nav::Enter) => "nav-enter",
                    InputEvent::Submit => "submit",
                    InputEvent::Edited => "edited",
                    _ => "other",
                };
                log.borrow_mut().push(tag);
            })
            .detach();
            test(prompt, cx, events);
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn prompt_arrows_recall_history_only_at_the_ends_of_the_text() {
        with_prompt("line1\nline2\nline3", |prompt, cx, events| {
            // The cursor starts at the end: ↓ recalls (gasho-web's `at.from === typed.length`).
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert_eq!(*events.borrow(), vec!["history-down"]);

            // ↑ goes up the lines, and from the first line to the start of the text, without recalling.
            events.borrow_mut().clear();
            for _ in 0..3 {
                prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            }
            assert!(events.borrow().is_empty(), "lines above, then the start: no recall");
            assert_eq!(prompt.read(cx).selected_range(), 0..0);
            // At the very start, ↑ recalls (`at.head === 0`).
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert_eq!(*events.borrow(), vec!["history-up"]);
        });
    }

    #[test]
    fn prompt_up_in_the_middle_of_its_only_line_goes_to_the_start() {
        with_prompt("abc", |prompt, cx, events| {
            prompt.update(cx, |p, cx| {
                p.set_text_at("abc", 2, cx);
                p.key_down(&key("up"), cx);
            });
            assert!(
                events.borrow().is_empty(),
                "the issue's case: the cursor after \"b\", ↑ only goes to the start"
            );
            assert_eq!(prompt.read(cx).selected_range(), 0..0);
            // ↓ from the start goes to the end of the only line, then recalls.
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert!(events.borrow().is_empty());
            assert_eq!(prompt.read(cx).selected_range(), 3..3);
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert_eq!(*events.borrow(), vec!["history-down"]);
        });
    }

    #[test]
    fn prompt_enter_sends_and_shift_enter_breaks_the_line() {
        with_prompt("hi", |prompt, cx, events| {
            prompt.update(cx, |p, cx| p.key_down(&key("enter"), cx));
            assert_eq!(*events.borrow(), vec!["submit"]);
            assert_eq!(prompt.read(cx).text(), "hi");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("ctrl-enter"), cx));
            assert_eq!(*events.borrow(), vec!["submit"], "Ctrl+Enter sends too");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("shift-enter"), cx));
            assert_eq!(*events.borrow(), vec!["edited"]);
            assert_eq!(prompt.read(cx).text(), "hi\n");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("alt-enter"), cx));
            assert_eq!(
                *events.borrow(),
                vec!["edited"],
                "Alt+Enter breaks the line, as CodeMirror's"
            );
            assert_eq!(prompt.read(cx).text(), "hi\n\n");
        });
    }

    // 「Ctrl+Enter で送信する」 (4rtofl/Gasho.Epic#1035): Enter and Shift+Enter put in a line break, Ctrl+Enter
    // (⌘+Enter) sends; turned off again, Enter sends as before.
    #[test]
    fn prompt_with_ctrl_enter_send_breaks_the_line_on_enter_and_sends_on_ctrl_enter() {
        with_prompt("hi", |prompt, cx, events| {
            prompt.update(cx, |p, cx| {
                p.set_ctrl_enter_send(true);
                p.key_down(&key("enter"), cx);
            });
            assert_eq!(*events.borrow(), vec!["edited"]);
            assert_eq!(prompt.read(cx).text(), "hi\n");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("shift-enter"), cx));
            assert_eq!(*events.borrow(), vec!["edited"]);
            assert_eq!(prompt.read(cx).text(), "hi\n\n");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("ctrl-enter"), cx));
            assert_eq!(*events.borrow(), vec!["submit"]);
            assert_eq!(prompt.read(cx).text(), "hi\n\n");

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| {
                p.set_ctrl_enter_send(false);
                p.key_down(&key("enter"), cx);
            });
            assert_eq!(*events.borrow(), vec!["submit"]);
            assert_eq!(prompt.read(cx).text(), "hi\n\n");
        });
    }

    // The IME's Enter confirms what is being converted, sending nothing, whichever way the box sends.
    #[test]
    fn prompt_sends_nothing_while_converting() {
        with_prompt("", |prompt, cx, events| {
            prompt.update(cx, |p, cx| p.apply_replace_and_mark_text(None, "あ", None, cx));
            for ctrl_enter_send in [false, true] {
                prompt.update(cx, |p, cx| {
                    p.set_ctrl_enter_send(ctrl_enter_send);
                    p.key_down(&key("enter"), cx);
                    p.key_down(&key("ctrl-enter"), cx);
                });
                assert!(!events.borrow().contains(&"submit"), "{ctrl_enter_send}");
                assert!(prompt.read(cx).is_composing());
            }
        });
    }

    #[test]
    fn prompt_lists_tell_tab_from_enter() {
        with_prompt("/re", |prompt, cx, events| {
            prompt.update(cx, |p, cx| {
                p.set_intercept(true);
                p.key_down(&key("tab"), cx);
                p.key_down(&key("enter"), cx);
            });
            assert_eq!(*events.borrow(), vec!["nav-tab", "nav-enter"]);
        });
    }

    #[test]
    fn read_only_prompt_takes_no_keys_nor_text() {
        with_prompt("", |prompt, cx, events| {
            prompt.update(cx, |p, cx| {
                p.set_read_only(true);
                p.key_down(&key("enter"), cx);
                p.apply_replace_text(None, "a", cx);
                p.apply_replace_and_mark_text(None, "あ", None, cx);
            });
            assert!(events.borrow().is_empty());
            assert_eq!(prompt.read(cx).text(), "");
            prompt.update(cx, |p, cx| {
                p.set_read_only(false);
                p.apply_replace_text(None, "a", cx);
            });
            assert_eq!(prompt.read(cx).text(), "a");
        });
    }

    #[test]
    fn slash_menu_and_ime_take_precedence_over_history_recall() {
        with_prompt("hello", |prompt, cx, events| {
            // Slash menu open (`intercept = true`): ↑/↓ go to Nav instead of History.
            prompt.update(cx, |p, cx| {
                p.set_intercept(true);
                p.key_down(&key("up"), cx);
                p.key_down(&key("down"), cx);
            });
            assert_eq!(*events.borrow(), vec!["nav-up", "nav-down"]);

            // While IME is composing, ↑/↓ emit neither Nav nor History.
            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| {
                p.set_intercept(false);
                p.buffer.replace_and_mark_text_in_range(None, "にほん", None);
                assert!(p.is_composing());
                p.key_down(&key("up"), cx);
                p.key_down(&key("down"), cx);
            });
            assert!(events.borrow().is_empty());
        });
    }

    /// Presses `keys` in `field` as on macOS.
    fn mac(field: &mut TextInput, keys: &[&'static str], cx: &mut Context<TextInput>) {
        for &k in keys {
            field.mac_key_down(&key(k), cx);
        }
    }

    // macOS's Emacs keys, as NSTextView's: Ctrl+A and Ctrl+E to the ends of the line, Ctrl+F and Ctrl+B a character,
    // Shift growing the selection, Ctrl+D and Ctrl+H deleting, Ctrl+O only where there are lines. On Linux and
    // Windows, Ctrl+A still selects everything.
    #[test]
    fn macos_ctrl_keys_move_and_delete_as_nstextview_s() {
        gpui_platform::headless().run(|cx| {
            let field = cx.new(|cx| TextInput::new(true, "", "", cx));
            field.update(cx, |field, cx| {
                field.set_text_at("abc\ndef", 5, cx);
                mac(field, &["ctrl-a"], cx);
                assert_eq!(field.selected_range(), 4..4);
                mac(field, &["ctrl-e"], cx);
                assert_eq!(field.selected_range(), 7..7);
                mac(field, &["ctrl-b", "ctrl-b"], cx);
                assert_eq!(field.selected_range(), 5..5);
                mac(field, &["ctrl-f"], cx);
                assert_eq!(field.selected_range(), 6..6);
                mac(field, &["ctrl-shift-a"], cx);
                assert_eq!(field.selected_range(), 4..6);
                mac(field, &["ctrl-shift-b"], cx);
                assert_eq!(field.selected_range(), 3..6, "the selection's start is its moving end");
                mac(field, &["ctrl-h"], cx);
                assert_eq!(field.text(), "abcf");
                mac(field, &["ctrl-d"], cx);
                assert_eq!(field.text(), "abc");
                mac(field, &["ctrl-b", "ctrl-o"], cx);
                assert_eq!(field.text(), "ab\nc");
                assert_eq!(field.selected_range(), 2..2);
                field.key_down(&key("ctrl-a"), cx);
                assert_eq!(field.selected_range(), 0..4, "Linux's and Windows's Ctrl+A");
            });
            let line = cx.new(|cx| TextInput::new(false, "ab", "", cx));
            line.update(cx, |line, cx| {
                mac(line, &["ctrl-o"], cx);
                assert_eq!(line.text(), "ab");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // NSTextView's kill buffer: Ctrl+K keeps what it deletes for Ctrl+Y, one for all the fields. Another Ctrl+K adds
    // to it while only deleting came between them; a move or typing starts it again. A password's text is not kept.
    #[test]
    fn ctrl_k_keeps_what_it_deletes_for_ctrl_y() {
        gpui_platform::headless().run(|cx| {
            let field = cx.new(|cx| TextInput::new(true, "", "", cx));
            let line = cx.new(|cx| TextInput::new(false, "", "", cx));
            field.update(cx, |field, cx| {
                field.set_text_at("abcd\nef", 1, cx);
                mac(field, &["ctrl-k", "ctrl-k"], cx);
                assert_eq!(field.text(), "aef");
                mac(field, &["ctrl-y"], cx);
                assert_eq!(field.text(), "abcd\nef");
                assert_eq!(field.selected_range(), 5..5);
            });
            line.update(cx, |line, cx| {
                mac(line, &["ctrl-y"], cx);
                assert_eq!(line.text(), "bcd", "another field's, without the line break");
            });
            field.update(cx, |field, cx| {
                field.set_text_at("abcd\nef", 2, cx);
                mac(field, &["ctrl-k", "ctrl-h", "ctrl-k", "ctrl-y"], cx);
                assert_eq!(field.text(), "acd\nef", "deleting between them keeps adding");

                field.set_text_at("abcd\nefg", 1, cx);
                mac(field, &["ctrl-k", "ctrl-f", "ctrl-k", "ctrl-y"], cx);
                assert_eq!(field.text(), "a\nefg", "a move starts it again");

                field.set_text_at("abcd\nef", 1, cx);
                mac(field, &["ctrl-k"], cx);
                field.apply_replace_text(None, "x", cx);
                mac(field, &["ctrl-k", "ctrl-y"], cx);
                assert_eq!(field.text(), "ax\nef", "typing starts it again");
            });
            let password = cx.new(|cx| {
                let mut password = TextInput::new(false, "secret", "", cx);
                password.set_masked(true, cx);
                password
            });
            password.update(cx, |password, cx| {
                password.set_text_at("secret", 0, cx);
                mac(password, &["ctrl-k"], cx);
                assert_eq!(password.text(), "");
            });
            assert_eq!(cx.global::<Killed>().0, "\n");
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // While the IME composes, the Ctrl keys are its own: the text being converted stays as it is.
    #[test]
    fn the_ime_keeps_the_ctrl_keys_while_composing() {
        with_prompt("ab", |prompt, cx, events| {
            prompt.update(cx, |p, cx| p.apply_replace_and_mark_text(None, "にほん", None, cx));
            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| {
                let at = p.selected_range();
                let keys = [
                    "ctrl-a",
                    "ctrl-e",
                    "ctrl-b",
                    "ctrl-f",
                    "ctrl-d",
                    "ctrl-h",
                    "ctrl-k",
                    "ctrl-y",
                    "ctrl-t",
                    "ctrl-o",
                    "ctrl-shift-a",
                ];
                mac(p, &keys, cx);
                assert_eq!(p.text(), "abにほん");
                assert!(p.is_composing());
                assert_eq!(p.selected_range(), at);
                assert_eq!(p.arrow_for(&key("ctrl-n").keystroke, true), None);
            });
            assert!(events.borrow().is_empty());
        });
    }

    // Ctrl+N and Ctrl+P on macOS are pressed as ↓ and ↑, Shift kept, so they do what the arrows do: here the prompts
    // sent, at the end of the message box.
    #[test]
    fn ctrl_n_and_ctrl_p_are_pressed_as_the_arrows() {
        with_prompt("ab", |prompt, cx, events| {
            let field = prompt.read(cx);
            let arrow = |k: &'static str, mac: bool| field.arrow_for(&key(k).keystroke, mac);
            assert_eq!(arrow("ctrl-n", true), Some(key("down").keystroke));
            assert_eq!(arrow("ctrl-shift-p", true), Some(key("shift-up").keystroke));
            assert_eq!(arrow("ctrl-alt-n", true), None);
            assert_eq!(arrow("cmd-n", true), None);
            assert_eq!(arrow("ctrl-n", false), None, "Linux's and Windows's Ctrl+N");
            let down = KeyDownEvent {
                keystroke: arrow("ctrl-n", true).unwrap(),
                ..key("ctrl-n")
            };
            prompt.update(cx, |p, cx| p.mac_key_down(&down, cx));
            assert_eq!(*events.borrow(), vec!["history-down"]);
        });
    }

    #[test]
    fn unchanged_backspace_and_delete_do_not_emit_edited() {
        with_prompt("recalled", |prompt, cx, events| {
            // Caret at start (as after ↑ history recall on 1-line text): Backspace is a no-op -> no Edited event.
            prompt.update(cx, |p, cx| {
                p.set_text_at("recalled", 0, cx);
                p.key_down(&key("backspace"), cx);
            });
            assert!(
                events.borrow().is_empty(),
                "no-op Backspace must not clear history mode"
            );
            assert_eq!(prompt.read(cx).text(), "recalled");

            // Caret at end: Delete is a no-op -> no Edited event.
            prompt.update(cx, |p, cx| {
                p.set_text_at("recalled", "recalled".len(), cx);
                p.key_down(&key("delete"), cx);
            });
            assert!(events.borrow().is_empty(), "no-op Delete must not clear history mode");

            // Actual deletion emits Edited.
            prompt.update(cx, |p, cx| p.key_down(&key("backspace"), cx));
            assert_eq!(*events.borrow(), vec!["edited"]);
            assert_eq!(prompt.read(cx).text(), "recalle");

            // Pasting identical text over the full selection does NOT emit Edited.
            events.borrow_mut().clear();
            cx.write_to_clipboard(ClipboardItem::new_string("recalle".into()));
            prompt.update(cx, |p, cx| {
                p.key_down(&key("ctrl-a"), cx);
                p.key_down(&key("ctrl-v"), cx);
            });
            assert!(
                events.borrow().is_empty(),
                "pasting identical text over selection must not emit Edited"
            );

            // IME marked replacement and commit with identical text do NOT emit Edited.
            let full_utf16 = 0.."recalle".encode_utf16().count();
            prompt.update(cx, |p, cx| {
                p.apply_replace_and_mark_text(Some(full_utf16.clone()), "recalle", None, cx);
                p.apply_replace_text(Some(full_utf16), "recalle", cx);
            });
            assert!(
                events.borrow().is_empty(),
                "IME replace/mark with identical text must not emit Edited"
            );

            // IME commit changing text DOES emit Edited.
            let full_utf16 = 0.."recalle".encode_utf16().count();
            prompt.update(cx, |p, cx| {
                p.apply_replace_text(Some(full_utf16), "changed", cx);
            });
            assert_eq!(*events.borrow(), vec!["edited"]);
            assert_eq!(prompt.read(cx).text(), "changed");

            // Selecting a single newline and pressing Shift+Enter keeps text identical -> no Edited event.
            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| {
                p.set_text_at("a\nb", 1, cx);
                p.key_down(&key("shift-right"), cx);
                p.key_down(&key("shift-enter"), cx);
            });
            assert_eq!(prompt.read(cx).text(), "a\nb");
            assert!(
                events.borrow().is_empty(),
                "replacing selected newline with Enter must not emit Edited"
            );
        });
    }

    #[test]
    fn wrapped_japanese_arrows_track_visual_lines_at_line_start_and_end() {
        let text = "日本語の長い入力文が入力欄の横幅で三行以上に折り返される動作を確かめるテストです";
        with_prompt(text, |prompt, cx, events| {
            let line_height = px(20.);
            let glyph_w = px(15.);
            let mut stops = Vec::new();
            let mut x = px(0.);
            let mut boundaries = Vec::new();
            for (char_ix, (byte_idx, _)) in text.char_indices().enumerate() {
                stops.push((byte_idx, x));
                if char_ix > 0 && char_ix % 8 == 0 {
                    boundaries.push(byte_idx);
                }
                x += glyph_w;
            }
            stops.push((text.len(), x));
            let wrapped = LayoutLine::TestWrapped {
                len: text.len(),
                stops,
                boundaries,
            };
            let total_rows = wrapped.row_count();
            assert!(total_rows >= 3, "expected >= 3 wrapped visual rows, got {total_rows}");
            // Sanity-check: GPUI's raw `position_for_index` maps wrap boundary 0 to row 0's end (the bug we guard).
            let b0 = Layout::wrap_boundary_offset(&wrapped, 0).unwrap();
            let raw_b0 = wrapped
                .position_for_index(b0, line_height, LayoutDirection::LeftToRight)
                .unwrap();
            assert_eq!(raw_b0.y, px(0.));

            prompt.update(cx, |p, cx| {
                p.set_text_at(text, 0, cx);
                p.layout = Some(Layout {
                    flow: Flow::default(),
                    lines: vec![wrapped].into(),
                    origin: point(px(0.), px(0.)),
                    line_height,
                    placeholder: false,
                });
            });

            // Start of row 0 -> Down -> start of row 1 (not stuck on row 0!).
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert!(events.borrow().is_empty());
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 1, "Down from row 0 start must land on visual row 1");
                assert_eq!(pos.x, px(0.));
                assert_eq!(pos.y, line_height);
                assert!(!layout.is_on_first_visual_line(p.buffer.cursor(), p.visual_line));
                // IME bounds for empty caret range at wrap boundary must match painted caret row (row 1, not row 0).
                let caret_utf16 = p.buffer.offset_to_utf16(p.buffer.cursor());
                let ime = p.bounds_for_utf16_range(caret_utf16..caret_utf16).unwrap();
                assert_eq!(ime.origin.x, px(0.));
                assert_eq!(ime.origin.y, line_height);
            });

            // Non-moving key (Ctrl+C without selection) at row 1 start must preserve visual_line = Some(1)
            // so caret does not snap back to row 0 end and next Up still moves to row 0 (not history).
            prompt.update(cx, |p, cx| p.key_down(&key("ctrl-c"), cx));
            assert!(events.borrow().is_empty());
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 1, "Ctrl+C without selection must keep visual row 1");
                assert_eq!(pos.x, px(0.));
                assert_eq!(pos.y, line_height);
                assert!(!layout.is_on_first_visual_line(p.buffer.cursor(), p.visual_line));
            });

            // Row 1 start -> Down -> start of row 2.
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert!(events.borrow().is_empty());
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 2, "Down from row 1 start must land on visual row 2");
                assert_eq!(pos.x, px(0.));
                assert_eq!(pos.y, line_height * 2.);
            });

            // Row 2 start -> Up -> start of row 1 (must NOT jump to row 0!).
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert!(events.borrow().is_empty());
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 1, "Up from row 2 start must land on visual row 1");
                assert_eq!(pos.x, px(0.));
                assert_eq!(pos.y, line_height);
            });

            // Row 1 start -> Up -> row 0 start -> Up triggers history-up.
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert!(events.borrow().is_empty());
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (_, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 0);
            });
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert_eq!(*events.borrow(), vec!["history-up"]);

            // Line-end movement: position at end of row 0 (wrap boundary 0 with trailing affinity, row 0).
            events.borrow_mut().clear();
            prompt.update(cx, |p, _| {
                let b0 = Layout::wrap_boundary_offset(&p.layout.as_ref().unwrap().lines[0], 0).unwrap();
                p.buffer.move_to(b0, false);
                p.visual_line = Some(0);
            });
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().unwrap();
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 0);
                assert!(pos.x > px(0.), "end of row 0 must have x > 0");
            });

            // Down from end of row 0 -> lands on row 1 (end of row 1), then continue down to last row -> history-down.
            for expected_row in 1..total_rows {
                prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
                assert!(
                    events.borrow().is_empty(),
                    "row {expected_row} must not trigger history"
                );
                prompt.read_with(cx, |p, _| {
                    let layout = p.layout.as_ref().unwrap();
                    let (_, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                    assert_eq!(row, expected_row);
                });
            }
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert_eq!(*events.borrow(), vec!["history-down"]);

            // Replacing empty placeholder text via set_text_at (as ↑ history recall does) must invalidate the stale
            // placeholder layout immediately so pressing ↓ before the next repaint moves to line 2 instead of exiting.
            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| {
                p.layout = Some(Layout {
                    flow: Flow::default(),
                    lines: Vec::new().into(),
                    origin: point(px(0.), px(0.)),
                    line_height,
                    placeholder: true,
                });
                p.set_text_at("line1\nline2", 0, cx);
                assert!(p.layout.is_none());
                p.key_down(&key("down"), cx);
            });
            assert!(
                events.borrow().is_empty(),
                "Down before repaint after recalling multiline history must move to line 2, not recall history"
            );
            assert_eq!(prompt.read(cx).buffer.cursor(), "line1\n".len());

            // Recalling a long single-paragraph Japanese prompt (no '\n', soft-wrapped across visual rows) via
            // set_text_at invalidates `layout`; pressing ↓ before repaint runs `ensure_layout_with` using cached
            // `last_paint` metrics so it moves to visual row 1 instead of exiting history via the '\n'-only fallback.
            events.borrow_mut().clear();
            let shape_for_width = move |s: SharedString,
                                        _font_size: Pixels,
                                        _runs: &[TextRun],
                                        wrap_width: Option<Pixels>|
                  -> Vec<LayoutLine> {
                let max_width = wrap_width.expect("wrapped prompt must pass cached width to shaper");
                let mut stops = Vec::new();
                let mut boundaries = Vec::new();
                let mut x = px(0.);
                let mut row_x = px(0.);
                for (byte_idx, _) in s.char_indices() {
                    stops.push((byte_idx, x));
                    if row_x > px(0.) && row_x + glyph_w > max_width {
                        boundaries.push(byte_idx);
                        row_x = px(0.);
                    }
                    x += glyph_w;
                    row_x += glyph_w;
                }
                stops.push((s.len(), x));
                vec![LayoutLine::TestWrapped {
                    len: s.len(),
                    stops,
                    boundaries,
                }]
            };
            prompt.update(cx, |p, cx| {
                p.last_paint = Some(PaintMetrics {
                    flow: Flow::default(),
                    origin: point(px(0.), px(0.)),
                    across: px(0.),
                    width: glyph_w * 8.,
                    font_size: px(15.),
                    line_height,
                    font: gpui::font("monospace"),
                });
                p.set_text_at(text, 0, cx);
                assert!(p.layout.is_none());
                p.key_down_with(&key("down"), false, cx, shape_for_width);
            });
            assert!(
                events.borrow().is_empty(),
                "Down before repaint after recalling soft-wrapped history must move to visual row 1, not exit history"
            );
            prompt.read_with(cx, |p, _| {
                let layout = p.layout.as_ref().expect("key_down_with must rebuild layout on demand");
                let (pos, row) = layout.position_with_row(p.buffer.cursor(), p.visual_line);
                assert_eq!(row, 1);
                assert_eq!(pos.x, px(0.));
                assert_eq!(pos.y, line_height);
            });
        });
    }
}

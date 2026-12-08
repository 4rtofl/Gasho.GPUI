//! A text field the platform's IME writes into: each field is an entity that takes keys while focused, and hands
//! the IME its text, selection and where to show its window through `gpui::EntityInputHandler`.

use std::ops::Range;

use gasho_gpui::text_edit::TextBuffer;
use gpui::{
    App, AvailableSpace, Bounds, ClipboardEntry, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, Image,
    KeyDownEvent, LayoutId, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels,
    Point, ScrollHandle, SharedString, Style, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine,
    div, fill, point, prelude::*, px, relative, rgb, rgba, size,
};

use super::theme::{BACKGROUND, FOREGROUND, MONO, RADIUS_MD, SUBTLE_FG, border_hover, input_border};

/// What a field asks of the screen it is on.
pub enum InputEvent {
    /// Enter (in a field that sends with a modifier: Ctrl+Enter, ⌘+Enter on macOS), the IME not composing.
    Submit,
    /// Tab, or Shift+Tab with `back`.
    Tab { back: bool },
    /// A key the screen takes while it shows a list over the field (the "/" list of the message box).
    Nav(Nav),
    /// ↑/↓ history recall requested from the first/last line of the prompt box.
    History(HistoryNav),
    /// User directly edited the text (typing, paste, backspace/delete, newline): exits history browsing.
    Edited,
    /// Images pasted from the clipboard into the prompt box.
    PasteImages(Vec<Image>),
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
    /// Tab or Enter: what is picked in the list.
    Pick,
    Close,
}

pub struct TextInput {
    focus: FocusHandle,
    buffer: TextBuffer,
    placeholder: SharedString,
    /// The text as last painted, to find a place in it by the mouse or for the IME.
    layout: Option<Layout>,
    /// Whether the mouse, pressed in the field, is selecting.
    selecting: bool,
    /// The scrolling of a multiline field taller than it may grow.
    scroll: ScrollHandle,
    /// Whether the cursor moved or the text changed since the last paint: the field then scrolls to the cursor.
    follow_cursor: bool,
    /// A code to type exactly: larger, in monospace.
    code: bool,
    /// Drawn without a box of its own, in a box of the screen's (the palette's search box).
    bare: bool,
    /// The message box: drawn without a box of its own, a little larger.
    prompt: bool,
    /// A file editor, with the chosen line wrapping.
    editor_wrap: Option<bool>,
    /// Enter puts in a line break, and Ctrl+Enter (⌘+Enter) sends.
    send_with_modifier: bool,
    /// The screen shows a list over the field: ↑↓, Tab, Enter and Esc go to it.
    intercept: bool,
}

/// The lines of a field as painted: one for each line of its text, wrapped to the field's width.
struct Layout {
    lines: Vec<WrappedLine>,
    origin: Point<Pixels>,
    line_height: Pixels,
    /// Whether the placeholder was painted in place of the empty text.
    placeholder: bool,
}

impl Layout {
    fn height(&self, line: &WrappedLine) -> Pixels {
        self.line_height * (line.wrap_boundaries().len() + 1) as f32
    }

    fn total_height(&self) -> Pixels {
        if self.placeholder || self.lines.is_empty() {
            return self.line_height;
        }
        self.lines.iter().fold(px(0.), |acc, line| acc + self.height(line))
    }

    fn is_on_first_visual_line(&self, offset: usize) -> bool {
        if self.placeholder {
            return true;
        }
        self.position(offset).y < self.line_height * 0.5
    }

    fn is_on_last_visual_line(&self, offset: usize) -> bool {
        if self.placeholder {
            return true;
        }
        self.position(offset).y + self.line_height * 1.5 > self.total_height()
    }

    /// Where the UTF-8 offset is, from the origin.
    fn position(&self, offset: usize) -> Point<Pixels> {
        if self.placeholder {
            return point(px(0.), px(0.));
        }
        let mut start = 0;
        let mut y = px(0.);
        for line in &self.lines {
            let end = start + line.len();
            if offset <= end {
                let at = line
                    .position_for_index(offset - start, self.line_height)
                    .unwrap_or_default();
                return point(at.x, y + at.y);
            }
            start = end + 1;
            y += self.height(line);
        }
        point(px(0.), y)
    }

    /// The UTF-8 offset closest to a point from the origin.
    fn offset(&self, at: Point<Pixels>) -> usize {
        if self.placeholder {
            return 0;
        }
        let mut start = 0;
        let mut y = px(0.);
        let last = self.lines.len().saturating_sub(1);
        for (i, line) in self.lines.iter().enumerate() {
            let height = self.height(line);
            if at.y < y + height || i == last {
                let mut local = point(at.x, at.y - y);
                if local.y < px(0.) {
                    local.y = px(0.);
                }
                if local.y >= height {
                    local.y = height - px(1.);
                }
                let index = line
                    .closest_index_for_position(local, self.line_height)
                    .unwrap_or_else(|index| index);
                return start + index;
            }
            start += line.len() + 1;
            y += height;
        }
        0
    }
}

impl EventEmitter<InputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextInput {
    /// A field; a `multiline` one keeps line breaks, put in with Shift+Enter.
    pub fn new(multiline: bool, text: &str, placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        let mut buffer = TextBuffer::new(multiline);
        buffer.set_text(text);
        Self {
            focus: cx.focus_handle(),
            buffer,
            placeholder: placeholder.into(),
            layout: None,
            selecting: false,
            scroll: ScrollHandle::new(),
            follow_cursor: false,
            code: false,
            bare: false,
            prompt: false,
            editor_wrap: None,
            send_with_modifier: false,
            intercept: false,
        }
    }

    /// The message box of the session screen: no box of its own; Enter puts in a line break, Ctrl+Enter sends.
    pub fn prompt(mut self) -> Self {
        self.prompt = true;
        self.send_with_modifier = true;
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

    pub fn set_editor_wrap(&mut self, wrap: bool, cx: &mut Context<Self>) {
        self.editor_wrap = Some(wrap);
        if wrap {
            self.scroll.set_offset(point(px(0.), self.scroll.offset().y));
        }
        self.changed(cx);
    }

    /// Whether the keys of a list over the field go to the screen.
    pub fn set_intercept(&mut self, on: bool) {
        self.intercept = on;
    }

    /// Drawn without a box of its own.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// The field of a code to type exactly: larger, in monospace.
    pub fn code(mut self) -> Self {
        self.code = true;
        self
    }

    pub fn text(&self) -> &str {
        self.buffer.text()
    }

    /// Whether the IME is converting text not committed yet: none of it is to be sent.
    pub fn is_composing(&self) -> bool {
        self.buffer.is_composing()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.buffer.set_text(text);
        self.changed(cx);
    }

    pub fn set_text_at(&mut self, text: &str, cursor: usize, cx: &mut Context<Self>) {
        self.buffer.set_text_at(text, cursor);
        self.changed(cx);
    }

    fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let shift = modifiers.shift;
        let secondary = modifiers.secondary();
        let plain = !modifiers.modified();
        let plain_or_shift = !(Modifiers {
            shift: false,
            ..modifiers
        })
        .modified();
        let editor = self.editor_wrap.is_some();
        let at_first_line = self.layout.as_ref().map_or_else(
            || self.buffer.is_on_first_line(),
            |l| l.is_on_first_visual_line(self.buffer.cursor()),
        );
        let at_last_line = self.layout.as_ref().map_or_else(
            || self.buffer.is_on_last_line(),
            |l| l.is_on_last_visual_line(self.buffer.cursor()),
        );
        let buffer = &mut self.buffer;
        let nav = match keystroke.key.as_str() {
            _ if !self.intercept || buffer.is_composing() => None,
            "up" if plain => Some(Nav::Up),
            "down" if plain => Some(Nav::Down),
            "tab" | "enter" if plain => Some(Nav::Pick),
            "escape" if plain => Some(Nav::Close),
            _ => None,
        };
        if let Some(nav) = nav {
            cx.emit(InputEvent::Nav(nav));
            cx.stop_propagation();
            return;
        }
        let mut edited = false;
        match keystroke.key.as_str() {
            // The IME's own, if it did not take it: it would send what is still being converted.
            "enter" if buffer.is_composing() => {}
            "enter" if editor && !secondary => {
                buffer.insert("\n");
                edited = true;
            }
            "enter" if shift && buffer.is_multiline() => {
                buffer.insert("\n");
                edited = true;
            }
            "enter" if self.send_with_modifier && secondary => cx.emit(InputEvent::Submit),
            "enter" if self.send_with_modifier && buffer.is_multiline() => {
                buffer.insert("\n");
                edited = true;
            }
            "enter" => cx.emit(InputEvent::Submit),
            "tab" if editor && plain => {
                buffer.insert("\t");
                edited = true;
            }
            "tab" => cx.emit(InputEvent::Tab { back: shift }),
            "escape" if editor => {
                cx.stop_propagation();
                return;
            }
            "left" => buffer.move_left(shift),
            "right" => buffer.move_right(shift),
            "up" | "down" if buffer.is_composing() => return,
            "up" if self.prompt && plain && buffer.selected_range().is_empty() && at_first_line => {
                cx.emit(InputEvent::History(HistoryNav::Up));
                cx.stop_propagation();
                return;
            }
            "down" if self.prompt && plain && buffer.selected_range().is_empty() && at_last_line => {
                cx.emit(InputEvent::History(HistoryNav::Down));
                cx.stop_propagation();
                return;
            }
            "up" | "down" if (editor || self.prompt) && plain_or_shift => {
                if let Some(layout) = &self.layout {
                    let mut at = layout.position(buffer.cursor());
                    at.y += layout.line_height * if keystroke.key == "up" { -1. } else { 1. };
                    buffer.move_to(layout.offset(at), shift);
                } else if keystroke.key == "up" {
                    let before = &buffer.text()[..buffer.cursor()];
                    if let Some(nl) = before.rfind('\n') {
                        buffer.move_to(nl, shift);
                    }
                } else {
                    let cur = buffer.cursor();
                    let after = &buffer.text()[cur..];
                    if let Some(rel) = after.find('\n') {
                        buffer.move_to(cur + rel + 1, shift);
                    }
                }
            }
            "home" => buffer.move_home(shift),
            "end" => buffer.move_end(shift),
            "backspace" => {
                buffer.backspace();
                edited = true;
            }
            "delete" => {
                buffer.delete();
                edited = true;
            }
            "a" if secondary => buffer.select_all(),
            "c" if secondary => {
                if let Some(text) = buffer.selected_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                }
            }
            "x" if secondary => {
                if let Some(text) = buffer.cut() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                    edited = true;
                }
            }
            "v" if secondary => {
                if let Some(item) = cx.read_from_clipboard() {
                    if self.prompt {
                        let images: Vec<Image> = item
                            .entries()
                            .iter()
                            .filter_map(|entry| match entry {
                                ClipboardEntry::Image(image) if !image.bytes.is_empty() => Some(image.clone()),
                                _ => None,
                            })
                            .collect();
                        if !images.is_empty() {
                            cx.emit(InputEvent::PasteImages(images));
                            cx.stop_propagation();
                            return;
                        }
                    }
                    if let Some(text) = item.text() {
                        self.buffer.paste(&text);
                        edited = true;
                    }
                }
            }
            // A character typed: the platform gives it to the IME, or to `replace_text_in_range`.
            _ => return,
        }
        if edited {
            cx.emit(InputEvent::Edited);
        }
        cx.stop_propagation();
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.follow_cursor = true;
        cx.notify();
    }

    /// Scrolls the field so that the line whose top is at `top`, as painted now, is in view, painting it again.
    fn scroll_to(&self, at: Point<Pixels>, line_height: Pixels, window: &mut Window) {
        let view = self.scroll.bounds();
        let mut offset = self.scroll.offset();
        let before = offset;
        if at.y + line_height > view.bottom() {
            offset.y -= at.y + line_height - view.bottom() + px(8.);
        } else if at.y < view.top() {
            offset.y += view.top() - at.y + px(8.);
        }
        let lowest = -self.scroll.max_offset().height;
        if offset.y < lowest {
            offset.y = lowest;
        }
        if offset.y > px(0.) {
            offset.y = px(0.);
        }
        if self.editor_wrap == Some(false) {
            if at.x + px(8.) > view.right() {
                offset.x -= at.x + px(8.) - view.right();
            } else if at.x < view.left() {
                offset.x += view.left() - at.x + px(8.);
            }
            offset.x = offset.x.clamp(-self.scroll.max_offset().width, px(0.));
        }
        if offset != before {
            self.scroll.set_offset(offset);
            window.on_next_frame(|window, _| window.refresh());
        }
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        self.selecting = true;
        self.mouse_to(event.position, event.modifiers.shift, cx);
    }

    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.selecting {
            self.mouse_to(event.position, true, cx);
        }
    }

    fn mouse_to(&mut self, position: Point<Pixels>, extend: bool, cx: &mut Context<Self>) {
        if let Some(layout) = &self.layout {
            let offset = layout.offset(position - layout.origin);
            self.buffer.move_to(offset, extend);
            self.changed(cx);
        }
    }

    /// The text to paint, and how each part of it looks: the selection on the accent's ground, the IME's text being
    /// composed underlined.
    fn runs(&self, window: &Window) -> (SharedString, Vec<TextRun>, bool) {
        let style = window.text_style();
        let run = |len: usize, color: u32| TextRun {
            len,
            font: style.font(),
            color: rgb(color).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let text = self.buffer.text();
        if text.is_empty() {
            let placeholder = self.placeholder.clone();
            let runs = vec![run(placeholder.len(), SUBTLE_FG)];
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
                let mut run = run(end - start, FOREGROUND);
                if selected.start <= start && end <= selected.end {
                    run.background_color = Some(rgba(0xffffff33).into());
                }
                if marked.as_ref().is_some_and(|m| m.start <= start && end <= m.end) {
                    run.underline = Some(UnderlineStyle {
                        color: Some(rgb(FOREGROUND).into()),
                        thickness: px(1.),
                        wavy: false,
                    });
                }
                run
            })
            .collect();
        (text.to_owned().into(), runs, false)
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
        self.changed(cx);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buffer.replace_text_in_range(range_utf16, text);
        cx.emit(InputEvent::Edited);
        self.changed(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.buffer
            .replace_and_mark_text_in_range(range_utf16, new_text, new_selected_range_utf16);
        cx.emit(InputEvent::Edited);
        self.changed(cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _element_bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let range = self.buffer.range_from_utf16(&range_utf16);
        let start = layout.position(range.start);
        let end = layout.position(range.end);
        let width = if end.y == start.y && end.x > start.x {
            end.x - start.x
        } else {
            px(2.)
        };
        Some(Bounds::new(layout.origin + start, size(width, layout.line_height)))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let layout = self.layout.as_ref()?;
        let offset = layout.offset(point - layout.origin);
        Some(self.buffer.offset_to_utf16(offset))
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let multiline = self.buffer.is_multiline();
        div()
            .id(ElementId::from(("text-input", cx.entity_id().as_u64() as usize)))
            .key_context("TextInput")
            .track_focus(&self.focus)
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(|this, event, _, cx| this.key_down(event, cx)))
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
            .border_color(if focused { border_hover() } else { input_border() })
            .bg(rgb(BACKGROUND))
            .text_color(rgb(FOREGROUND))
            .text_sm()
            .when(self.code, |b| b.text_lg().font_family(MONO))
            .when(self.bare, |b| {
                b.px_0().border_0().bg(gpui::transparent_black()).text_base()
            })
            .when(self.prompt, |b| {
                b.px(px(12.))
                    .py(px(8.))
                    .border_0()
                    .bg(gpui::transparent_black())
                    .text_size(px(15.))
                    .line_height(px(24.))
            })
            .when(multiline, |b| {
                b.max_h(px(if self.prompt { 200. } else { 160. }))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
            })
            .when_some(self.editor_wrap, |b, wrap| {
                b.max_h(px(480.))
                    .min_h(px(180.))
                    .font_family(MONO)
                    .text_xs()
                    .line_height(px(20.))
                    .when(!wrap, |b| b.overflow_x_scroll())
            })
            .child(TextElement { input: cx.entity() })
    }
}

/// The field's text, selection and cursor, painted where the field gives the IME its input.
struct TextElement {
    input: Entity<TextInput>,
}

struct Prepaint {
    lines: Vec<WrappedLine>,
    cursor: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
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
        let (text, runs, _) = input.runs(window);
        let wrap = input.editor_wrap != Some(false);
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let mut style = Style::default();
        if wrap {
            style.size.width = relative(1.).into();
        }
        let layout = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                _ => None,
            });
            let lines = window
                .text_system()
                .shape_text(text.clone(), font_size, &runs, width.filter(|_| wrap), None)
                .unwrap_or_default();
            let rows: usize = lines.iter().map(|line| line.wrap_boundaries().len() + 1).sum();
            let content_width = if wrap {
                width.unwrap_or_default()
            } else {
                lines.iter().map(|line| line.width()).max().unwrap_or_default() + px(2.)
            };
            size(content_width, line_height * rows.max(1) as f32)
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
        let (text, runs, placeholder) = input.runs(window);
        let font_size = window.text_style().font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let lines = window
            .text_system()
            .shape_text(
                text,
                font_size,
                &runs,
                (input.editor_wrap != Some(false)).then_some(bounds.size.width),
                None,
            )
            .map(|lines| lines.into_vec())
            .unwrap_or_default();
        let layout = Layout {
            lines: lines.clone(),
            origin: bounds.origin,
            line_height,
            placeholder,
        };
        let cursor = input.buffer.selected_range().is_empty().then(|| {
            let at = layout.position(input.buffer.cursor());
            fill(
                Bounds::new(bounds.origin + at, size(px(1.5), line_height)),
                rgb(FOREGROUND),
            )
        });
        Prepaint { lines, cursor }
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
        let mut y = bounds.origin.y;
        for line in &prepaint.lines {
            let origin = point(bounds.origin.x, y);
            line.paint_background(origin, line_height, TextAlign::Left, None, window, cx)
                .ok();
            line.paint(origin, line_height, TextAlign::Left, None, window, cx).ok();
            y += line_height * (line.wrap_boundaries().len() + 1) as f32;
        }
        if focus.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        let placeholder = self.input.read(cx).buffer.text().is_empty();
        let layout = Layout {
            lines: std::mem::take(&mut prepaint.lines),
            origin: bounds.origin,
            line_height,
            placeholder,
        };
        self.input.update(cx, |input, _| {
            if std::mem::take(&mut input.follow_cursor) && input.buffer.is_multiline() {
                let at = bounds.origin + layout.position(input.buffer.cursor());
                input.scroll_to(at, line_height, window);
            }
            input.layout = Some(layout);
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Application, Keystroke};

    use super::*;

    fn key(keystroke: &str) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke::parse(keystroke).unwrap(),
            is_held: false,
        }
    }

    fn with_editor(test: impl FnOnce(&mut TextInput, &mut Context<TextInput>) + 'static) {
        Application::headless().run(|cx| {
            let editor = cx.new(|cx| TextInput::editor("text", true, cx));
            editor.update(cx, test);
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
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

    fn with_prompt(
        text: &str,
        test: impl FnOnce(Entity<TextInput>, &mut App, std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>) + 'static,
    ) {
        let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::<&'static str>::new()));
        let text = text.to_owned();
        Application::headless().run(move |cx| {
            let prompt = cx.new(|cx| TextInput::new(true, &text, "", cx).prompt());
            let log = events.clone();
            cx.subscribe(&prompt, move |_, event: &InputEvent, _| {
                let tag = match event {
                    InputEvent::History(HistoryNav::Up) => "history-up",
                    InputEvent::History(HistoryNav::Down) => "history-down",
                    InputEvent::Nav(Nav::Up) => "nav-up",
                    InputEvent::Nav(Nav::Down) => "nav-down",
                    InputEvent::Edited => "edited",
                    _ => "other",
                };
                log.borrow_mut().push(tag);
            })
            .detach();
            test(prompt, cx, events);
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn prompt_arrows_recall_history_only_on_boundary_lines() {
        with_prompt("line1\nline2\nline3", |prompt, cx, events| {
            // Cursor starts at end (last line): Down recalls history, Up moves up within text.
            prompt.update(cx, |p, cx| p.key_down(&key("down"), cx));
            assert_eq!(*events.borrow(), vec!["history-down"]);

            events.borrow_mut().clear();
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert!(
                events.borrow().is_empty(),
                "middle line up must move cursor, not recall"
            );

            // One more Up reaches first line; next Up triggers history recall.
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert!(events.borrow().is_empty());
            prompt.update(cx, |p, cx| p.key_down(&key("up"), cx));
            assert_eq!(*events.borrow(), vec!["history-up"]);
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
}

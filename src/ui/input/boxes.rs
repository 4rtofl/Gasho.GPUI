// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A registration code typed a character a box, as gasho-web's `components/ui/otp-input.tsx` (EasyUI's OTP Input,
//! changed for Gasho's codes). Here the boxes are one field: its selection is the character of the box the keys are in,
//! so that what is typed replaces it, as each box of gasho-web selects its character as it is focused. A box past the
//! characters typed is not reached: gasho-web's would show what is typed in the first empty box all the same.

use gasho_gpui::hub::code_chars;
use gpui::{
    AnyElement, Context, CursorStyle, ElementId, ElementInputHandler, FontWeight, KeyDownEvent, MouseButton, Window,
    canvas, div, prelude::*, px, rgba,
};

use super::{InputEvent, TextInput};
use crate::ui::theme::{BACKGROUND, FOREGROUND, MONO, MUTED_FG, RADIUS_LG, TwText, border, border_hover};

impl TextInput {
    /// The boxes of a registration code, `groups` of them with a "-" between two groups (gasho-web's `OtpInput`): the
    /// characters of the Gasho server's `codeAlphabet` alone, in capitals; a paste fills them from the first.
    pub fn boxes(mut self, groups: &'static [usize]) -> Self {
        self.boxes = Some(groups);
        self.buffer.set_max_chars(groups.iter().sum());
        self
    }

    fn box_count(&self) -> usize {
        self.boxes.map_or(0, |groups| groups.iter().sum())
    }

    /// The box the keys are in: that of the character selected, or the first empty one.
    pub(in crate::ui) fn box_at(&self) -> usize {
        self.buffer
            .selected_range()
            .start
            .min(self.box_count().saturating_sub(1))
    }

    /// Selects the character of the box the keys are in, or puts the cursor after the last one when that box is empty.
    fn fit_box(&mut self) {
        let at = self.box_at();
        if at < self.buffer.text().len() {
            self.buffer.select(at..at + 1, false);
        } else {
            self.buffer.move_to(at, false);
        }
    }

    /// What is typed, committed by the IME or filled in by the platform: a character replaces the box's and goes on to
    /// the next box; more fill the boxes from the first, as a paste does. What the code has none of is left out.
    pub(super) fn type_in_boxes(&mut self, text: &str, cx: &mut Context<Self>) {
        let typed = code_chars(text);
        if typed.chars().count() > 1 {
            return self.fill_boxes(&typed, cx);
        }
        if typed.is_empty() {
            return;
        }
        let before = self.buffer.version();
        self.buffer.replace_text_in_range(None, &typed);
        self.boxes_changed(before, cx);
    }

    fn fill_boxes(&mut self, text: &str, cx: &mut Context<Self>) {
        let got = code_chars(text);
        if got.is_empty() {
            return;
        }
        let before = self.buffer.version();
        self.buffer.select_all();
        self.buffer.paste(&got);
        self.boxes_changed(before, cx);
    }

    fn boxes_changed(&mut self, before: u64, cx: &mut Context<Self>) {
        self.fit_box();
        if self.buffer.version() != before {
            self.layout = None;
            cx.emit(InputEvent::Edited);
        }
        self.changed(cx);
    }

    /// Takes Backspace, the arrows and Tab among the boxes, as gasho-web's, and a paste: true where it did. The other
    /// keys go on as in any field.
    pub(super) fn box_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let key = &event.keystroke;
        let m = key.modifiers;
        let plain = !m.modified();
        let shift_only = m.shift && !(m.control || m.alt || m.platform || m.function);
        let at = self.box_at();
        let last = self.box_count().saturating_sub(1);
        let before = self.buffer.version();
        match key.key.as_str() {
            // The box's character, or that of the box before as the box is empty.
            "backspace" if plain => self.buffer.backspace(),
            "left" if plain && at > 0 => self.buffer.move_to(at - 1, false),
            "right" if plain && at < last => self.buffer.move_to(at + 1, false),
            // Each box is a field of its own to Tab.
            "tab" if plain && at < last && at < self.buffer.text().len() => self.buffer.move_to(at + 1, false),
            "tab" if shift_only && at > 0 => self.buffer.move_to(at - 1, false),
            "v" if m.secondary(cx) && !m.shift => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.fill_boxes(&text, cx);
                }
            }
            _ => return false,
        }
        self.boxes_changed(before, cx);
        cx.stop_propagation();
        true
    }

    /// The boxes in place of the field's line: the box the keys are in has a focused field's border, and its character
    /// on the selection's ground, or the cursor as it is empty.
    pub(super) fn render_boxes(
        &mut self,
        groups: &'static [usize],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.fit_box();
        let keyed = self.focus.is_focused(window).then(|| self.box_at());
        let text = self.buffer.text().to_owned();
        let mut row = div()
            .id(ElementId::from(("code-boxes", cx.entity_id().as_u64() as usize)))
            .key_context("TextInput")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .relative()
            .w_full()
            .flex()
            .items_center()
            .gap(px(6.));
        let mut first = 0;
        for (group, &size) in groups.iter().enumerate() {
            if group > 0 {
                row = row.child(
                    div()
                        .flex_none()
                        .font_family(MONO)
                        .tw_text_lg()
                        .text_color(MUTED_FG())
                        .child("-"),
                );
            }
            for at in first..first + size {
                row = row.child(code_box(at, text.get(at..at + 1), keyed == Some(at), cx));
            }
            first += size;
        }
        let input = cx.entity();
        let focus = self.focus.clone();
        // Where the IME and the platform give what is typed: the boxes draw no line of text to give it from.
        row.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, cx| window.handle_input(&focus, ElementInputHandler::new(bounds, input), cx),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
    }
}

/// The box `at` (`h-12 flex-1 rounded-lg border border-border bg-background text-center font-mono text-lg
/// font-medium focus:border-border-hover`), with its character; `keyed`: the keys are in it.
fn code_box(at: usize, character: Option<&str>, keyed: bool, cx: &mut Context<TextInput>) -> impl IntoElement {
    div()
        .id(("code-box", at))
        .h(px(48.))
        .w_0()
        .min_w_0()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(if keyed { border_hover() } else { border() })
        .bg(BACKGROUND())
        .font_family(MONO)
        .tw_text_lg()
        .font_weight(FontWeight::MEDIUM)
        .text_color(FOREGROUND())
        .cursor(CursorStyle::IBeam)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |input, _, window, cx| {
                window.focus(&input.focus, cx);
                input.buffer.move_to(at, false);
                input.fit_box();
                input.changed(cx);
            }),
        )
        .children(character.map(|c| div().when(keyed, |c| c.bg(rgba(0xffffff33))).child(c.to_owned())))
        .when(keyed && character.is_none(), |b| {
            b.child(div().w(px(1.5)).h(px(28.)).bg(FOREGROUND()))
        })
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text in the Viewer, shown as the file panel shows one: its Markdown drawn, or its lines with their numbers, picked
//! out with the mouse and copied, wrapped or not as the panel's are. The text of a mail (`mail_pane.rs`) is its lines.

use std::ops::Range;

use gasho_gpui::file_text::is_markdown;
use gpui::{
    AnyElement, App, ClipboardItem, Context, CursorStyle, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use super::super::conversation_pick::TextPicks;
use super::super::detail::markdown_body;
use super::super::files_panel::{
    Files, LINE_HEIGHT, MAX_NUMBERED_LINES, Shown, TEXT_SIZE, gutter_width, line_number, sideways,
};
use super::super::lazy_rows::lazy_rows;
use super::super::pick_text::Pick;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::MONO;
use super::super::{Detail, Root};

pub(super) struct TextPane {
    shown: Shown,
    /// What is picked of the text, to be copied: of its lines, and of them wrapped, which can be other pieces of it.
    picks: [Pick; 2],
    /// What is picked of the Markdown drawn, to be copied.
    markdown_picks: TextPicks,
    /// Takes Ctrl+C once the text is clicked.
    focus: FocusHandle,
    scroll: ScrollHandle,
}

impl TextPane {
    pub(super) fn new(text: &str, cx: &App) -> Self {
        Self {
            shown: Shown::new(text),
            picks: Default::default(),
            markdown_picks: TextPicks::default(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Whether the text pressed has the keys, which copy what is picked of it.
    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// The text in one piece, as the panel shows one of too many lines to number, wrapped.
    fn whole(&self, wrap: bool) -> bool {
        wrap && self.shown.line_count > MAX_NUMBERED_LINES
    }

    /// The pieces of the text a pick is made of.
    fn pieces(&self, wrap: bool) -> Vec<SharedString> {
        if self.whole(wrap) {
            vec![self.shown.text.clone()]
        } else {
            self.shown.lines().lines.clone()
        }
    }

    /// The text of the file `name`, as `files`, the panel's, are left to be shown.
    pub(super) fn render(
        &self,
        name: &str,
        files: &Files,
        detail: &Detail,
        cx: &Context<Root>,
    ) -> impl IntoElement + use<> {
        let text = if is_markdown(name) && !files.source {
            self.markdown_picks.forget_drawn();
            div()
                .min_w_0()
                .px_4()
                .py_3()
                .track_focus(&self.focus)
                .child(markdown_body(
                    "file-viewer",
                    self.shown.markdown(&self.shown.text),
                    detail,
                    1.,
                    &self.markdown_picks,
                    cx,
                ))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        this.let_go_of_text(cx);
                        if let Some(pane) = this.viewed_text() {
                            window.focus(&pane.focus, cx);
                            pane.markdown_picks
                                .press(event.position, event.modifiers.shift, event.click_count);
                            cx.notify();
                        }
                    }),
                )
                .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if event.button == MouseButton::Left && this.viewed_text().is_some_and(|p| p.markdown_picks.clear())
                    {
                        cx.notify();
                    }
                }))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| this.viewed_markdown_key(event, cx)))
                .child(self.markdown_picks.over(self.scroll.clone()))
                .into_any_element()
        } else {
            self.markdown_picks.clear();
            self.lines(files.wrap, true, cx)
        };
        div()
            .id("file-viewer-text")
            .debug_selector(|| "file-viewer-text".into())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.scroll)
            .child(text)
            .scrollbars()
            .handle(&self.scroll)
    }

    /// The text of a mail, which scrolls with what is said above it: wrapped, and its lines without their numbers.
    pub(super) fn body(&self, cx: &Context<Root>) -> AnyElement {
        self.lines(true, false, cx)
    }

    /// The lines of the text, with their numbers (`numbered`) unless there are too many of them.
    fn lines(&self, wrap: bool, numbered: bool, cx: &Context<Root>) -> AnyElement {
        let at = usize::from(wrap);
        let pick = &self.picks[at];
        let pieces = if self.whole(wrap) {
            1
        } else {
            self.shown.lines().lines.len()
        };
        let view = div()
            .id("file-viewer-lines")
            .debug_selector(|| "file-viewer-lines".into())
            .track_focus(&self.focus)
            .relative()
            .min_w_0()
            .py_2()
            .text_size(px(TEXT_SIZE))
            .font_family(MONO)
            .line_height(px(LINE_HEIGHT))
            .cursor(CursorStyle::IBeam)
            .when(!wrap, |b| b.whitespace_nowrap())
            .child(pick.frame(pieces))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    if let Some(pane) = this.viewed_text() {
                        window.focus(&pane.focus, cx);
                        pane.picks[at].press(event.position, event.modifiers.shift, event.click_count);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                let Some(pane) = this.viewed_text() else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    pane.picks[at].release();
                } else if pane.picks[at].drag(event.position) {
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| this.viewed_text_key(event, wrap, cx)));
        if self.whole(wrap) {
            return view
                .px(px(if numbered { 12. } else { 16. }))
                .child(pick.piece(0, self.shown.text.clone()))
                .into_any_element();
        }
        let lines = self.shown.lines();
        let numbered = numbered && self.shown.line_count <= MAX_NUMBERED_LINES;
        let gutter = gutter_width(lines.lines.len());
        if wrap {
            // Wrapped, a line takes as many rows as it needs, and its number stays beside it.
            return view
                .flex()
                .flex_col()
                .children(lines.lines.iter().enumerate().map(|(i, line)| {
                    div()
                        .flex()
                        .min_h(px(LINE_HEIGHT))
                        .when(numbered, |b| b.child(line_number(i, gutter)))
                        .when(!numbered, |b| b.pl_4())
                        .child(div().flex_1().min_w_0().pr_4().child(pick.piece(i, line.clone())))
                }))
                .into_any_element();
        }
        // The numbers apart from the lines, which scroll sideways under none of them.
        let numbers = numbered.then(|| {
            div()
                .flex_none()
                .w(px(gutter))
                .child(lazy_rows(lines.lines.len(), move |rows, _, _| {
                    rows.map(|i| line_number(i, gutter).into_any_element()).collect()
                }))
        });
        let widest = lines.clone();
        view.flex()
            .children(numbers)
            .child(
                sideways("file-viewer-sideways").flex_1().child(
                    lazy_rows(
                        lines.lines.len(),
                        cx.processor(move |root: &mut Root, rows: Range<usize>, _, _| {
                            root.viewed_text()
                                .map(|pane| pane.rows(rows, numbered))
                                .unwrap_or_default()
                        }),
                    )
                    .width_from(move |window, _| widest.widest(window)),
                ),
            )
            .into_any_element()
    }

    /// The lines `rows`, beside their numbers (`numbered`) or in the box's padding.
    fn rows(&self, rows: Range<usize>, numbered: bool) -> Vec<AnyElement> {
        let lines = self.shown.lines();
        rows.filter_map(|i| {
            let line = lines.lines.get(i)?.clone();
            Some(
                div()
                    .min_h(px(LINE_HEIGHT))
                    .when(numbered, |b| b.pr_4())
                    .when(!numbered, |b| b.px_3())
                    .child(self.picks[0].piece(i, line))
                    .into_any_element(),
            )
        })
        .collect()
    }
}

impl Root {
    /// Ctrl+C (⌘C) copies what is picked of the Markdown drawn.
    fn viewed_markdown_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key != "c" || !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        let Some(pane) = self.viewed_text() else {
            return;
        };
        if let Some(text) = pane.markdown_picks.text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        cx.stop_propagation();
    }

    /// Ctrl+C (⌘C) copies what is picked of the text, and Ctrl+A (⌘A) picks all of it.
    fn viewed_text_key(&mut self, event: &KeyDownEvent, wrap: bool, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        let Some(pane) = self.viewed_text() else {
            return;
        };
        let pieces = pane.pieces(wrap);
        let pick = &mut pane.picks[usize::from(wrap)];
        match event.keystroke.key.as_str() {
            "c" => {
                if let Some(text) = pick.text(&pieces) {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "a" => {
                pick.all(&pieces);
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

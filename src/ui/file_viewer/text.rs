// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text in the Viewer, shown as the file panel shows one: its Markdown drawn, or its lines with their numbers, picked
//! out with the mouse and copied, wrapped or not as the panel's are. The text of a mail (`mail_pane.rs`) is its lines.

use std::ops::Range;

use gasho_gpui::file_text::is_markdown;
use gpui::{
    AnyElement, App, Context, CursorStyle, FocusHandle, Keystroke, MouseButton, MouseDownEvent, Pixels, Point,
    ScrollHandle, SharedString, Window, div, point, prelude::*, px,
};

use super::super::conversation_pick::TextPicks;
use super::super::detail::markdown_body_on_viewer;
use super::super::files_panel::{
    Files, LINE_HEIGHT, MAX_NUMBERED_LINES, Shown, TEXT_SIZE, follow_pick, gutter_width, line_number, sideways,
};
use super::super::lazy_rows::lazy_rows;
use super::super::pick_text::Pick;
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::theme::MONO;
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, reading};

/// How far an arrow scrolls the text, a list or the pages, and how much of what is seen of it Page Down does, as Chromium.
pub(super) const ARROW: f32 = 40.;
pub(super) const PAGE: f32 = 0.875;

/// What the ids of the Markdown drawn begin with, those of its links and its code among them.
const MARKDOWN: &str = "file-viewer";

/// Whether the text of the file `name` is drawn as Markdown, as `files`, the panel's, are left to be shown.
pub(super) fn draws_markdown(name: &str, files: &Files) -> bool {
    is_markdown(name) && !files.source
}

pub(super) struct TextPane {
    shown: Shown,
    /// What is picked of the text, to be copied: of its lines, and of them wrapped, which can be other pieces of it.
    pub(super) picks: [Pick; 2],
    /// What is picked of the Markdown drawn, to be copied.
    markdown_picks: TextPicks,
    /// Has the keys once the text is pressed, for Space to scroll it and press no button.
    focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    /// The text of a mail, which is wrapped whichever way the panel's is left.
    of_mail: bool,
}

/// Scrolls what `scroll` does as `key` does a page in a browser: whether it is a key that does.
pub(super) fn scroll_by(scroll: &ScrollHandle, key: &str) -> bool {
    let (at, end) = (scroll.offset(), scroll.max_offset().y);
    let page = scroll.bounds().size.height * PAGE;
    let y = match key {
        "up" => at.y + px(ARROW),
        "down" => at.y - px(ARROW),
        "pageup" => at.y + page,
        "pagedown" => at.y - page,
        "home" => px(0.),
        "end" => -end,
        _ => return false,
    };
    scroll.set_offset(point(at.x, y.clamp(-end, px(0.))));
    true
}

/// Scrolls what `scroll` does as `keystroke` does a page in a browser: whether it is one that does. Space is none while
/// it presses the button that has the focus (`on_button`).
pub(super) fn scroll_by_keystroke(scroll: &ScrollHandle, keystroke: &Keystroke, on_button: bool) -> bool {
    let modifiers = keystroke.modifiers;
    match keystroke.key.as_str() {
        "space" if on_button || modifiers.control || modifiers.alt || modifiers.platform => false,
        "space" => scroll_by(scroll, if modifiers.shift { "pageup" } else { "pagedown" }),
        key => !modifiers.modified() && scroll_by(scroll, key),
    }
}

impl TextPane {
    pub(super) fn new(text: &str, cx: &App) -> Self {
        Self {
            shown: Shown::new(text),
            picks: Default::default(),
            markdown_picks: TextPicks::default(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            of_mail: false,
        }
    }

    /// The text of a mail, which `scroll` scrolls with what is said above it.
    pub(super) fn of_mail(text: &str, scroll: ScrollHandle, cx: &App) -> Self {
        Self {
            scroll,
            of_mail: true,
            ..Self::new(text, cx)
        }
    }

    /// Whether the text is wrapped, when the panel's is left so or not (`wrap`).
    pub(super) fn wrapped(&self, wrap: bool) -> bool {
        wrap || self.of_mail
    }

    /// Whether the text pressed has the keys.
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

    /// What is picked of the text, drawn as Markdown (`markdown`) or its lines.
    pub(super) fn picked(&self, markdown: bool, wrap: bool) -> Option<String> {
        if markdown {
            self.markdown_picks.text()
        } else {
            self.picks[usize::from(wrap)].text(&self.pieces(wrap))
        }
    }

    fn pick_all(&mut self, markdown: bool, wrap: bool) {
        if markdown {
            self.markdown_picks.all();
        } else {
            let pieces = self.pieces(wrap);
            self.picks[usize::from(wrap)].all(&pieces);
        }
    }

    /// Whether `at`, out of the text, is on the scrollbar beside it.
    fn on_scrollbar(&self, at: Point<Pixels>) -> bool {
        let frame = self.scroll.bounds();
        frame.contains(&at) && at.x >= frame.right() - px(THICKNESS)
    }

    /// The text of the file `name`, as `files`, the panel's, are left to be shown.
    pub(super) fn render(
        &self,
        name: &str,
        files: &Files,
        detail: &Detail,
        cx: &Context<Root>,
    ) -> impl IntoElement + use<> {
        let text = if draws_markdown(name, files) {
            self.markdown_picks.forget_drawn();
            div()
                .min_w_0()
                .px_4()
                .py_3()
                .track_focus(&self.focus)
                .child(markdown_body_on_viewer(
                    MARKDOWN,
                    self.shown.markdown(&self.shown.text),
                    detail,
                    &self.markdown_picks,
                    &self.scroll,
                    cx,
                ))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        this.let_go_of_text(cx);
                        if let Some(pane) = this.viewed_text(cx) {
                            window.focus(&pane.focus, cx);
                            pane.markdown_picks
                                .press(event.position, event.modifiers.shift, event.click_count);
                            cx.notify();
                        }
                    }),
                )
                .on_mouse_down_out(cx.listener(Root::press_out_of_viewed_text))
                .child(self.markdown_picks.over(self.scroll.clone()))
                .into_any_element()
        } else {
            self.markdown_picks.clear();
            reading::left_to_right(self.lines(files.wrap, true, cx))
        };
        div()
            .id("file-viewer-text")
            .debug_selector(|| "file-viewer-text".into())
            .flex_1()
            .min_h_0()
            .scroll_down()
            .restrict_scroll_to_axis()
            .track_scroll(&self.scroll)
            // The text's own bounds go on, over and under the frame it is scrolled in: a press there is out of them too.
            .on_mouse_down_out(cx.listener(Root::press_out_of_viewed_text))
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
                    this.let_go_of_text(cx);
                    if let Some(pane) = this.viewed_text(cx) {
                        window.focus(&pane.focus, cx);
                        pane.picks[at].press(event.position, event.modifiers.shift, event.click_count);
                        cx.notify();
                    }
                }),
            );
        let follow = follow_pick(
            |root, cx, with| {
                let wrap = root.dock.read(cx).files.wrap;
                root.viewed_text(cx).is_some_and(|pane| {
                    let at = usize::from(pane.wrapped(wrap));
                    with(&mut pane.picks[at], &pane.scroll)
                })
            },
            cx,
        );
        if self.whole(wrap) {
            return view
                .px(px(if numbered { 12. } else { 16. }))
                .child(pick.piece(0, self.shown.text.clone()))
                .child(follow)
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
                .child(follow)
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
                        cx.processor(move |root: &mut Root, rows: Range<usize>, _, cx| {
                            root.viewed_text(cx)
                                .map(|pane| pane.rows(rows, numbered))
                                .unwrap_or_default()
                        }),
                    )
                    .width_from(move |window, _| widest.widest(window)),
                ),
            )
            .child(follow)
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
    /// A press out of the Markdown lets go of what is picked of it, but not one of the scrollbar beside it.
    fn press_out_of_viewed_text(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == MouseButton::Left
            && (self.viewed_text(cx))
                .is_some_and(|pane| !pane.on_scrollbar(event.position) && pane.markdown_picks.clear())
        {
            cx.notify();
        }
    }

    /// Whether `key` presses the control of the Viewer that has the focus: Enter any, Space no link and no code.
    pub(super) fn presses_in_viewer(&self, key: &str, window: &Window) -> bool {
        let on = (self.detail_ref()).and_then(|detail| detail.viewer_stops.focused_id(window));
        on.is_some_and(|id| key == "enter" || (key == "space" && !id.starts_with(MARKDOWN)))
    }

    /// The keys that scroll a page in a browser scroll the text, and Ctrl+A (⌘A) picks all of it, whatever of the Viewer
    /// has the focus: whether `keystroke` was one of them.
    pub(in crate::ui) fn viewed_text_key(
        &mut self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(detail) = self.detail_ref() else {
            return false;
        };
        // Under an image of the file that holds it, it is not seen.
        if detail.file_viewing.image.is_some() {
            return false;
        }
        let on_button = self.presses_in_viewer("space", window);
        let files = &self.dock.read(cx).files;
        let markdown = (detail.file_viewing.open.as_ref()).is_some_and(|v| draws_markdown(&v.name, files));
        let wrap = files.wrap;
        let Some(pane) = self.viewed_text(cx) else {
            return false;
        };
        let wrap = pane.wrapped(wrap);
        let modifiers = keystroke.modifiers;
        let taken = match keystroke.key.as_str() {
            "a" if modifiers.secondary(cx) && !modifiers.alt && !modifiers.shift => {
                pane.pick_all(markdown, wrap);
                true
            }
            _ => scroll_by_keystroke(&pane.scroll, keystroke, on_button),
        };
        if taken {
            cx.notify();
        }
        taken
    }
}

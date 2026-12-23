// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The menu a long press on a field opens on a device used by touch (4rtofl/Gasho.GPUI#829), in place of the browser's
//! own, which the field, drawn by the app, has not: 「貼り付け」「コピー」「切り取り」「すべて選択」.

use gpui::{Anchor, AnyElement, ClickEvent, anchored, deferred};

use super::super::theme::TwShadow;
use super::super::touch;
use super::*;

/// Over all a field can be in, the palette too.
const PRIORITY: usize = super::super::palette::PRIORITY + 1;

/// What an item of the menu does.
type Act = fn(&mut TextInput, &mut Context<TextInput>);

impl TextInput {
    /// `field`, the field as drawn, opening its menu as it is pressed long, on a device used by touch.
    pub(super) fn held(&self, field: AnyElement, cx: &Context<Self>) -> AnyElement {
        if !touch::on() || self.read_only {
            return field;
        }
        let around = div().w_full().min_w_0().min_h_0().flex().flex_col().child(field);
        touch::held(
            around,
            cx.listener(|this, at: &Point<Pixels>, window, cx| {
                window.focus(&this.focus, cx);
                this.touch_menu = Some(*at);
                cx.notify();
            }),
        )
        .children(self.touch_menu.map(|at| self.menu(at, cx)))
        .into_any_element()
    }

    /// The menu over the finger, at `at`.
    fn menu(&self, at: Point<Pixels>, cx: &Context<Self>) -> impl IntoElement + use<> {
        // A password's text is not copied, as a browser keeps it.
        let copies = !self.masked && !self.buffer.selected_range().is_empty();
        let items: [(&'static str, &'static str, bool, Act); 4] = [
            ("input-menu-paste", "貼り付け", true, Self::paste_held),
            ("input-menu-copy", "コピー", copies, Self::copy_held),
            ("input-menu-cut", "切り取り", copies, Self::cut_held),
            // It stays open, for what is selected to be copied.
            (
                "input-menu-select-all",
                "すべて選択",
                !self.buffer.text().is_empty(),
                Self::select_all,
            ),
        ];
        let items = items.map(|(id, label, enabled, act)| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .px(px(10.))
                .py(px(8.))
                .rounded(px(RADIUS_LG))
                .when(!enabled, |b| b.opacity(0.4))
                .when(enabled, |b| {
                    b.cursor_pointer()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| act(this, cx)))
                })
                .child(label)
        });
        let menu = div()
            .id("input-menu")
            .debug_selector(|| "input-menu".into())
            .occlude()
            .min_w(px(160.))
            .p(px(6.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(SURFACE())
            .shadow(TwShadow::Xl.layers())
            .tw_text_sm()
            .text_color(FOREGROUND())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_touch_menu(cx)))
            .children(items);
        deferred(
            anchored()
                .anchor(Anchor::BottomLeft)
                .position(at)
                .child(touch::fit(menu, 8.)),
        )
        .with_priority(PRIORITY)
    }

    fn close_touch_menu(&mut self, cx: &mut Context<Self>) {
        self.touch_menu = None;
        cx.notify();
    }

    /// Reads the clipboard as a browser gives it, once the user lets it, and puts it where the cursor is.
    fn paste_held(&mut self, cx: &mut Context<Self>) {
        self.close_touch_menu(cx);
        let read = cx.read_from_clipboard_async();
        cx.spawn(async move |this, cx| {
            // Refused, the browser has said so itself.
            if let Ok(Some(item)) = read.await {
                this.update(cx, |this, cx| this.paste_item(item, cx)).ok();
            }
        })
        .detach();
    }

    /// As Ctrl+V pastes it.
    fn paste_item(&mut self, item: ClipboardItem, cx: &mut Context<Self>) {
        if self.prompt {
            let paths = pasted_paths(&item);
            if !paths.is_empty() {
                cx.emit(InputEvent::PastePaths(RefCell::new(paths)));
                return;
            }
            if pastes_images(&item) {
                cx.emit(InputEvent::PasteImages(RefCell::new(clipboard_images(item))));
                return;
            }
        }
        if let Some(text) = item.text() {
            self.buffer.paste(&text);
            self.edited_held(cx);
        }
    }

    fn copy_held(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.buffer.selected_text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        }
        self.close_touch_menu(cx);
    }

    fn cut_held(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.buffer.cut() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.edited_held(cx);
        }
        self.close_touch_menu(cx);
    }

    fn edited_held(&mut self, cx: &mut Context<Self>) {
        self.layout = None;
        self.visual_line = None;
        cx.emit(InputEvent::Edited);
        self.changed(cx);
    }
}

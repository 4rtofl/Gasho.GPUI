// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The menu a long press on a field opens on a device used by touch (4rtofl/Gasho.GPUI#829), in place of the browser's
//! own, which the field, drawn by the app, has not: 「貼り付け」「コピー」「切り取り」「すべて選択」.

use gpui::AnyElement;

use super::super::touch;
use super::super::touch::menu::{Act, Item, Opened};
use super::*;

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
                this.touch_menu = Some(Opened::new(*at));
                cx.notify();
            }),
        )
        .children(self.touch_menu.and_then(Opened::at).map(|at| self.menu(at, cx)))
        .into_any_element()
    }

    /// The menu over the finger, at `at`.
    fn menu(&self, at: Point<Pixels>, cx: &Context<Self>) -> AnyElement {
        // A password's text is not copied, as a browser keeps it.
        let copies = !self.masked && !self.buffer.selected_range().is_empty();
        let field = cx.entity();
        let item = |item: Item, enabled: bool, act: fn(&mut Self, &mut Context<Self>)| {
            let field = field.clone();
            let act = enabled.then(|| Rc::new(move |_: &mut Window, cx: &mut App| field.update(cx, act)) as Act);
            (item, act)
        };
        let items = vec![
            item(Item::Paste, true, Self::paste_held),
            item(Item::Copy, copies, Self::copy_held),
            item(Item::Cut, copies, Self::cut_held),
            // It stays open, for what is selected to be copied.
            item(Item::SelectAll, !self.buffer.text().is_empty(), Self::select_all),
        ];
        let close = cx.listener(|this, _: &MouseDownEvent, _, cx| this.close_touch_menu(cx));
        touch::menu::menu(at, items, close)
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

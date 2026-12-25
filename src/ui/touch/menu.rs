// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The menu a long press on a field opens on a device used by touch (4rtofl/Gasho.GPUI#829), in place of the browser's
//! own, which a field drawn by the app has not: 「貼り付け」「コピー」「切り取り」「すべて選択」. The app's own field has it
//! in itself ([`super::super::input`]); one of egpui's, in [`field`].

use std::rc::Rc;

use gasho_gpui::i18n;
use gpui::{
    Anchor, AnyElement, App, ClickEvent, ClipboardItem, Entity, MouseButton, MouseDownEvent, Pixels, Point, RenderOnce,
    SharedString, Window, anchored, deferred, div, prelude::*, px,
};

use super::super::palette;
use super::super::theme::{FOREGROUND, RADIUS_LG, RADIUS_XL, SURFACE, TwShadow, TwText as _, border};

/// Over all a field can be in, the palette too.
const PRIORITY: usize = palette::PRIORITY + 1;

/// Where a long press opened a menu, which is open until the next one.
#[derive(Clone, Copy, Debug)]
pub(in crate::ui) struct Opened {
    at: Point<Pixels>,
    held: super::Held,
}

impl Opened {
    pub(in crate::ui) fn new(at: Point<Pixels>) -> Self {
        Self {
            at,
            held: super::Held::last(),
        }
    }

    /// Where it is, while it is open.
    pub(in crate::ui) fn at(self) -> Option<Point<Pixels>> {
        self.held.is_last().then_some(self.at)
    }
}

/// What an item of the menu does.
pub(in crate::ui) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a field's menu offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Item {
    Paste,
    Copy,
    Cut,
    SelectAll,
}

impl Item {
    fn id(self) -> &'static str {
        match self {
            Self::Paste => "input-menu-paste",
            Self::Copy => "input-menu-copy",
            Self::Cut => "input-menu-cut",
            Self::SelectAll => "input-menu-select-all",
        }
    }

    fn label(self) -> SharedString {
        let id = match self {
            Self::Paste => "common-paste",
            Self::Copy => "common-copy",
            Self::Cut => "common-cut",
            Self::SelectAll => "common-select-all",
        };
        i18n::text(id).into()
    }
}

/// The menu over the finger, at `at`: its `items`, each with what it does, or nothing while it cannot be used. A press
/// beside it does `close`.
pub(in crate::ui) fn menu(
    at: Point<Pixels>,
    items: Vec<(Item, Option<Act>)>,
    close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let items = items.into_iter().map(|(item, act)| {
        div()
            .id(item.id())
            .debug_selector(move || item.id().into())
            .px(px(10.))
            .py(px(8.))
            .rounded(px(RADIUS_LG))
            .map(|b| match act {
                None => b.opacity(0.4),
                Some(act) => b
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| act(window, cx)),
            })
            .child(item.label())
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
        .on_mouse_down_out(close)
        .children(items);
    deferred(
        anchored()
            .anchor(Anchor::BottomLeft)
            .position(at)
            .child(super::fit(menu, 8.)),
    )
    .with_priority(PRIORITY)
    .into_any_element()
}

/// What the menu of a field of egpui's offers now.
pub(in crate::ui) type Offers = Rc<dyn Fn(&App) -> Vec<(Item, Option<Act>)>>;

/// `field`, one of egpui's or what is drawn over it, which opens its menu as it is pressed long on a device used by
/// touch: `focus` first gives the field the focus. A touch on it asks for the keyboard.
pub(in crate::ui) fn field(
    id: &'static str,
    field: impl IntoElement,
    focus: impl Fn(&mut Window, &mut App) + 'static,
    offers: Offers,
) -> AnyElement {
    let field = field.into_any_element();
    if !super::on() {
        return field;
    }
    Field {
        id,
        field,
        focus: Rc::new(focus),
        offers,
    }
    .into_any_element()
}

/// What [`field`] draws.
#[derive(IntoElement)]
struct Field {
    id: &'static str,
    field: AnyElement,
    focus: Act,
    offers: Offers,
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = window.use_keyed_state(self.id, cx, |_, _| None::<Opened>);
        let at = open.read(cx).and_then(Opened::at);
        let set = {
            let open = open.clone();
            move |at: Option<Opened>, cx: &mut App| {
                open.update(cx, |open, cx| {
                    *open = at;
                    cx.notify();
                });
            }
        };
        let menu = at.map(|at| {
            let items = (self.offers)(cx).into_iter().map(|(item, act)| {
                let set = set.clone();
                let act = act.map(|act| -> Act {
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        // It stays open, for what is selected to be copied.
                        if item != Item::SelectAll {
                            set(None, cx);
                        }
                        act(window, cx);
                        window.refresh();
                    })
                });
                (item, act)
            });
            let close = set.clone();
            menu(at, items.collect(), move |_, _, cx| close(None, cx))
        });
        let focus = self.focus;
        let field = div()
            .w_full()
            .capture_any_mouse_down(|_, window, _| super::ask_keyboard(window))
            .child(self.field);
        super::held(field, move |at, window, cx| {
            focus(window, cx);
            set(Some(Opened::new(*at)), cx);
        })
        .children(menu)
    }
}

/// Reads the clipboard as a browser gives it, once the user lets it, and does `paste` with its text.
pub(in crate::ui) fn paste_with(paste: impl Fn(String, &mut Window, &mut App) + 'static) -> Act {
    let paste = Rc::new(paste);
    Rc::new(move |window: &mut Window, cx: &mut App| {
        let read = cx.read_from_clipboard_async();
        let paste = paste.clone();
        window
            .spawn(cx, async move |cx| {
                // Refused, the browser has said so itself.
                if let Ok(Some(item)) = read.await
                    && let Some(text) = item.text()
                {
                    cx.update(|window, cx| paste(text, window, cx)).ok();
                }
            })
            .detach();
    })
}

/// Puts `text` in place of what is selected of `input`, and tells what it is in, as typing it does.
fn put(input: &Entity<egpui::TextInput>, text: &str, cx: &mut App) {
    input.update(cx, |input, cx| {
        input.insert(text, cx);
        cx.emit(egpui::TextInputEvent::Change);
    });
}

/// What the menu of egpui's field `input` offers, as that of the app's own.
pub(in crate::ui) fn offers_of(input: &Entity<egpui::TextInput>) -> Offers {
    let input = input.clone();
    Rc::new(move |cx: &App| {
        let (selected, empty) = {
            let input = input.read(cx);
            let selected = input
                .selected_text()
                .filter(|text| !text.is_empty() && !input.is_password());
            (selected.map(str::to_owned), input.value().is_empty())
        };
        let copy = |cut: bool| {
            let (input, text) = (input.clone(), selected.clone()?);
            Some(Rc::new(move |_: &mut Window, cx: &mut App| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                if cut {
                    put(&input, "", cx);
                }
            }) as Act)
        };
        let (pasted, all) = (input.clone(), input.clone());
        let select_all: Act =
            Rc::new(move |_: &mut Window, cx: &mut App| all.update(cx, |input, cx| input.select_all(cx)));
        vec![
            (
                Item::Paste,
                Some(paste_with(move |text, _, cx| put(&pasted, &text, cx))),
            ),
            (Item::Copy, copy(false)),
            (Item::Cut, copy(true)),
            (Item::SelectAll, (!empty).then_some(select_all)),
        ]
    })
}

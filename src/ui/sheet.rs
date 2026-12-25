// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `Sheet` (`components/ui/sheet.tsx`) from the bottom: egpui's, a panel over a narrow window's dimmed
//! screen, closed by a press outside it, by Escape, or by pulling its handle down.

use std::rc::Rc;

use egpui::motion::{Spring, Tween};
use egpui::sheet::{Sheet, SheetBody, SheetColors, SheetSide};
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, Window, rgba};

use super::dialogs::BACKDROP;
use super::theme::{FOREGROUND, SURFACE, border, border_hover};

/// What closes the sheet.
pub(super) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// A sheet holding `body`, open for as long as it is drawn, at `priority` among what is deferred: `on_dismiss` asks
/// the caller to draw it no more.
pub(super) fn sheet(id: &'static str, body: impl IntoElement, priority: usize, on_dismiss: Dismiss) -> AnyElement {
    Sheet::new(id)
        .open(true)
        .side(SheetSide::Bottom)
        .show_close(false)
        .dismiss_on_press(true)
        .drag_threshold(3.)
        .priority(priority)
        .colors(colors)
        .motion(|m| {
            m.backdrop = Tween::css(0.15);
            m.drag_back = Spring::new(200., 40., 1.);
        })
        .on_open_change(move |open, window, cx| {
            if !*open {
                on_dismiss(window, cx);
            }
        })
        // egpui's sheet stands on the window's foot, which a device used by touch does not show.
        .pb(super::touch::hidden().bottom)
        // The caller's body brings its own padding.
        .child(
            SheetBody::new()
                .flex()
                .flex_col()
                .px_0()
                .py_0()
                .children(super::touch::across("sheet-across"))
                .child(body),
        )
        .into_any_element()
}

fn colors(c: &mut SheetColors) {
    c.panel = SURFACE().into();
    c.border = border().into();
    c.text = FOREGROUND().into();
    c.handle = border_hover().into();
    c.backdrop = rgba(BACKDROP).into();
    c.focus_outline = gpui::transparent_black();
}

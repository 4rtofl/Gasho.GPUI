// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `header` of a view's tree (plugin API 2.2, 4rtofl/Gasho.GPUI#852), as gasho-web's `ViewHead` and the headings of its
//! pages and panels: the way back, the icon, the title over what is said under it, and the parts at its end, which go
//! under the title where that would have less than its own width, [`WORDS`] at most, beside them.
//!
//! The place of a view heads itself with it, instead of the label ([`PluginView::headed`]): a panel, a page or a tile. Where
//! the place has no heading (the screen of a worktree, the plugin's settings, the view of each working server), it is
//! over the view, which draws it.

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::Target;
use gpui::{AnyElement, App, Div, Entity, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::dock_panel::OwnHead;
use super::super::icons::icon;
use super::super::plugin_tree_view::header_icon;
use super::super::tab_stops::{BUTTON_KEYS, pressable};
use super::super::theme::*;
use super::super::tooltip;
use super::super::window_controls;
use super::view::{PluginView, Said};

/// How wide a title that is longer is at least with the parts at the header's end beside it.
const WORDS: f32 = 256.;
/// The stop of the way back.
const BACK: &str = "head-back";

/// What the header is over, or in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// The heading of a panel beside what it is of.
    Panel,
    /// That of one in its place, in the top bar of a narrow window.
    TopBar,
    Page,
    /// The bar over a page as wide as the screen.
    Bar,
    /// Over the view itself.
    View,
    /// A tile, whose title is the tile's own: only what is at the header's end.
    Tile,
}

/// The header of the tree `view` shows, if it has one.
#[derive(IntoElement)]
pub(super) struct Head {
    view: Entity<PluginView>,
    look: Look,
}

impl Head {
    pub(super) fn of(view: &Entity<PluginView>, look: Look, cx: &App) -> Option<Self> {
        view.read(cx).header()?;
        Some(Self {
            view: view.clone(),
            look,
        })
    }

    /// Over the view itself, which has one.
    pub(super) fn over(view: Entity<PluginView>) -> Self {
        Self { view, look: Look::View }
    }

    /// The way back, `size-7 rounded-md` as gasho-web's.
    fn back(&self, cx: &App) -> Option<AnyElement> {
        let view = self.view.read(cx);
        let to = (view.header()?.back.clone()).filter(|to| to.leads())?;
        let stop = view.stops.stop(BACK, cx);
        let button = div()
            .id(SharedString::from(format!("{}-back", view.instance)))
            .debug_selector(|| "plugin-head-back".into())
            .flex_none()
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_MD))
            .cursor_pointer()
            .tooltip(tooltip::text(i18n::text("common-back")))
            .hover_now(|b| b.bg(SURFACE_RAISED()))
            .child(icon("arrow-left", 16., MUTED_FG()));
        let from = self.view.downgrade();
        let press = move |_: &mut Window, cx: &mut App| {
            from.update(cx, |_, cx| cx.emit(Said::Back(to.clone()))).ok();
        };
        Some(pressable(stop.drawn(button), &stop.focus, BUTTON_KEYS, Some(press)))
    }
}

impl RenderOnce for Head {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = self.look == Look::View;
        let end = self.view.update(cx, |view, cx| view.header_end(own, window, cx));
        let end = (!end.is_empty()).then(|| {
            div()
                .debug_selector(|| "plugin-head-actions".into())
                .flex_none()
                .max_w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .children(end)
        });
        let around = self.view.read(cx).head_focus.clone();
        // At the top of a page, Windows drags the window by what is empty in it.
        let part = |of_page: fn() -> Div| match self.look {
            Look::Page | Look::Bar => of_page(),
            _ => div(),
        };
        let head = part(window_controls::vacant)
            .debug_selector(|| "plugin-head".into())
            .track_focus(&around)
            .text_color(FOREGROUND());
        let Some(header) = self.view.read(cx).header().filter(|_| self.look != Look::Tile).cloned() else {
            return head.children(end);
        };
        let mark = (header.icon.as_ref()).and_then(header_icon);
        // Over a page and a view, a line longer than the room goes on in the next, as gasho-web's; a bar has one line.
        let wraps = matches!(self.look, Look::Page | Look::View);
        let line = move |said: String| {
            if wraps {
                return div().child(said);
            }
            // gpui begins another line at a line break, in a text it truncates too.
            let parts: Vec<&str> = said.lines().filter(|part| !part.is_empty()).collect();
            div().truncate().child(parts.join(" "))
        };
        let title = line(header.title.clone());
        let title = match self.look {
            Look::Panel | Look::View => title.tw_text_base(),
            Look::Page => title.tw_text_xl(),
            Look::TopBar | Look::Bar | Look::Tile => title.tw_text_sm(),
        };
        let subtitle = header.subtitle.clone().map(|said| {
            let line = line(said).text_color(MUTED_FG());
            match self.look {
                Look::TopBar => line.text_size(px(11.)).line_height(px(11. * 1.25)),
                Look::Page => line.tw_text_sm(),
                _ => line.tw_text_xs(),
            }
        });
        let words = part(window_controls::words)
            .debug_selector(|| "plugin-head-words".into())
            .flex_auto()
            .min_w_0()
            // Where the line is broken, a share of what is around it is no least width: it asks for its own, up to
            // WORDS. Laid out, it is as wide as there is room.
            .child(
                div()
                    .max_w(px(WORDS))
                    .min_w_full()
                    .child(title.font_weight(FontWeight::SEMIBOLD))
                    .children(subtitle),
            );
        // Beside its session or page, all of a panel's have their top where the × has it.
        let top = wraps || self.look == Look::Panel;
        let at_top = move |line: Div| {
            if top { line.items_start() } else { line.items_center() }
        };
        let row = part(window_controls::vacant)
            .flex_1()
            .min_w_0()
            .flex()
            .flex_wrap()
            .map(at_top)
            .gap_x(px(8.))
            .gap_y(px(4.))
            .child(words)
            .children(end);
        head.min_w_0()
            .flex()
            .map(|head| match self.look {
                Look::Panel => head.flex_1(),
                _ => head.w_full(),
            })
            .map(at_top)
            .gap_2()
            .children(self.back(cx))
            .children(mark.map(|mark| div().flex_none().min_h(px(24.)).flex().items_center().child(mark)))
            .child(row)
    }
}

/// What `view` heads its panel with, in the top bar of a narrow window (`alone`) or beside what the panel is of.
pub(super) fn of_panel(view: &Entity<PluginView>, alone: bool, cx: &App) -> Option<OwnHead> {
    let look = if alone { Look::TopBar } else { Look::Panel };
    let head = Head::of(view, look, cx)?.into_any_element();
    let back = view.read(cx).header().and_then(|header| header.back.as_ref());
    Some(OwnHead {
        head,
        back: back.is_some_and(Target::leads),
    })
}

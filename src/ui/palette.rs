//! The command palette (Ctrl+K / ⌘K), as gasho-web's `command-palette.tsx`: a search box over the pages, the
//! worktrees, the sessions and what can be done, ↑↓ to pick a row and Enter to run it.

use gpui::{Context, Entity, MouseButton, ScrollHandle, SharedString, deferred, div, prelude::*, px, rgb, rgba};

use super::anim::Slots;
use super::dialogs::BACKDROP;
use super::enter;
use super::icons::icon;
use super::input::TextInput;
use super::theme::{
    BACKGROUND, CARD, FOREGROUND, MUTED_FG, RADIUS_MD, SURFACE_RAISED, TwText, border, shortcut, status_dot,
};
use super::{PaletteEntry, Root};

/// The priority the palette is deferred at: over the menus, and over the dialogs.
pub(super) const PRIORITY: usize = 4;

/// The palette, its rows' moving parts laid out `over` the layer deferred after it.
#[allow(clippy::too_many_arguments)]
pub fn render(
    entries: &[PaletteEntry],
    shown: &[usize],
    active: usize,
    input: Entity<TextInput>,
    scroll: &ScrollHandle,
    follow: bool,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let mut list = div()
        .id("palette-list")
        .track_scroll(scroll)
        .max_h(px(416.))
        .overflow_y_scroll()
        .p(px(6.))
        .flex()
        .flex_col();
    let mut group: Option<&str> = None;
    // The list's children: the groups' headings among the rows.
    let mut children = 0;
    for (row, &i) in shown.iter().enumerate() {
        let entry = &entries[i];
        if group != Some(entry.item.group.as_str()) {
            group = Some(&entry.item.group);
            list = list.child(
                div()
                    .px(px(10.))
                    .pt_2()
                    .pb_1()
                    .tw_text_xs()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(MUTED_FG))
                    .child(entry.item.group.clone()),
            );
            children += 1;
        }
        // Only when ↑↓ moved it: scrolling by the wheel is left alone.
        if follow && row == active {
            scroll.scroll_to_item(children);
        }
        children += 1;
        let mark = match &entry.dot {
            Some((key, dot)) => status_dot(SharedString::from(format!("palette-ping-{key}")), *dot, 10., Some(over)),
            None => icon(entry.icon, 16., rgb(MUTED_FG)).into_any_element(),
        };
        let description = entry.unavailable.as_ref().unwrap_or(&entry.item.description);
        list = list.child(
            div()
                .id(("palette-row", row))
                .flex()
                .items_center()
                .gap_3()
                .px(px(10.))
                .py_2()
                .rounded(px(RADIUS_MD))
                .when(entry.unavailable.is_none(), |b| b.cursor_pointer())
                .when(row == active, |b| b.bg(rgb(SURFACE_RAISED)))
                .on_mouse_move(cx.listener(move |this, _, _, cx| this.hover_palette(row, cx)))
                .when(entry.unavailable.is_none(), |b| {
                    b.on_click(cx.listener(move |this, _, window, cx| this.run_palette_row(row, window, cx)))
                })
                .child(
                    div()
                        .size(px(20.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(entry.unavailable.is_some(), |b| b.opacity(0.5))
                        .child(mark),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .tw_text_sm()
                                .when(entry.unavailable.is_some(), |b| b.opacity(0.5))
                                .child(entry.item.label.clone()),
                        )
                        .when(!description.is_empty(), |b| {
                            b.child(
                                div()
                                    .truncate()
                                    .tw_text_xs()
                                    .text_color(rgb(MUTED_FG))
                                    .child(description.clone()),
                            )
                        }),
                )
                .when_some(entry.keys.clone(), |b, keys| b.child(keycap(keys))),
        );
    }
    if shown.is_empty() {
        list = list.child(
            div()
                .px_3()
                .py_8()
                .flex()
                .justify_center()
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child(format!("「{}」に合うものがありません", input.read(cx).text().trim())),
        );
    }
    let card = div()
        .id("palette")
        .occlude()
        .flex()
        .flex_col()
        .overflow_hidden()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(gpui::transparent_black())
        .text_color(rgb(FOREGROUND))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .border_b_1()
                .border_color(border())
                .child(icon("search", 16., rgb(MUTED_FG)))
                .child(
                    // The field without its own box: the palette's top is the box.
                    div().flex_1().min_w_0().py_2().child(input),
                )
                .child(keycap("esc".into())),
        )
        .child(list)
        .child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .px_4()
                .py_2()
                .border_t_1()
                .border_color(border())
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(keycap("↑↓".into()))
                        .child("移動"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(keycap("↵".into()))
                        .child("実行"),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(keycap(shortcut("K").into()))
                        .child("開く・閉じる"),
                ),
        );
    let overlay = div()
        .id("palette-overlay")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .items_start()
        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_palette(cx)))
        .child(enter::panel(
            "palette-enter",
            div().w(px(520.)).mt(px(96.)).flex().flex_col(),
            div()
                .rounded(px(16.))
                .border_1()
                .border_color(border())
                .bg(rgb(CARD))
                .shadow_2xl(),
            card,
        ));
    deferred(enter::backdrop("palette-backdrop", overlay, rgba(BACKDROP))).with_priority(PRIORITY)
}

fn keycap(label: SharedString) -> impl IntoElement {
    div()
        .flex_none()
        .h(px(20.))
        .min_w(px(20.))
        .px_1()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(border())
        .bg(rgb(BACKGROUND))
        .text_size(px(11.))
        .text_color(rgb(MUTED_FG))
        .child(label)
}

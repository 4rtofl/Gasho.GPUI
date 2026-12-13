//! The command palette (Ctrl+K / ⌘K), as gasho-web's `command-palette.tsx`: a search box over the pages, the
//! worktrees, the sessions and what can be done, ↑↓ to pick a row and Enter to run it.

use std::rc::Rc;

use gpui::{
    Context, Entity, ListAlignment, ListState, MouseButton, SharedString, deferred, div, prelude::*, px, rgb, rgba,
};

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

pub(super) fn scroll() -> ListState {
    ListState::new(0, ListAlignment::Top, px(96.))
}

const MAX_HEIGHT: f32 = 416.;
const PADDING: f32 = 6.;

/// The palette, its rows' moving parts laid out `over` the layer deferred after it.
#[allow(clippy::too_many_arguments)]
pub fn render(
    entries: Rc<Vec<PaletteEntry>>,
    shown: Rc<Vec<usize>>,
    active: usize,
    input: Entity<TextInput>,
    scroll: &ListState,
    follow: bool,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    if scroll.item_count() != shown.len() {
        let top = scroll.logical_scroll_top();
        scroll.reset_with_uniform_height(shown.len(), px(52.));
        scroll.scroll_to(top);
    }
    let list = if shown.is_empty() {
        div()
            .px_3()
            .py_8()
            .m(px(PADDING))
            .flex()
            .justify_center()
            .tw_text_sm()
            .text_color(rgb(MUTED_FG))
            .child(format!("「{}」に合うものがありません", input.read(cx).text().trim()))
            .into_any_element()
    } else {
        if follow {
            if active + 1 == shown.len() {
                scroll.scroll_to_end();
            } else {
                scroll.scroll_to_reveal_item(active);
            }
        }
        // Infer would build each row twice, registering its animated dot even for the measurement pass.
        // A heading is 28 px tall, an item 36, and a description 16 more. Stop at the height cap.
        let heading = move |entries: &[PaletteEntry], shown: &[usize], row: usize| {
            row == 0 || entries[shown[row - 1]].item.group != entries[shown[row]].item.group
        };
        let mut height = 2. * PADDING;
        for (row, &i) in shown.iter().enumerate() {
            if heading(&entries, &shown, row) {
                height += 28.;
            }
            height += if description(&entries[i]).is_empty() { 36. } else { 52. };
            if height >= MAX_HEIGHT {
                break;
            }
        }
        let over = over.clone();
        let rows = gpui::list(
            scroll.clone(),
            cx.processor(move |_, row: usize, _, cx| {
                let entry = &entries[shown[row]];
                let heading = heading(&entries, &shown, row);
                // The padding is the rows', so that it scrolls with them. A flex row right in a list would be only as
                // wide as its contents.
                div()
                    .px(px(PADDING))
                    .when(row == 0, |b| b.pt(px(PADDING)))
                    .when(row + 1 == shown.len(), |b| b.pb(px(PADDING)))
                    .child(render_row(entry, row, active, heading, &over, cx))
                    .into_any_element()
            }),
        )
        .h(px(height.min(MAX_HEIGHT)))
        .w_full();
        div().id("palette-list").child(rows).into_any_element()
    };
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

fn description(entry: &PaletteEntry) -> &String {
    entry.unavailable.as_ref().unwrap_or(&entry.item.description)
}

fn render_row(
    entry: &PaletteEntry,
    row: usize,
    active: usize,
    heading: bool,
    over: &Slots,
    cx: &Context<Root>,
) -> gpui::AnyElement {
    let mark = match &entry.dot {
        Some((key, dot)) => status_dot(SharedString::from(format!("palette-ping-{key}")), *dot, 10., Some(over)),
        None => icon(entry.icon, 16., rgb(MUTED_FG)).into_any_element(),
    };
    let description = description(entry);
    let item = div()
        .id(("palette-row", row))
        .debug_selector(move || format!("palette-row-{row}"))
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
        .when_some(entry.keys.clone(), |b, keys| b.child(keycap(keys)));
    if !heading {
        return item.into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(10.))
                .pt_2()
                .pb_1()
                .tw_text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(MUTED_FG))
                .child(entry.item.group.clone()),
        )
        .child(item)
        .into_any_element()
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

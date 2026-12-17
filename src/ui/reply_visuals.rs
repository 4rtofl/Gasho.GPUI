// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A reply's `gasho-ui` block that is not drawn as a figure, as gasho-web's `components/reply-visuals/reply-visual.tsx`
//! shows it (4rtofl/Gasho.GPUI#528): one still being written as one being made (`VisualSkeleton`), one that cannot be
//! drawn with why, what of it can be read, and the block itself to open (`VisualError`).

use gasho_gpui::reply_visual::{LANG, Read};
use gpui::{
    AnyElement, Bounds, BoxShadow, FontWeight, Hsla, PathBuilder, Pixels, SharedString, Window, canvas, div, font,
    point, prelude::*, px,
};

use super::anim::{self, HoverColorsExt, Slots};
use super::conversation_pick::Path;
use super::detail::place;
use super::focus_ring::FocusRingExt;
use super::fonts::{mono_text, sans};
use super::icons::icon;
use super::markdown_view::{Md, figure_table};
use super::tab_stops::{BUTTON_KEYS, act};
use super::theme::*;

/// The reasons a block cannot be drawn shown, at most (`ERRORS_SHOWN`); the rest are counted.
const ERRORS_SHOWN: usize = 3;

/// A tile's ring (`TILE`'s `ring-1 ring-white/[0.07]`), where nothing else sets the tile's shadow: a figure's frame sets
/// `TILE_SHADOW` in its place, which leaves it out (4rtofl/Gasho.Web#348 draws it there too).
pub(super) fn tile_ring() -> Vec<BoxShadow> {
    with_ring(Vec::new(), 1., alpha(0xffffff, 0x12))
}

/// What a block being made says, with the name of the part it is for, as far as it is written.
pub(super) fn being_made_label(named: Option<&str>) -> String {
    match named {
        Some(name) => format!("図を用意しています…（{name}）"),
        None => "図を用意しています…".to_owned(),
    }
}

/// A block still being written that cannot be read yet (`VisualSkeleton`): on a tile (`p-4`), a turning circle and
/// what it is (`text-xs`), over a box pulsing as the figure will be (`mt-3 h-[150px]`). Where the OS asks for less
/// motion, they stay still (`motion-reduce:animate-none`).
pub(super) fn being_made(key: &str, named: Option<&str>, layer: Option<&Slots>) -> AnyElement {
    let turning = anim::spinner(
        SharedString::from(format!("{key}-turning")),
        "loader-circle",
        14.,
        MUTED_FG(),
    )
    .reduced_to(0.);
    let pulsing = anim::pulse(SharedString::from(format!("{key}-pulsing")), 1., || {
        div().w_full().h(px(150.)).rounded(px(RADIUS_LG)).bg(SURFACE_HOVER())
    })
    .reduced_to(0.);
    div()
        .debug_selector(|| "visual-being-made".to_owned())
        .min_w_0()
        .flex()
        .flex_col()
        .p(px(16.))
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .text_color(NEUTRAL_300())
        .shadow(tile_ring())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(MUTED_FG())
                .child(place(turning, layer))
                .child(being_made_label(named)),
        )
        .child(
            div()
                .debug_selector(|| "visual-pulse".to_owned())
                .mt(px(12.))
                .flex()
                .flex_col()
                .child(place(pulsing, layer)),
        )
        .into_any_element()
}

/// What the heading of a block that cannot be drawn says, with the part it names.
pub(super) fn not_drawn_heading(component: Option<&str>) -> String {
    match component {
        Some(component) => format!("図を描けませんでした（{component}）"),
        None => "図を描けませんでした".to_owned(),
    }
}

/// The line that counts the reasons not shown, when there are some.
pub(super) fn more_reasons(errors: usize) -> Option<String> {
    (errors > ERRORS_SHOWN).then(|| format!("ほかに {} 件", errors - ERRORS_SHOWN))
}

/// The key under which the block of `key` that cannot be drawn shows its source, once opened.
pub(super) fn source_key(key: &str) -> String {
    format!("{key}-source")
}

/// A block that cannot be drawn (`VisualError`): on amber (`rounded-xl border-amber-500/30 bg-amber-500/[0.06] p-3.5`,
/// 12.5px), 「図を描けませんでした（the part）」, its first reasons with where they are, a table of what of it can be
/// read, and 「元のブロックを見る」, which opens the block as code.
pub(super) fn not_drawn(key: &str, read: &Read, code: &str, md: &Md, path: &Path) -> AnyElement {
    let errors = &read.check.errors;
    let heading = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(AMBER_300))
        .child(icon("triangle-alert", 14., rgb(AMBER_300)).flex_none())
        .child(not_drawn_heading(read.check.component.as_deref()));
    let reasons = div()
        .mt(px(6.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_color(MUTED_FG())
        .children(
            errors
                .iter()
                .take(ERRORS_SHOWN)
                .map(|issue| reason(&issue.path, &issue.message, md)),
        )
        .children(more_reasons(errors.len()));
    div()
        .debug_selector(|| "visual-not-drawn".to_owned())
        .min_w_0()
        .flex()
        .flex_col()
        .p(px(14.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(alpha(AMBER, 0x4d))
        .bg(alpha(AMBER, 0x0f))
        .text_size(px(12.5))
        .child(heading)
        .child(reasons)
        .children((read.loose.as_ref()).map(|table| figure_table(key, table).mt(px(10.)).bg(BACKGROUND())))
        .child(source(key, code, md, path))
        .into_any_element()
}

/// A reason a block cannot be drawn: where it is, as code (`rounded bg-surface-raised px-1 py-0.5 font-mono
/// text-[11px] text-foreground/80`, `mr-1`), and what is wrong there. A text keeps one size in GPUI: the code is a box
/// of its own beside the text, set down to the text's baseline.
fn reason(at: &str, message: &str, md: &Md) -> AnyElement {
    let code = (!at.is_empty()).then(|| {
        let system = md.cx.text_system();
        let mono = system.resolve_font(&font(MONO));
        let (size, text) = (px(CODE_SIZE), px(12.5));
        let (ascent, descent) = (system.ascent(mono, size).abs(), system.descent(mono, size).abs());
        // The reason's baseline in its line (`leading-relaxed`), as GPUI sets it, less the code's own over its box.
        let line = text * LEADING;
        let face = system.resolve_font(&font(sans()));
        let (text_ascent, text_descent) = (system.ascent(face, text).abs(), system.descent(face, text).abs());
        let baseline = (line - text_ascent - text_descent) / 2. + text_ascent;
        div()
            .flex_none()
            .mt(baseline - ascent - px(CODE_Y))
            .mr(px(4.))
            .px(px(4.))
            .py(px(CODE_Y))
            .rounded(px(4.))
            .bg(SURFACE_RAISED())
            .font_family(MONO)
            .text_size(size)
            .line_height(ascent + descent)
            .text_color(alpha(FOREGROUND(), 0xcc))
            .child(mono_text(at.to_owned()))
    });
    div()
        .flex()
        .items_start()
        .children(code)
        .child(div().flex_1().min_w_0().child(message.to_owned()))
        .into_any_element()
}

/// The size of a reason's code, and the room above and under it (`text-[11px]`, `py-0.5`).
const CODE_SIZE: f32 = 11.;
const CODE_Y: f32 = 2.;

/// The body's line height (`leading-relaxed`), which a reply's text keeps.
const LEADING: f32 = 1.625;

/// The size of 「元のブロックを見る」 (`text-[11.5px]`).
const SUMMARY_SIZE: f32 = 11.5;

/// 「元のブロックを見る」 and, once it is opened, the block as code (`<details className="mt-2 text-muted-foreground">`):
/// a `<summary>` of Chromium's, its triangle before it, lit under the pointer (`hover:text-foreground`), opened and
/// closed with a click, Enter or Space.
fn source(key: &str, code: &str, md: &Md, path: &Path) -> impl IntoElement + use<> {
    let open_key = source_key(key);
    let open = md.detail.toggled.contains(&open_key);
    let stop = md.detail.stops.stop(open_key.clone(), md.cx);
    let toggle = open_key.clone();
    let summary = stop
        .presses(
            div()
                .id(SharedString::from(open_key))
                .debug_selector(|| "visual-source".to_owned())
                .flex()
                .text_size(px(SUMMARY_SIZE))
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .child(disclosure(open))
                .child("元のブロックを見る"),
            BUTTON_KEYS,
            act(md.cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
        )
        .focus_ring(Some(&stop.focus))
        .button_outline();
    div()
        .mt(px(8.))
        .flex()
        .flex_col()
        .text_color(MUTED_FG())
        .child(summary)
        .when(open, |details| {
            details.child(div().mt(px(8.)).flex().flex_col().child(md.code_block(
                &format!("{key}-block"),
                LANG,
                code,
                path,
            )))
        })
}

/// Chromium's disclosure triangle for a `<summary>` (`list-style: disclosure-closed inside`) at `font_size`: the side of
/// the square it is drawn in, and the room after it, as Blink's `ListMarker` sets them (0.66em and 0.4em, in its
/// 1/64px `LayoutUnit`s, cut down).
pub(super) fn disclosure_box(font_size: f32) -> (f32, f32) {
    let layout_unit = |x: f32| (x * 64.).trunc() / 64.;
    (layout_unit(font_size * 0.66), layout_unit(font_size * 0.4))
}

/// The corners of the triangle Blink draws in a square of `side` whose top left is `at` (`GetDisclosurePathPoints`):
/// pointing to the end of the line while closed, down once open.
pub(super) fn disclosure_points(open: bool, at: (f32, f32), side: f32) -> [(f32, f32); 3] {
    let points = if open {
        [(0., 0.07), (0.5, 0.93), (1., 0.07)]
    } else {
        [(0., 0.), (0.86, 0.5), (0., 1.)]
    };
    points.map(|(x, y)| (at.0 + x * side, at.1 + y * side))
}

/// The triangle before 「元のブロックを見る」, in the color of its text: its square sits on the line's baseline.
fn disclosure(open: bool) -> impl IntoElement {
    let (side, after) = disclosure_box(SUMMARY_SIZE);
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
            let style = window.text_style();
            let size = style.font_size.to_pixels(window.rem_size());
            let color: Hsla = style.color;
            let system = window.text_system().clone();
            let id = system.resolve_font(&style.font());
            let (ascent, descent) = (system.ascent(id, size).abs(), system.descent(id, size).abs());
            let baseline = bounds.top() + (bounds.size.height - ascent - descent) / 2. + ascent;
            let top = f32::from(baseline) - side;
            let corners = disclosure_points(open, (f32::from(bounds.left()), top), side);
            let mut path = PathBuilder::fill();
            path.move_to(point(px(corners[0].0), px(corners[0].1)));
            path.line_to(point(px(corners[1].0), px(corners[1].1)));
            path.line_to(point(px(corners[2].0), px(corners[2].1)));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .flex_none()
    .w(px(side))
    .mr(px(after))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_block_being_made_and_one_not_drawn_say_is_gasho_web_s() {
        assert_eq!(being_made_label(Some("Bar Chart")), "図を用意しています…（Bar Chart）");
        assert_eq!(being_made_label(None), "図を用意しています…");
        assert_eq!(
            not_drawn_heading(Some("pie-chart")),
            "図を描けませんでした（pie-chart）"
        );
        assert_eq!(not_drawn_heading(None), "図を描けませんでした");
        // Three reasons at most; the rest counted.
        assert_eq!(more_reasons(3), None);
        assert_eq!(more_reasons(5).as_deref(), Some("ほかに 2 件"));
    }

    #[test]
    fn the_triangle_of_the_summary_is_blink_s() {
        // 11.5px: 0.66em is 7.59px, 485.76/64 cut to 485/64; 0.4em is 4.6px, 294.4/64 cut to 294/64.
        assert_eq!(disclosure_box(11.5), (485. / 64., 294. / 64.));
        let near = |got: [(f32, f32); 3], want: [(f32, f32); 3]| {
            let off = got
                .iter()
                .zip(&want)
                .map(|(a, b)| (a.0 - b.0).abs().max((a.1 - b.1).abs()));
            assert!(off.fold(0., f32::max) < 1e-4, "{got:?} for {want:?}");
        };
        // Closed, to the end of the line; open, down.
        near(
            disclosure_points(false, (10., 20.), 10.),
            [(10., 20.), (18.6, 25.), (10., 30.)],
        );
        near(
            disclosure_points(true, (0., 0.), 100.),
            [(0., 7.), (50., 93.), (100., 7.)],
        );
    }
}

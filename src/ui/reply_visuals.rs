// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A reply's `gasho-ui` block, as gasho-web's `components/reply-visuals/reply-visual.tsx` shows it: one its check
//! passes as a figure, its title, caption and source, 「表で見る」 and 「JSON をコピー」 (`VisualFrame`,
//! 4rtofl/Gasho.GPUI#536); one still being written as one being made (`VisualSkeleton`); one that cannot be drawn with
//! why, what of it can be read, and the block itself to open (`VisualError`, 4rtofl/Gasho.GPUI#528).

mod body;
mod data_table;
#[cfg(all(test, target_os = "linux"))]
mod window_tests;

pub(super) use data_table::searched as table_searched;

use std::borrow::Cow;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::reply_visual::{LANG, Read, Visual};
use gpui::{
    AnyElement, Bounds, BoxShadow, FontWeight, Hsla, PathBuilder, Pixels, SharedString, StyledText, Window, canvas,
    div, font, point, prelude::*, px, relative,
};

use super::anim::{self, HoverColorsExt, Slots, mix_oklab};
use super::conversation_pick::{Copied, Kind, Mark, Path};
use super::detail::place;
use super::focus_ring::FocusRingExt;
use super::fonts::{mono_text, sans};
use super::icons::icon;
use super::markdown_view::{Md, Reply, figure_data, figure_table};
use super::reading;
use super::tab_stops::{BUTTON_KEYS, act};
use super::theme::*;

/// The reasons a block cannot be drawn shown, at most (`ERRORS_SHOWN`); the rest are counted.
const ERRORS_SHOWN: usize = 3;

/// A tile's ring (`TILE`'s `ring-1 ring-white/[0.07]`), where nothing else sets the tile's shadow.
pub(super) fn tile_ring() -> Vec<BoxShadow> {
    with_ring(Vec::new(), 1., overlay(0x12))
}

/// A figure's tile: `TILE`'s ring over `TILE_SHADOW`, `0 1px 2px rgba(0,0,0,0.04), 0 18px 36px -28px rgba(0,0,0,0.2)`,
/// the first of them drawn over the other, as 4rtofl/Gasho.Web#348 draws them.
pub(super) fn tile_shadow() -> Vec<BoxShadow> {
    with_ring(
        vec![
            css_shadow(0., 18., 36., -28., gpui::hsla(0., 0., 0., 0.2)),
            css_shadow(0., 1., 2., 0., gpui::hsla(0., 0., 0., 0.04)),
        ],
        1.,
        overlay(0x12),
    )
}

/// How a part sits in its figure (`LAYOUT`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Layout {
    /// It has no surface of its own, and goes on a tile as the home screen's.
    pub(super) surface: bool,
    /// It shows the title itself.
    pub(super) self_titled: bool,
    /// It is a table already, with no 「表で見る」.
    pub(super) no_table: bool,
}

pub(super) fn layout(component: &str) -> Layout {
    let (surface, self_titled) = match component {
        "bar-chart" | "donut-chart" | "funnel-chart" | "activity-heatmap" => (true, false),
        "interactive-area-chart" => (true, true),
        "traffic-card" | "earnings" => (false, true),
        // stat-card, candlestick-chart, data-table.
        _ => (false, false),
    };
    Layout {
        surface,
        self_titled,
        no_table: component == "data-table",
    }
}

/// How long 「JSON をコピー」 says it copied (`setTimeout(…, 1600)`).
pub(super) const JSON_COPIED_FOR: Duration = Duration::from_millis(1600);

/// What 「表で見る」 says: 「表を閉じる」 once the table is open.
pub(super) fn table_label(open: bool) -> Cow<'static, str> {
    i18n::text(if open {
        "visuals-hide-table"
    } else {
        "visuals-show-table"
    })
}

/// What 「JSON をコピー」 says: 「コピーしました」 for a while once it copied.
pub(super) fn copy_label(copied: bool) -> Cow<'static, str> {
    i18n::text(if copied {
        "visuals-json-copied"
    } else {
        "visuals-copy-json"
    })
}

/// The key under which the figure of `key` keeps its table open.
pub(super) fn table_key(key: &str) -> String {
    format!("{key}-table-open")
}

/// A figure (`VisualFrame`, `my-4`): its title and caption over its part (`mb-4` on a tile, `mb-2 px-1` off one;
/// none where the part shows the title), the part on a tile (`p-4 sm:p-5`) where it has no surface of its own; under
/// it (`mt-1.5 gap-x-3 gap-y-1 px-1 text-[11.5px]`), where its numbers come from, 「表で見る」 and 「JSON をコピー」; the
/// table, once it is opened (`mt-2`).
pub(super) fn figure(
    key: &str,
    visual: &Visual,
    spec: &serde_json::Value,
    md: &Md,
    reply: &Reply,
    path: &Path,
) -> AnyElement {
    let layout = layout(&visual.component);
    let path = path.inside(key.to_owned(), Kind::Block);
    let header = (!layout.self_titled && (visual.title.is_some() || visual.caption.is_some())).then(|| {
        div()
            .debug_selector(|| "figure-header".to_owned())
            .min_w_0()
            .flex()
            .flex_col()
            .map(|header| {
                if layout.surface {
                    header.mb(px(16.))
                } else {
                    header.mb(px(8.)).px(px(4.))
                }
            })
            .children(visual.title.clone().map(|title| {
                div()
                    .debug_selector(|| "figure-title".to_owned())
                    .text_size(px(13.5))
                    .line_height(relative(1.375))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(FOREGROUND())
                    .child(said(md, &path, Kind::Paragraph, format!("{key}-title"), title))
            }))
            .children(visual.caption.clone().map(|caption| {
                div()
                    .debug_selector(|| "figure-caption".to_owned())
                    .mt(px(2.))
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(MUTED_FG())
                    .child(said(md, &path, Kind::Paragraph, format!("{key}-caption"), caption))
            }))
    });
    // As the text of a reply, a figure with no words read from the right starts at the left on every screen. What Gasho
    // says under it goes as the screens do.
    let from_left = i18n::reads_right_to_left() && !reading::has_right_to_left(&visual.json);
    let body = match body::draw(key, spec, md, reply, &path) {
        // Its controls take the focus themselves: the keys stay on them, and Tab brings the figure into view.
        Some(body) => {
            let body = if from_left { body } else { reading::keys_along(body) };
            let id = SharedString::from(format!("{key}-figure"));
            let figure = reply.detail.figures.stop(id.clone(), md.cx);
            (figure.around(div().id(id)).min_w_0().flex().flex_col().child(body)).into_any_element()
        }
        None => figure_table(&format!("{key}-part"), &figure_data(&visual.table), md.picks, &path).into_any_element(),
    };
    let part = div().min_w_0().flex().flex_col().children(header).child(body);
    let part = if layout.surface {
        part.debug_selector(|| "figure-tile".to_owned())
            .p(px(if reply.wide { 20. } else { 16. }))
            .rounded(px(RADIUS_2XL))
            .bg(BACKGROUND())
            .text_color(NEUTRAL_300())
            .shadow(tile_shadow())
    } else {
        part
    };
    let as_its_words = |drawn: AnyElement| {
        if from_left {
            reading::left_to_right(drawn)
        } else {
            drawn
        }
    };
    let open = reply.detail.toggled.contains(&table_key(key));
    let caption = div()
        .debug_selector(|| "figure-under".to_owned())
        .mt(px(6.))
        .px(px(4.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .text_size(px(11.5))
        .text_color(MUTED_FG())
        .when(layout.self_titled, |under| {
            let caption = visual.caption.clone();
            under.children(caption.map(|caption| said(md, &path, Kind::Block, format!("{key}-caption"), caption)))
        })
        .children(visual.source.clone().map(|source| {
            // A text keeps one size in GPUI: the source is a box of its own beside 「出どころ：」, set down to its
            // baseline.
            let (text, code) = (px(11.5), px(SOURCE_SIZE));
            let shift = baseline(md, sans(), text, text * LEADING) - baseline(md, MONO, code, code * LEADING);
            let path = path.inside(format!("{key}-source"), Kind::Block);
            let label = SharedString::from(i18n::text("visuals-source"));
            let label = md.piece(
                StyledText::new(label.clone()),
                Mark::new(format!("{key}-source-label"), label, path.clone(), Copied::Drawn),
            );
            let source = SharedString::from(source);
            let mark = Mark::new(format!("{key}-source"), source.clone(), path, Copied::Drawn);
            div()
                .debug_selector(|| "figure-source".to_owned())
                .min_w_0()
                .flex()
                .items_start()
                .child(div().flex_none().child(label))
                .child(
                    div()
                        .debug_selector(|| "figure-source-code".to_owned())
                        .min_w_0()
                        .mt(shift)
                        .font_family(MONO)
                        .text_size(code)
                        .child(md.piece(mono_text(source), mark)),
                )
        }))
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .when(!layout.no_table, |actions| {
                    let toggle = table_key(key);
                    actions.child(action(
                        (format!("{key}-show-table"), "figure-show-table"),
                        ("table-2", None),
                        table_label(open).into(),
                        reply,
                        move |root, _, cx| root.toggle_fold(&toggle, cx),
                    ))
                })
                .child({
                    let copied = md.copied == Some(key);
                    let (copy_key, json) = (key.to_owned(), visual.json.clone());
                    action(
                        (format!("{key}-copy-json"), "figure-copy-json"),
                        if copied {
                            ("check", Some(rgb(EMERALD).into()))
                        } else {
                            ("copy", None)
                        },
                        copy_label(copied).into(),
                        reply,
                        move |root, _, cx| root.copy_code(&copy_key, &json, JSON_COPIED_FOR, cx),
                    )
                }),
        );
    div()
        .debug_selector(|| "figure".to_owned())
        .min_w_0()
        .flex()
        .flex_col()
        .child(as_its_words(part.into_any_element()))
        .child(caption)
        .when(open, |figure| {
            figure.child(as_its_words(
                figure_table(&format!("{key}-shown"), &figure_data(&visual.table), md.picks, &path)
                    .debug_selector(|| "figure-shown-table".to_owned())
                    .mt(px(8.))
                    .into_any_element(),
            ))
        })
        .into_any_element()
}

/// `text`, a text of a figure in a box of its own, `key`, of `kind`, in `path`, to be picked from.
pub(super) fn said(md: &Md, path: &Path, kind: Kind, key: String, text: impl Into<SharedString>) -> AnyElement {
    let (key, text) = (SharedString::from(key), text.into());
    let mark = Mark::new(key.clone(), text.clone(), path.inside(key, kind), Copied::Drawn);
    md.piece(StyledText::new(text), mark)
}

/// A button under a figure (`ACTION`): its mark (`h-3.5 w-3.5`), in the text's color unless given its own, and what it
/// says (`h-7 gap-1 rounded-md px-2 text-[11.5px]`), muted, lit under the pointer (`hover:bg-surface-hover
/// hover:text-foreground`, `transition-colors`), ringed while the keys brought the focus to it (`focus-visible:ring-2
/// focus-visible:ring-ring`); pressed with a click, Enter or Space.
pub(super) fn action<F>(
    (id, selector): (String, &'static str),
    (mark, mark_color): (&'static str, Option<Hsla>),
    label: SharedString,
    reply: &Reply,
    press: F,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut super::Root, &mut Window, &mut gpui::Context<super::Root>) + 'static,
{
    let stop = reply.detail.stops.stop(id.clone(), reply.cx);
    stop.presses(
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector.to_owned())
            .flex_none()
            .h(px(28.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(4.))
            .rounded(px(RADIUS_MD))
            .whitespace_nowrap()
            .cursor_pointer(),
        BUTTON_KEYS,
        act(reply.cx, press),
    )
    .hover_along(move |button, along| {
        let text = mix_oklab(MUTED_FG().into(), FOREGROUND().into(), along);
        button
            .bg(mix_oklab(
                alpha(SURFACE_HOVER(), 0).into(),
                SURFACE_HOVER().into(),
                along,
            ))
            .text_color(text)
            .child(icon(mark, 14., mark_color.unwrap_or(text)))
            .child(label.clone())
    })
    .focus_ring(Some(&stop.focus))
    .ring_color(RING())
}

/// What a block being made says, with the name of the part it is for, as far as it is written.
pub(super) fn being_made_label(named: Option<&str>) -> String {
    match named {
        Some(name) => i18n::text_with("visuals-being-made-named", [("name", name.into())]),
        None => i18n::text("visuals-being-made").into(),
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
        Some(component) => i18n::text_with("visuals-not-drawn-named", [("name", component.into())]),
        None => i18n::text("visuals-not-drawn").into(),
    }
}

/// The line that counts the reasons not shown, when there are some.
pub(super) fn more_reasons(errors: usize) -> Option<String> {
    (errors > ERRORS_SHOWN)
        .then(|| i18n::text_with("visuals-more-reasons", [("count", i18n::plain(errors - ERRORS_SHOWN))]))
}

/// The key under which the block of `key` that cannot be drawn shows its source, once opened.
pub(super) fn source_key(key: &str) -> String {
    format!("{key}-source")
}

/// A block that cannot be drawn (`VisualError`): on amber (`rounded-xl border-amber-500/30 bg-amber-500/[0.06] p-3.5`,
/// 12.5px), 「図を描けませんでした（the part）」, its first reasons with where they are, a table of what of it can be
/// read, and 「元のブロックを見る」, which opens the block as code.
pub(super) fn not_drawn(key: &str, read: &Read, code: &str, md: &Md, reply: &Reply, path: &Path) -> AnyElement {
    let errors = &read.check.errors;
    let inside = path.inside(key.to_owned(), Kind::Block);
    let heading = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(AMBER_300))
        .child(icon("triangle-alert", 14., rgb(AMBER_300)).flex_none())
        .child(said(
            md,
            &inside,
            Kind::Paragraph,
            format!("{key}-not-drawn"),
            not_drawn_heading(read.check.component.as_deref()),
        ));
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
                .enumerate()
                .map(|(i, issue)| reason(&format!("{key}-reason-{i}"), &issue.path, &issue.message, md, &inside)),
        )
        .children(
            more_reasons(errors.len()).map(|more| said(md, &inside, Kind::Block, format!("{key}-more-reasons"), more)),
        );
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
        .children((read.loose.as_ref()).map(|table| {
            figure_table(key, &figure_data(table), md.picks, &inside)
                .mt(px(10.))
                .bg(BACKGROUND())
        }))
        .child(source(key, code, md, reply, path))
        .into_any_element()
}

/// A reason a block cannot be drawn: where it is, as code (`rounded bg-surface-raised px-1 py-0.5 font-mono
/// text-[11px] text-foreground/80`, `mr-1`), and what is wrong there. A text keeps one size in GPUI: the code is a box
/// of its own beside the text, set down to the text's baseline.
fn reason(key: &str, at: &str, message: &str, md: &Md, path: &Path) -> AnyElement {
    let path = path.inside(key.to_owned(), Kind::Block);
    let code = (!at.is_empty()).then(|| {
        let system = md.cx.text_system();
        let mono = system.resolve_font(&font(MONO));
        let (size, text) = (px(CODE_SIZE), px(12.5));
        let (ascent, descent) = (system.ascent(mono, size).abs(), system.descent(mono, size).abs());
        // The reason's baseline in its line (`leading-relaxed`), less the code's own over its box.
        let baseline = baseline(md, sans(), text, text * LEADING);
        div()
            .flex_none()
            .mt(baseline - ascent - px(CODE_Y))
            .mr(px(4.))
            .px(px(4.))
            .py(px(CODE_Y))
            .rounded(px(4.))
            .bg(HIGHLIGHT())
            .font_family(MONO)
            .text_size(size)
            .line_height(ascent + descent)
            .text_color(alpha(FOREGROUND(), 0xcc))
            .child({
                let at = SharedString::from(at.to_owned());
                let mark = Mark::new(format!("{key}-at"), at.clone(), path.clone(), Copied::Drawn);
                md.piece(mono_text(at), mark)
            })
    });
    div()
        .flex()
        .items_start()
        .children(code)
        .child(div().flex_1().min_w_0().child({
            let message = SharedString::from(message.to_owned());
            let mark = Mark::new(format!("{key}-message"), message.clone(), path, Copied::Drawn);
            md.piece(StyledText::new(message), mark)
        }))
        .into_any_element()
}

/// Where the baseline of a line `line` high, of `face` at `size`, is from its top, as GPUI sets the text in it: the
/// room the text leaves split above and under it.
fn baseline(md: &Md, face: &'static str, size: Pixels, line: Pixels) -> Pixels {
    let system = md.cx.text_system();
    let id = system.resolve_font(&font(face));
    let (ascent, descent) = (system.ascent(id, size).abs(), system.descent(id, size).abs());
    (line - ascent - descent) / 2. + ascent
}

/// The size of a figure's source (`font-mono text-[11px]`).
const SOURCE_SIZE: f32 = 11.;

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
fn source(key: &str, code: &str, md: &Md, reply: &Reply, path: &Path) -> impl IntoElement + use<> {
    let open_key = source_key(key);
    let open = reply.detail.toggled.contains(&open_key);
    let stop = md.stops.stop(open_key.clone(), md.cx);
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
                .child(i18n::text("visuals-show-block")),
            BUTTON_KEYS,
            act(reply.cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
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

    // `LAYOUT`: the parts with no surface of their own go on a tile; those that show the title themselves have no
    // heading over them; the table has no 「表で見る」.
    #[test]
    fn each_part_sits_in_its_figure_as_gasho_web_s_layout_says() {
        let at = |component| {
            let Layout {
                surface,
                self_titled,
                no_table,
            } = layout(component);
            (surface, self_titled, no_table)
        };
        assert_eq!(at("stat-card"), (false, false, false));
        assert_eq!(at("bar-chart"), (true, false, false));
        assert_eq!(at("donut-chart"), (true, false, false));
        assert_eq!(at("funnel-chart"), (true, false, false));
        assert_eq!(at("interactive-area-chart"), (true, true, false));
        assert_eq!(at("activity-heatmap"), (true, false, false));
        assert_eq!(at("traffic-card"), (false, true, false));
        assert_eq!(at("earnings"), (false, true, false));
        assert_eq!(at("candlestick-chart"), (false, false, false));
        assert_eq!(at("data-table"), (false, false, true));
    }

    #[test]
    fn what_the_buttons_under_a_figure_say_is_gasho_web_s() {
        assert_eq!(
            (table_label(false), table_label(true)),
            ("表で見る".into(), "表を閉じる".into())
        );
        assert_eq!(
            (copy_label(false), copy_label(true)),
            ("JSON をコピー".into(), "コピーしました".into())
        );
        assert_eq!(JSON_COPIED_FOR, Duration::from_millis(1600));
    }

    // 4rtofl/Gasho.Web#348's `TILE` and `TILE_SHADOW`: the ring (`ring-1 ring-white/[0.07]`) drawn over the shadows,
    // the first of them over the other.
    #[test]
    fn a_figure_s_tile_has_the_ring_over_the_shadow_of_the_tiles() {
        let shadows = tile_shadow();
        assert_eq!(shadows.len(), 3);
        let [far, near, ring] = [&shadows[0], &shadows[1], &shadows[2]];
        assert_eq!(
            (far.offset, far.blur_radius, far.spread_radius),
            (point(px(0.), px(18.)), px(18.), px(-28.))
        );
        assert_eq!(far.color, gpui::hsla(0., 0., 0., 0.2));
        assert_eq!(
            (near.offset, near.blur_radius, near.spread_radius),
            (point(px(0.), px(1.)), px(1.), px(0.))
        );
        assert_eq!(near.color, gpui::hsla(0., 0., 0., 0.04));
        assert_eq!(ring, &tile_ring()[0]);
        assert_eq!((ring.blur_radius, ring.spread_radius), (px(0.), px(1.)));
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

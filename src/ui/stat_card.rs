// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's Stat Card (`components/ui/stat-card.tsx`): egpui's, a number tile with a meter or with a trend, which
//! the pointer or the arrow keys scrub along.

use crate::ui::theme::{NEUTRAL_300, Shade, overlay, rgb};

use egpui::motion::{Easing, Tween};
use gasho_gpui::dashboard::compact;
use gasho_gpui::i18n::{self, grouped};
use gpui::{AnyElement, BoxShadow, Div, Hsla, SharedString, div, hsla, prelude::*, px};

use super::ScrollFocus;
use super::anim::{lit_along, mix_oklab};
use super::icons::icon;
use super::theme::{BACKGROUND, RADIUS_2XL, SUBTLE_FG, SUBTLE_ON_GRAY, alpha, css_shadow, with_ring};
use super::tooltip;

/// The accent of a single series (`CHART_BLUE`).
pub const CHART_BLUE: u32 = 0x3987e5;
/// The accents of a meter that asks for attention, a deeper amber and red on Light's pale track.
pub const CHART_AMBER: Shade = Shade::new(0xf59e0b, 0xd97706);
pub const CHART_RED: Shade = Shade::new(0xef4444, 0xdc2626);
/// The number.
const VALUE: Shade = Shade::new(0xfafafa, 0x0a0a0a);
/// The number, but on a narrow window (`text-[28px] sm:text-[30px]`).
const VALUE_SIZE: f32 = 30.;
const NARROW_VALUE_SIZE: f32 = 28.;
/// The window narrower than which the number is smaller (Tailwind's `sm`, 40rem).
pub(super) const NARROW: f32 = 640.;

/// `TILE_SHADOW`, `0 1px 2px rgba(0,0,0,0.04), 0 18px 36px -28px rgba(0,0,0,0.2)`, the first drawn over the other.
fn tile_shadow() -> Vec<BoxShadow> {
    vec![
        css_shadow(0., 18., 36., -28., hsla(0., 0., 0., 0.2)),
        css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)),
    ]
}

/// A tile's frame and shadow, both box-shadows as gasho-web draws them (4rtofl/Gasho.Web#348): `TILE`'s `ring-1
/// dark:ring-white/[0.07]`, out from its edge, over [`tile_shadow`].
pub(super) fn tile_frame() -> Vec<BoxShadow> {
    with_ring(tile_shadow(), 1., overlay(0x12))
}

/// A number tile's frame, `along` of the way to the ring a key's focus puts in place of `TILE`'s (gasho-web's
/// `focus-visible:ring-2 dark:focus-visible:ring-white/40`, the same box-shadow): [`tile_frame`] at 0.
fn card_frame(along: f32) -> Vec<BoxShadow> {
    with_ring(
        tile_shadow(),
        1. + along,
        mix_oklab(overlay(0x12).into(), overlay(0x66).into(), along),
    )
}

/// The surface of every tile on the home screen (the Stat Card's, `TILE`): as the page's ground, in [`tile_frame`].
pub(super) fn tile_surface() -> Div {
    div()
        // Let intrinsic content size the grid tracks before stretching the tile to fill its cell.
        .w_full()
        .flex_grow(1.)
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .text_color(NEUTRAL_300())
        .shadow(tile_frame())
}

/// A number tile.
pub(super) struct StatCard {
    /// Its parts are told apart by it, whatever language its label is in.
    pub(super) id: &'static str,
    pub(super) label: SharedString,
    pub(super) icon: &'static str,
    pub(super) value: u64,
    /// How the number is written, as it counts too.
    pub(super) format: fn(f64) -> String,
    /// A color for a number that asks for attention.
    pub(super) value_color: Option<Shade>,
    /// The line under the number.
    pub(super) period: SharedString,
    /// Without a trend: a thin meter at the bottom, `value` out of a total, in a color.
    pub(super) meter: Option<(usize, Shade)>,
    pub(super) trend: Option<CardTrend>,
}

/// A number tile's trend, which it draws and is scrubbed along.
pub(super) struct CardTrend {
    pub(super) steps: Vec<u64>,
    /// What each step is, under the number while it is scrubbed to.
    pub(super) labels: Vec<String>,
    /// The period before, which the pill tells the change from, and what it says of it.
    pub(super) previous: Option<u64>,
    pub(super) previous_label: SharedString,
    /// Gives the tile the keys, and keeps it in view as they come to it.
    pub(super) focus: ScrollFocus,
    /// A key gave it the focus: egpui rings it then (`focus-visible:ring-2`), in place of its frame.
    pub(super) keyed: bool,
}

pub(super) fn neutral_delta(c: &mut egpui::StatCardColors) {
    c.good = c.flat;
    c.bad = c.flat;
    c.good_background = c.flat_background;
    c.bad_background = c.flat_background;
}

fn styled_tile(
    tile: egpui::StatCard,
    wide: bool,
    edit: impl Fn(&mut egpui::StatCardColors) + 'static,
) -> egpui::StatCard {
    let value_size = if wide { VALUE_SIZE } else { NARROW_VALUE_SIZE };
    let (ground, text, subtle) = (BACKGROUND(), NEUTRAL_300(), SUBTLE_FG());
    tile.fill(true)
        .pulse(false)
        .dashed_cursor(false)
        .keep_on_press_outside(true)
        .tabular_value(false)
        .metrics(move |m| {
            m.value_size = value_size;
            m.wrap_header = true;
            m.header_gap = 8.;
            m.latest_radius = 4.;
            m.latest_ring = 2.;
            m.area_opacity = 0.22;
            // The focus's ring is the frame's ([`card_frame`]), not egpui's outline.
            m.focus_ring_width = 0.;
        })
        .colors(move |c| {
            c.background = ground.into();
            c.text = text.into();
            c.label = subtle.into();
            c.value = rgb(VALUE).into();
            c.sub = subtle.into();
            c.flat = SUBTLE_ON_GRAY().into();
            c.flat_background = overlay(0x0f).into();
            edit(c);
            c.cursor_line = Hsla::from(overlay(0xff)).opacity(0.2);
        })
        .motion(|m| {
            m.area_ease = Easing::EASE_OUT;
            m.cursor_fade = Tween::new(0.12, Easing::EASE_OUT);
        })
}

/// `tile` as [`styled_tile`] draws it, in its frame, which turns into the focus's ring as a key gives it the focus
/// (`keyed`), over `transition-[box-shadow] duration-200`.
pub(super) fn framed_tile(
    id: SharedString,
    keyed: bool,
    tile: egpui::StatCard,
    wide: bool,
    edit: impl Fn(&mut egpui::StatCardColors) + 'static,
) -> impl IntoElement {
    lit_along(
        id,
        keyed,
        gasho_gpui::motion::Tween::TRANSITION.lasting(200),
        move |_, along| {
            let frame = card_frame(along);
            styled_tile(tile, wide, move |c| {
                edit(c);
                c.shadow = frame.clone();
            })
            .into_any_element()
        },
    )
}

/// The tile of `card`, its number smaller on a narrow window; still where the OS asks for less motion.
pub(super) fn stat_card(card: StatCard, wide: bool, reduced: bool) -> AnyElement {
    let id = card.id;
    let value_color = rgb(card.value_color.unwrap_or(VALUE));
    let keyed = card.trend.as_ref().is_some_and(|trend| trend.keyed);
    let mut tile = egpui::StatCard::new(SharedString::from(format!("stat-{id}")), card.label, card.value as f64)
        .color(Hsla::from(rgb(CHART_BLUE)))
        .format(card.format)
        .period(card.period)
        .animated(!reduced)
        .leading(icon(card.icon, 14., SUBTLE_FG()))
        .delta_pill(false);
    let mut scroll = None;
    if let Some(trend) = card.trend {
        let what = trend.previous_label;
        tile = tile
            .trend(trend.steps.iter().map(|&step| step as f64).collect())
            .trend_labels(trend.labels.into_iter().map(SharedString::from).collect())
            .delta_pill(trend.previous.is_some_and(|previous| previous != 0))
            .delta_tooltip(tooltip::text(what))
            .focus_handle(&trend.focus.handle);
        if let Some(previous) = trend.previous {
            tile = tile.previous(previous as f64);
        }
        scroll = Some(trend.focus.layout);
    } else if let Some((total, color)) = card.meter {
        let share = if total > 0 {
            card.value as f32 / total as f32
        } else {
            0.
        };
        tile = tile.footer(
            div()
                .h(px(6.))
                .rounded_full()
                .overflow_hidden()
                .bg(alpha(color, 0x29))
                .child(super::home::meter_fill(
                    SharedString::from(format!("meter-{id}")),
                    share,
                    color,
                )),
        );
    }
    div()
        .id(SharedString::from(format!("stat-tile-{id}")))
        .debug_selector(move || format!("stat-card-{id}"))
        .w_full()
        .flex_grow(1.)
        .min_w_0()
        .flex()
        .flex_col()
        .when_some(scroll, |wrapper, scroll| wrapper.track_scroll(&scroll))
        .child(framed_tile(
            SharedString::from(format!("stat-ring-{id}")),
            keyed,
            tile,
            wide,
            move |c| {
                c.value = value_color.into();
                neutral_delta(c);
            },
        ))
        .into_any_element()
}

/// A count as gasho-web writes it as it counts: to a tenth at most, in groups of three (`ja-JP`).
pub(super) fn tenths(value: f64) -> String {
    let tenths = (value * 10.).round().max(0.) as u64;
    match tenths % 10 {
        0 => grouped(tenths / 10),
        fraction => grouped(tenths / 10) + &i18n::decimal(&format!(".{fraction}")),
    }
}

/// Tokens as gasho-web writes them as they count: whole below ten thousand, else at a glance ([`compact`]).
pub(super) fn tokens(value: f64) -> String {
    let whole = value.round().max(0.) as u64;
    if value < 10_000. {
        grouped(whole)
    } else {
        compact(whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 4rtofl/Gasho.Web#348: `TILE`'s `ring-1 dark:ring-white/[0.07]` over `TILE_SHADOW`, all box-shadows: the ring 1px
    // out from the edge, unblurred, drawn over the shadow (last here, as gpui paints).
    #[test]
    fn a_tile_draws_its_ring_over_its_shadow() {
        let [far, near, ring] = <[BoxShadow; 3]>::try_from(tile_frame()).unwrap();
        assert_eq!(far, css_shadow(0., 18., 36., -28., hsla(0., 0., 0., 0.2)));
        assert_eq!(near, css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)));
        assert_eq!(ring, css_shadow(0., 0., 0., 1., alpha(0xffffff, 0x12)));
        assert_eq!(tile_shadow(), [far, near]);
    }

    // `focus-visible:ring-2 dark:focus-visible:ring-white/40` in place of `TILE`'s ring, over `duration-200`.
    #[test]
    fn a_number_tile_s_frame_turns_into_the_focus_s_ring() {
        assert_eq!(card_frame(0.), tile_frame());
        let [far, near, ring] = <[BoxShadow; 3]>::try_from(card_frame(1.)).unwrap();
        assert_eq!([far, near], <[BoxShadow; 2]>::try_from(tile_shadow()).unwrap());
        assert_eq!(ring, css_shadow(0., 0., 0., 2., alpha(0xffffff, 0x66)));
    }

    #[test]
    fn numbers_count_as_gasho_web_writes_them() {
        assert_eq!(tenths(0.), "0");
        assert_eq!(tenths(2.96), "3");
        assert_eq!(tenths(2.34), "2.3");
        assert_eq!(tenths(12_345.67), "12,345.7");
        assert_eq!(tokens(1_234.5), "1,235");
        assert_eq!(tokens(75_808.), "7.6万");
    }
}

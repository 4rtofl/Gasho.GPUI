// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's dark theme (`.dark` of `apps/web/src/index.css`, its oklch values in sRGB) and the few pieces every
//! screen is drawn with: neutral grounds, white text, a white primary button, and amber, emerald, sky and violet only
//! for the states of sessions. The colors a theme plugin can set (`--background` …, the neutral grays) are read as the
//! screen is drawn ([`palette`]); Tailwind's other colors are the constants here, each with what Light has in its place
//! ([`Shade`]).

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use gasho_gpui::i18n;
use gasho_gpui::motion::Tween;
use gpui::{
    AnyElement, App, BoxShadow, ClipboardItem, ElementId, FontFeatures, Hsla, IntoElement, ParentElement, Rgba,
    SharedString, Styled, div, hsla, point, prelude::*, px, relative, rems,
};

use super::anim::{self, HoverColors, HoverColorsExt, Hovered, Slots, TransitionExt};
use super::fonts::mono_text;
use super::icons::icon;

#[cfg(feature = "canary")]
pub(super) mod builtin;
mod palette;
mod shades;
pub use palette::*;
pub use shades::*;

/// amber-500: working, waiting for an answer.
pub const AMBER: Shade = Shade::washing(0xfe9a00, 0xe17100);
/// emerald-500: idle, online.
pub const EMERALD: Shade = Shade::washing(0x00bc7d, 0x009966);
/// sky-500: a question (AskUserQuestion), work in the background.
pub const SKY: Shade = Shade::washing(0x00a6f4, 0x0084d1);
/// violet-500: a plan (ExitPlanMode).
pub const VIOLET: Shade = Shade::washing(0x8e51ff, 0x7f22fe);
/// amber-500 and emerald-500 of words, which Light draws deeper than a dot or an icon.
pub const AMBER_TEXT: Shade = Shade::washing(0xfe9a00, 0xbb4d00);
pub const EMERALD_TEXT: Shade = Shade::washing(0x00bc7d, 0x007a55);

// The other shades of Tailwind 4's palette gasho-web draws with: `tailwindcss/theme.css` 4.3.5, its oklch in sRGB. In
// Light each is another step of its color: for text one that has 4.5:1 on the grounds, on the color's own `soft` too, and
// for a ground or a border a pale one. Those that are numbers are grounds of white icons and words, in every theme.
pub const AMBER_50: Shade = Shade::new(0xfffbeb, 0x461901);
pub const AMBER_100: Shade = Shade::new(0xfef3c6, 0x7b3306);
pub const AMBER_200: Shade = Shade::new(0xfee685, 0x973c00);
pub const AMBER_300: Shade = Shade::washing(0xffd230, 0x973c00);
pub const AMBER_400: Shade = Shade::washing(0xffb900, 0x973c00);
pub const AMBER_900: Shade = Shade::new(0x7b3306, 0xfee685);
pub const AMBER_950: Shade = Shade::new(0x461901, 0xfef3c6);
pub const CYAN: Shade = Shade::washing(0x00b8db, 0x0092b8);
pub const CYAN_200: Shade = Shade::new(0xa2f4fd, 0x005f78);
pub const CYAN_300: Shade = Shade::washing(0x53eafd, 0x007595);
pub const EMERALD_300: Shade = Shade::washing(0x5ee9b5, 0x006045);
pub const EMERALD_400: Shade = Shade::washing(0x00d492, 0x007a55);
pub const EMERALD_700: u32 = 0x007a55;
pub const EMERALD_950: Shade = Shade::new(0x002c22, 0xd0fae5);
pub const SKY_200: Shade = Shade::new(0xb8e6fe, 0x00598a);
pub const SKY_300: Shade = Shade::washing(0x74d4ff, 0x0069a8);
pub const SKY_400: Shade = Shade::washing(0x00bcff, 0x0069a8);
pub const SKY_600: u32 = 0x0084d1;
pub const SKY_900: Shade = Shade::new(0x024a70, 0xb8e6fe);
pub const SKY_950: Shade = Shade::new(0x052f4a, 0xf0f9ff);
pub const VIOLET_200: Shade = Shade::new(0xddd6ff, 0x5d0ec0);
pub const VIOLET_300: Shade = Shade::washing(0xc4b4ff, 0x7008e7);
pub const VIOLET_400: Shade = Shade::washing(0xa684ff, 0x7f22fe);
pub const VIOLET_600: u32 = 0x7f22fe;
pub const INDIGO_600: u32 = 0x4f39f6;
pub const BLUE_300: Shade = Shade::washing(0x8ec5ff, 0x1447e6);
pub const BLUE_400: Shade = Shade::washing(0x51a2ff, 0x155dfc);
// red-400 is DESTRUCTIVE.
pub const RED_200: Shade = Shade::new(0xffc9c9, 0x9f0712);
pub const RED_300: Shade = Shade::washing(0xffa2a2, 0xc10007);
pub const RED_400: Shade = Shade::washing(0xff6467, 0xc10007);
pub const RED_500: Shade = Shade::washing(0xfb2c36, 0xe7000b);
pub const RED_600: u32 = 0xe7000b;
#[cfg(any(test, feature = "canary"))]
pub const ROSE_300: Shade = Shade::new(0xffa1ad, 0xc70036);
pub const ROSE_500: Shade = Shade::washing(0xff2056, 0xc70036);
pub const ROSE_600: u32 = 0xec003f;
pub const ORANGE_700: u32 = 0xca3500;
pub const RADIUS_SM: f32 = 6.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 10.0;
pub const RADIUS_XL: f32 = 14.0;
pub const RADIUS_2XL: f32 = 18.0;
/// The message box of the session screen.
pub const RADIUS_COMPOSER: f32 = 24.0;

/// `text-xs`'s line as a ratio of its size: 16px over 12px.
const XS_LINE: f32 = 1. / 0.75;
/// `text-sm`'s line as a ratio of its size: 20px over 14px.
const SM_LINE: f32 = 1.25 / 0.875;

/// Tailwind 4's text utilities as gasho-web uses them. Its sizes `text-xs` … `text-3xl` each come with their line
/// height (`--text-xs--line-height` …, `tailwindcss/theme.css`), where gpui's `text_xs()` and the like set the size
/// alone and leave the line to what they are in: the root's 1.5 times the size (`leading_normal`), as gasho-web's
/// `html`. The line height is a ratio of the size, unitless as Tailwind's is, so text sized in px under it is set on
/// lines of the same ratio, as in CSS.
pub trait TwText: Styled + Sized {
    /// `text-xs`: 12px on lines of 16px.
    fn tw_text_xs(self) -> Self {
        self.text_size(rems(0.75)).line_height(relative(XS_LINE))
    }

    /// `text-xs` in the conversation, whose sizes gasho-web's `.chat-text` multiplies by the size picked in the settings
    /// (`--chat-scale`): 12px times `scale`, on lines of `text-xs`'s ratio.
    fn tw_text_xs_by(self, scale: f32) -> Self {
        self.text_size(px(12. * scale)).line_height(relative(XS_LINE))
    }

    /// `text-sm`: 14px on lines of 20px.
    fn tw_text_sm(self) -> Self {
        self.text_size(rems(0.875)).line_height(relative(SM_LINE))
    }

    /// `text-sm` in the conversation, as [`Self::tw_text_xs_by`]: 14px times `scale`, on lines of `text-sm`'s ratio.
    fn tw_text_sm_by(self, scale: f32) -> Self {
        self.text_size(px(14. * scale)).line_height(relative(SM_LINE))
    }

    /// `text-base`: 16px on lines of 24px.
    fn tw_text_base(self) -> Self {
        self.text_size(rems(1.)).line_height(relative(1.5))
    }

    /// `text-lg`: 18px on lines of 28px.
    fn tw_text_lg(self) -> Self {
        self.text_size(rems(1.125)).line_height(relative(1.75 / 1.125))
    }

    /// `text-xl`: 20px on lines of 28px.
    fn tw_text_xl(self) -> Self {
        self.text_size(rems(1.25)).line_height(relative(1.75 / 1.25))
    }

    /// `text-3xl`: 30px on lines of 36px.
    fn tw_text_3xl(self) -> Self {
        self.text_size(rems(1.875)).line_height(relative(2.25 / 1.875))
    }

    /// `leading-normal`: lines 1.5 times the size, as Tailwind's preflight sets `html`'s, and so the text's of
    /// gasho-web that sets no line of its own.
    fn leading_normal(self) -> Self {
        self.line_height(relative(1.5))
    }

    /// `leading-relaxed`: lines 1.625 times the size, which gasho-web sets for text to be read at length, such as the
    /// conversation's.
    fn leading_relaxed(self) -> Self {
        self.line_height(relative(1.625))
    }

    /// `tabular-nums`: every digit as wide as the others (OpenType `tnum`), so numbers keep their places in a column
    /// and as they change.
    fn tabular_nums(mut self) -> Self {
        static TNUM: LazyLock<FontFeatures> = LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
        self.text_style().font_features = Some(TNUM.clone());
        self
    }
}

impl<E: Styled> TwText for E {}

/// Draws every window in the theme's `values` from now on ([`set`]), egpui's components with them. Whether a color
/// changed.
pub(super) fn draw_with(values: &BTreeMap<String, String>, cx: &mut App) -> bool {
    let changed = set(values);
    if changed {
        set_egpui_theme(cx);
        cx.refresh_windows();
    }
    changed
}

/// Sets egpui's theme, which its components draw with, in the colors in use: run it again as [`set`] changes them.
pub(super) fn set_egpui_theme(cx: &mut App) {
    cx.set_global(egpui_theme());
}

fn egpui_theme() -> egpui::Theme {
    let ring = alpha(RING(), 0x80).into();
    let primary = Hsla::from(PRIMARY());
    let base = if is_light() {
        egpui::Theme::light()
    } else {
        egpui::Theme::dark()
    };
    egpui::Theme {
        bg: BACKGROUND().into(),
        surface: SURFACE().into(),
        surface_hover: SURFACE_HOVER().into(),
        surface_raised: SURFACE_RAISED().into(),
        border: border().into(),
        border_hover: border_hover().into(),
        border_subtle: border().into(),
        text_primary: FOREGROUND().into(),
        text_secondary: MUTED_FG().into(),
        text_subtle: MUTED_FG().into(),
        text_muted: SUBTLE_FG().into(),
        text_disabled: SUBTLE_FG().into(),
        accent: primary,
        accent_subtle: primary.opacity(0.06),
        accent_glow: primary.opacity(0.08),
        accent_ring: ring,
        indicator_active: ring,
        destructive: DESTRUCTIVE().into(),
        font_sans: super::fonts::sans().into(),
        font_mono: MONO.into(),
        // egpui's `rounded_sm` to `rounded_2xl` are then Gasho's `RADIUS_SM` to `RADIUS_2XL`.
        radius: px(RADIUS_LG),
        ..base
    }
}

/// `color` at `alpha` of 255, as Tailwind's `/10` … (`bg-amber-500/30` is `alpha(AMBER, 0x4d)`).
pub fn alpha(color: impl Tint, alpha: u8) -> Rgba {
    let color = color.wash();
    Rgba {
        a: color.a * f32::from(alpha) / 255.,
        ..color
    }
}

/// A layer of CSS's `box-shadow`, `x y blur spread color`, as CSS draws it. gpui blurs a shadow by its `blur_radius`
/// taken as the Gaussian's standard deviation, and CSS by half the blur it is given (CSS Backgrounds 3, "Shadow Blur"):
/// given CSS's blur as it is, gpui's shadow would spread twice as far.
pub fn css_shadow(x: f32, y: f32, blur: f32, spread: f32, color: impl Into<Hsla>) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(x), px(y)),
        blur_radius: px(blur / 2.),
        spread_radius: px(spread),
        inset: false,
    }
}

/// `ring-{width}` in `color` over `shadows`: a shadow `width` out from the edge, unblurred, which CSS draws over the
/// element's shadow as Tailwind lists it first.
pub fn with_ring(mut shadows: Vec<BoxShadow>, width: f32, color: impl Into<Hsla>) -> Vec<BoxShadow> {
    shadows.push(css_shadow(0., 0., 0., width, color));
    shadows
}

/// Tailwind v4's shadows (`--shadow-*` of its theme), as CSS draws them ([`css_shadow`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwShadow {
    /// `shadow-sm`.
    Sm,
    /// `shadow-md`.
    Md,
    /// `shadow-lg`.
    Lg,
    /// `shadow-xl`.
    Xl,
    /// `shadow-2xl`.
    Xl2,
}

impl TwShadow {
    /// Its layers, each `x y blur spread` in black at its opacity: `shadow-lg` is `0 10px 15px -3px rgb(0 0 0 / 0.1), 0
    /// 4px 6px -4px rgb(0 0 0 / 0.1)`.
    fn values(self) -> &'static [(f32, f32, f32, f32, f32)] {
        match self {
            Self::Sm => &[(0., 1., 3., 0., 0.1), (0., 1., 2., -1., 0.1)],
            Self::Md => &[(0., 4., 6., -1., 0.1), (0., 2., 4., -2., 0.1)],
            Self::Lg => &[(0., 10., 15., -3., 0.1), (0., 4., 6., -4., 0.1)],
            Self::Xl => &[(0., 20., 25., -5., 0.1), (0., 8., 10., -6., 0.1)],
            Self::Xl2 => &[(0., 25., 50., -12., 0.25)],
        }
    }

    /// Its layers, as gpui draws them: in turn, so that the first CSS lists is drawn over the others.
    pub fn layers(self) -> Vec<BoxShadow> {
        self.values()
            .iter()
            .rev()
            .map(|&(x, y, blur, spread, opacity)| css_shadow(x, y, blur, spread, hsla(0., 0., 0., opacity)))
            .collect()
    }

    /// Its layers in `color` in place of their own (`shadow-black/50`).
    pub fn colored(self, color: impl Into<Hsla>) -> Vec<BoxShadow> {
        let color = color.into();
        self.layers()
            .into_iter()
            .map(|layer| BoxShadow { color, ..layer })
            .collect()
    }
}

/// A color at 10%, for the ground of a mark in it.
pub fn soft(color: impl Tint) -> Rgba {
    alpha(color, 0x1a)
}

/// A color at 40%, for the border of a card in it.
pub fn edge(color: impl Tint) -> Rgba {
    alpha(color, 0x66)
}

/// A monospace font each platform has; GPUI falls back to its own when it is missing. The web has none a page can
/// name: `fonts::load` adds it there.
pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "Liberation Mono"
};

fn button_base(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
) -> gpui::Stateful<gpui::Div> {
    let marked = mark.is_some();
    div()
        .id(id)
        .h_8()
        .px_3()
        .flex()
        .flex_none()
        .whitespace_nowrap()
        .items_center()
        .justify_center()
        .gap_1()
        .when(marked, |b| b.gap(px(6.)))
        .rounded(px(RADIUS_MD))
        .tw_text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .children(mark)
        .child(label.into())
}

/// A command to run on a machine, copied with a click (gasho-web's `CommandLine`, `components/command-line.tsx`): 6px
/// under what it follows, as gasho-web's own `mt-1.5`, so that the screens using it add no room of their own.
pub(super) fn command_line(id: impl Into<ElementId>, command: String) -> Hovered<gpui::Stateful<gpui::Div>> {
    let color = alpha(FOREGROUND(), 0xcc);
    div()
        .id(id)
        .mt(px(6.))
        .flex()
        .items_start()
        .gap_2()
        .w_full()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_MD))
        .border_1()
        .bg(BACKGROUND())
        .font_family(MONO)
        .text_size(px(11.))
        .text_color(color)
        .cursor_pointer()
        .tooltip(super::tooltip::text(i18n::text("common-copy")))
        .hover_colors(HoverColors::default().border(border(), border_hover()))
        .child(
            div()
                .debug_selector(|| "command-line-text".into())
                .flex_1()
                .min_w_0()
                .child(mono_text(command.clone())),
        )
        .child(
            icon("copy", 14., color)
                .debug_selector(|| "command-line-copy".into())
                .mt(px(2.)),
        )
        .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(command.clone())))
}

/// The primary button: white, with black text. Under the pointer it is drawn at 90% at once (gasho-web's
/// `BUTTON_PRIMARY`, whose `transition-colors` leaves its opacity out).
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    button_marked(id, label, None, enabled)
}

/// [`button`] with `mark` before its label, 6px from it as gasho-web puts an icon there (`mr-1.5`, `gap-1.5`).
pub(super) fn button_marked(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    button_base(id, label, mark)
        .bg(PRIMARY())
        .text_color(PRIMARY_FG())
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
        .hover_now(move |b| if enabled { b.opacity(0.9) } else { b })
}

/// A secondary button, for what is less often pressed.
pub fn quiet_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    let hovered = if enabled {
        rgb(Shade::new(0x303030, 0xd4d4d4))
    } else {
        SECONDARY()
    };
    button_base(id, label, None)
        .text_color(FOREGROUND())
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
        .hover_colors(HoverColors::default().bg(SECONDARY(), rgb(hovered)))
}

/// gasho-web's `Switch` (`components/ui/switch.tsx`): a track 36 by 20, white at 15% while off and the primary while
/// on, with a knob 16 across that slides from 3px in at its left to 3px in at its right as it turns on. The track's
/// color moves with the knob (`transition-colors`, `transition-transform`); the knob's own color changes at once.
/// Disabled, it is drawn at half.
pub(super) fn switch(id: impl Into<ElementId>, on: bool, enabled: bool) -> gpui::Stateful<gpui::Div> {
    let knob = rgb(if on { PRIMARY_FG() } else { FOREGROUND() });
    div()
        .id(id)
        .flex_none()
        .w(px(36.))
        .h(px(20.))
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.cursor_not_allowed().opacity(0.5))
        .child(div().size_full().relative().rounded_full().with_transition(
            "track",
            if on { 1. } else { 0. },
            Tween::TRANSITION,
            move |track, along| {
                track
                    .bg(anim::mix_oklab(input_border().into(), PRIMARY().into(), along))
                    .child(
                        div()
                            .debug_selector(|| "switch-knob".into())
                            .absolute()
                            .top(px(2.))
                            .left(px(3. + 14. * along))
                            .size(px(16.))
                            .rounded_full()
                            .bg(knob)
                            .shadow(TwShadow::Sm.layers()),
                    )
            },
        ))
}

/// A small round mark of a state.
pub fn dot(color: impl Tint) -> impl IntoElement {
    div().flex_none().size(px(8.)).rounded_full().bg(color.tint())
}

/// Whether the dot of a state pings: while the state is one of work (gasho-web's `StatusDot` while busy or waiting,
/// `Badge`'s `pulse`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ping {
    Still,
    Pinging,
}

impl Ping {
    pub(super) fn if_working(working: bool) -> Self {
        if working { Self::Pinging } else { Self::Still }
    }
}

/// The round mark of a state, `size` across, pinging or still. A pinging one is laid out `over` the layer of the cached
/// view it is drawn in, where there is one, as [`anim::Motion::over`]; `id` names its ping there among the layer's.
pub(super) fn state_dot(
    id: impl Into<ElementId>,
    color: impl Tint,
    size: f32,
    ping: Ping,
    over: Option<&Slots>,
) -> AnyElement {
    match (ping, over) {
        (Ping::Still, _) => div()
            .flex_none()
            .size(px(size))
            .rounded_full()
            .bg(color.tint())
            .into_any_element(),
        (Ping::Pinging, Some(layer)) => anim::pinging_dot(id, color, size).over(layer).into_any_element(),
        (Ping::Pinging, None) => anim::pinging_dot(id, color, size).into_any_element(),
    }
}

/// What stands for a state where gasho-web shows its `StatusDot`: a dot of the state's color, pinging or still, or a
/// bell in its place while a response or a question has not been seen yet, or the mark of an error where one stopped
/// the session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum StatusDot {
    Dot { color: Rgba, ping: Ping },
    Bell,
    Failed,
}

/// `dot`, `size` across (a bell spills out of it), laid out `over` the layer of the cached view it is drawn in, where
/// there is one, when it moves. `id` names its ping among the layer's parts; its bell is named apart from it, for the
/// bell that comes in place of a pinging dot to shake as it comes.
pub(super) fn status_dot(id: impl Into<ElementId>, dot: StatusDot, size: f32, over: Option<&Slots>) -> AnyElement {
    match dot {
        StatusDot::Dot { color, ping } => state_dot(id, color, size, ping, over),
        StatusDot::Failed => {
            // Over the dot's place, as the bell is.
            const MARK: f32 = 14.;
            let from = px((size - MARK) / 2.);
            div()
                .relative()
                .flex_none()
                .size(px(size))
                .child(
                    super::icons::icon("circle-alert", MARK, rgb(RED_400))
                        .absolute()
                        .left(from)
                        .top(from),
                )
                .into_any_element()
        }
        StatusDot::Bell => {
            let bell = anim::shaking_bell(ElementId::NamedChild(Arc::new(id.into()), "bell".into()), size);
            match over {
                Some(layer) => bell.over(layer).into_any_element(),
                None => bell.into_any_element(),
            }
        }
    }
}

/// `animate-spin` on the Lucide icon `name`, `size` across, in what is drawn at `opacity`. It is laid out `over` the
/// layer of the cached view it is drawn in, which draws it apart from what it is in: the opacity is put in its color.
pub(super) fn spinning(
    id: impl Into<ElementId>,
    name: &'static str,
    size: f32,
    color: impl Into<Hsla>,
    opacity: f32,
    over: &Slots,
) -> AnyElement {
    anim::spinner(id, name, size, color.into().opacity(opacity))
        .over(over)
        .into_any_element()
}

/// `text` cut to at most `max` characters, marked where it was cut.
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Refineable, TextStyle};

    use super::*;

    /// Each layer's `(y, σ, spread)` and opacity, the last drawn over the others.
    fn layers(shadows: &[BoxShadow]) -> Vec<(f32, f32, f32, f32)> {
        shadows
            .iter()
            .map(|s| {
                assert_eq!(s.offset.x, px(0.));
                (
                    f32::from(s.offset.y),
                    f32::from(s.blur_radius),
                    f32::from(s.spread_radius),
                    s.color.a,
                )
            })
            .collect()
    }

    #[test]
    fn a_shadow_is_blurred_by_half_css_s_blur_as_gpui_takes_it_for_the_gaussian_s_sigma() {
        // `0 10px 30px rgba(0,0,0,0.6)`.
        assert_eq!(
            layers(&[css_shadow(0., 10., 30., 0., hsla(0., 0., 0., 0.6))]),
            [(10., 15., 0., 0.6)]
        );
        // `shadow-lg`: `0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)`, the first over the other.
        assert_eq!(
            layers(&TwShadow::Lg.layers()),
            [(4., 3., -4., 0.1), (10., 7.5, -3., 0.1)]
        );
        assert_eq!(layers(&TwShadow::Xl2.layers()), [(25., 25., -12., 0.25)]);
        // `shadow-2xl shadow-black/50`, under `ring-1 ring-white/20`.
        let white = |a: f32| hsla(0., 0., 1., a);
        let lifted = with_ring(TwShadow::Xl2.colored(hsla(0., 0., 0., 0.5)), 1., white(0.2));
        assert_eq!(layers(&lifted), [(25., 25., -12., 0.5), (0., 0., 1., 0.2)]);
        assert_eq!(lifted[1].color, white(0.2));
    }

    /// The text style of what is drawn in each of `nested`, outermost first, as gpui lays it out: each refines what it
    /// is in.
    fn text_in(nested: Vec<gpui::Div>) -> TextStyle {
        nested.into_iter().fold(TextStyle::default(), |style, mut el| {
            style.refined(el.text_style().clone())
        })
    }

    /// The size and the line height of `style`, in px, at gpui's rem of 16px.
    fn size_and_line(style: &TextStyle) -> (f32, f32) {
        let rem = px(16.);
        (
            f32::from(style.font_size.to_pixels(rem)),
            f32::from(style.line_height_in_pixels(rem)),
        )
    }

    #[test]
    fn text_sizes_are_tailwind_s_with_their_line_heights() {
        let sizes = [
            ("text-xs", div().tw_text_xs(), (12., 16.)),
            ("text-sm", div().tw_text_sm(), (14., 20.)),
            ("text-base", div().tw_text_base(), (16., 24.)),
            ("text-lg", div().tw_text_lg(), (18., 28.)),
            ("text-xl", div().tw_text_xl(), (20., 28.)),
            ("text-3xl", div().tw_text_3xl(), (30., 36.)),
            ("text-xs at 1.25", div().tw_text_xs_by(1.25), (15., 20.)),
            ("text-sm at 1.25", div().tw_text_sm_by(1.25), (17.5, 25.)),
        ];
        for (name, el, want) in sizes {
            assert_eq!(size_and_line(&text_in(vec![el])), want, "{name}");
        }
    }

    #[test]
    fn leading_sets_lines_of_tailwind_s_ratios_that_the_text_inside_keeps() {
        let normal = text_in(vec![
            div().text_size(rems(0.875)).leading_normal(),
            div().text_size(px(10.)),
        ]);
        assert_eq!(size_and_line(&normal), (10., 15.));
        // 19.5px, which gpui rounds to whole pixels, as it does every line.
        let relaxed = text_in(vec![div().tw_text_xs().leading_relaxed()]);
        assert_eq!(size_and_line(&relaxed), (12., 20.));
        let relaxed = text_in(vec![div().leading_relaxed(), div().text_size(px(16.))]);
        assert_eq!(size_and_line(&relaxed), (16., 26.));
        // A Tailwind size inside sets its own line.
        let sized = text_in(vec![div().leading_relaxed(), div().tw_text_sm()]);
        assert_eq!(size_and_line(&sized), (14., 20.));
    }

    /// Tailwind's line heights are unitless, so text sized in px under one is set on lines of the same ratio.
    #[test]
    fn text_sized_in_px_takes_the_ratio_of_the_size_it_is_in() {
        let small = text_in(vec![div().tw_text_sm(), div().text_size(px(10.))]);
        assert_eq!(size_and_line(&small), (10., (10. * 20. / 14_f32).round()));
        let xs = text_in(vec![div().tw_text_sm(), div().tw_text_xs(), div().text_size(px(24.))]);
        assert_eq!(size_and_line(&xs), (24., 32.));
    }

    #[test]
    fn a_size_in_a_size_takes_its_own_line_height() {
        let style = text_in(vec![div().tw_text_xl(), div().tw_text_xs()]);
        assert_eq!(size_and_line(&style), (12., 16.));
    }

    /// An oklch color of CSS in sRGB, 0xRRGGBB, each channel clipped as browsers draw one out of sRGB's gamut.
    fn oklch(l: f64, c: f64, h: f64) -> u32 {
        let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
        let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m_ = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s_ = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
        let linear = [
            4.076_741_662_1 * l_ - 3.307_711_591_3 * m_ + 0.230_969_929_2 * s_,
            -1.268_438_004_6 * l_ + 2.609_757_401_1 * m_ - 0.341_319_396_5 * s_,
            -0.004_196_086_3 * l_ - 0.703_418_614_7 * m_ + 1.707_614_701 * s_,
        ];
        linear.iter().fold(0, |rgb, &x| {
            let x = x.clamp(0., 1.);
            let encoded = if x <= 0.003_130_8 {
                12.92 * x
            } else {
                1.055 * x.powf(1. / 2.4) - 0.055
            };
            (rgb << 8) | (encoded * 255.).round() as u32
        })
    }

    /// The dark themes, Gasho's own first.
    fn dark_themes() -> Vec<BTreeMap<String, String>> {
        let ayu = include_str!("../../tests/fixtures/themes/ayu-dark.json");
        let vscode = include_str!("../../tests/fixtures/themes/vscode-dark-2026.json");
        let values = |manifest: &str| {
            let manifest: serde_json::Value = serde_json::from_str(manifest).unwrap();
            serde_json::from_value(manifest["theme"].clone()).unwrap()
        };
        #[cfg(feature = "canary")]
        {
            vec![
                BTreeMap::new(),
                values(ayu),
                values(vscode),
                builtin::BuiltinTheme::TokyoNight.values(),
            ]
        }
        #[cfg(not(feature = "canary"))]
        {
            vec![BTreeMap::new(), values(ayu), values(vscode)]
        }
    }

    /// Each color is Tailwind 4.3.5's, `--color-*` of `tailwindcss/theme.css`, in each of the dark themes; a theme's are
    /// tested with it (`palette::tests`).
    #[test]
    fn colors_are_gasho_web_s() {
        for theme in dark_themes() {
            set(&theme);
            let colors = [
                ("amber-50", rgb(AMBER_50), (0.987, 0.022, 95.277)),
                ("amber-100", rgb(AMBER_100), (0.962, 0.059, 95.617)),
                ("amber-200", rgb(AMBER_200), (0.924, 0.12, 95.746)),
                ("amber-300", rgb(AMBER_300), (0.879, 0.169, 91.605)),
                ("amber-400", rgb(AMBER_400), (0.828, 0.189, 84.429)),
                ("amber-500", rgb(AMBER), (0.769, 0.188, 70.08)),
                ("amber-500", rgb(AMBER_TEXT), (0.769, 0.188, 70.08)),
                ("amber-900", rgb(AMBER_900), (0.414, 0.112, 45.904)),
                ("amber-950", rgb(AMBER_950), (0.279, 0.077, 45.635)),
                ("cyan-200", rgb(CYAN_200), (0.917, 0.08, 205.041)),
                ("cyan-300", rgb(CYAN_300), (0.865, 0.127, 207.078)),
                ("cyan-500", rgb(CYAN), (0.715, 0.143, 215.221)),
                ("emerald-300", rgb(EMERALD_300), (0.845, 0.143, 164.978)),
                ("emerald-400", rgb(EMERALD_400), (0.765, 0.177, 163.223)),
                ("emerald-500", rgb(EMERALD), (0.696, 0.17, 162.48)),
                ("emerald-500", rgb(EMERALD_TEXT), (0.696, 0.17, 162.48)),
                ("emerald-700", rgb(EMERALD_700), (0.508, 0.118, 165.612)),
                ("emerald-950", rgb(EMERALD_950), (0.262, 0.051, 172.552)),
                ("sky-200", rgb(SKY_200), (0.901, 0.058, 230.902)),
                ("sky-300", rgb(SKY_300), (0.828, 0.111, 230.318)),
                ("sky-400", rgb(SKY_400), (0.746, 0.16, 232.661)),
                ("sky-500", rgb(SKY), (0.685, 0.169, 237.323)),
                ("sky-600", rgb(SKY_600), (0.588, 0.158, 241.966)),
                ("sky-900", rgb(SKY_900), (0.391, 0.09, 240.876)),
                ("sky-950", rgb(SKY_950), (0.293, 0.066, 243.157)),
                ("violet-200", rgb(VIOLET_200), (0.894, 0.057, 293.283)),
                ("violet-300", rgb(VIOLET_300), (0.811, 0.111, 293.571)),
                ("violet-400", rgb(VIOLET_400), (0.702, 0.183, 293.541)),
                ("violet-500", rgb(VIOLET), (0.606, 0.25, 292.717)),
                ("violet-600", rgb(VIOLET_600), (0.541, 0.281, 293.009)),
                ("indigo-600", rgb(INDIGO_600), (0.511, 0.262, 276.966)),
                ("blue-300", rgb(BLUE_300), (0.809, 0.105, 251.813)),
                ("blue-400", rgb(BLUE_400), (0.707, 0.165, 254.624)),
                ("red-300", rgb(RED_300), (0.808, 0.114, 19.571)),
                ("red-400", rgb(RED_400), (0.704, 0.191, 22.216)),
                ("red-500", rgb(RED_500), (0.637, 0.237, 25.331)),
                ("red-600", rgb(RED_600), (0.577, 0.245, 27.325)),
                ("rose-300", rgb(ROSE_300), (0.81, 0.117, 11.638)),
                ("rose-500", rgb(ROSE_500), (0.645, 0.246, 16.439)),
                ("rose-600", rgb(ROSE_600), (0.586, 0.253, 17.585)),
                ("orange-700", rgb(ORANGE_700), (0.553, 0.195, 38.402)),
            ];
            for (name, color, (l, c, h)) in colors {
                let (color, tailwind) = (to_hex(color), oklch(l, c, h));
                assert_eq!(format!("{color:06x}"), format!("{tailwind:06x}"), "{name}");
            }
        }
    }

    /// What is laid translucent over a ground, in each of the dark themes: in the color itself, in white and in black.
    #[test]
    fn what_is_laid_over_a_ground_in_the_dark_is_white_or_black() {
        for theme in dark_themes() {
            set(&theme);
            assert_eq!(alpha(AMBER, 0x4d), alpha(gpui::rgb(0xfe9a00), 0x4d));
            assert_eq!(soft(SKY_400), alpha(gpui::rgb(0x00bcff), 0x1a));
            assert_eq!(edge(EMERALD), alpha(gpui::rgb(0x00bc7d), 0x66));
            assert_eq!(overlay(0x12), gpui::rgba(0xffffff12));
            assert_eq!(overlay(0xff), gpui::rgb(0xffffff));
            assert_eq!(well(0x4d), gpui::rgba(0x0000004d));
            assert_eq!(shadow(hsla(0., 0., 0., 0.6)), hsla(0., 0., 0., 0.6));
        }
    }

    /// `over` as it is drawn on the opaque `ground`.
    #[cfg(feature = "canary")]
    fn drawn_on(ground: Rgba, over: Rgba) -> Rgba {
        let mixed = |over_channel: f32, channel: f32| over_channel * over.a + channel * (1. - over.a);
        Rgba {
            r: mixed(over.r, ground.r),
            g: mixed(over.g, ground.g),
            b: mixed(over.b, ground.b),
            a: 1.,
        }
    }

    /// WCAG 2's contrast ratio of two opaque colors.
    #[cfg(feature = "canary")]
    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let luminance = |color: Rgba| {
            let [r, g, b] = [color.r, color.g, color.b].map(|x| {
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// WCAG 2.1's 4.5:1 for text in Tokyo Night (4rtofl/Gasho.GPUI#1086): foreground and muted-foreground on the
    /// grounds of the screens, cards and sidebar, and primary-foreground on primary.
    #[cfg(feature = "canary")]
    #[test]
    fn tokyo_night_s_text_stands_out_from_its_ground() {
        set(&builtin::BuiltinTheme::TokyoNight.values());
        let read = |name: &str, text: Rgba, ground: Rgba| {
            let ratio = contrast(drawn_on(ground, text), ground);
            assert!(ratio >= 4.5, "{name}: {ratio:.2} on #{:06x}", to_hex(ground));
        };
        let grounds = [BACKGROUND(), CARD(), SURFACE(), SURFACE_RAISED(), SIDEBAR_BG()];
        for ground in grounds {
            for (name, text) in [
                ("foreground", FOREGROUND()),
                ("muted-foreground", MUTED_FG()),
                ("destructive", DESTRUCTIVE()),
                ("neutral-300", NEUTRAL_300()),
                ("neutral-400", NEUTRAL_400()),
                ("neutral-500", SUBTLE_FG()),
            ] {
                read(name, text, ground);
            }
        }
        read("foreground", FOREGROUND(), SECONDARY());
        read("muted-foreground", MUTED_FG(), SECONDARY());
        read("primary-foreground", PRIMARY_FG(), PRIMARY());
    }

    /// WCAG 2.1's 4.5:1 for text (its success criterion 1.4.3), on the grounds a screen, a card and the sidebar have,
    /// and a state's on the ground of its mark.
    #[cfg(feature = "canary")]
    #[test]
    fn light_s_text_stands_out_from_its_ground() {
        set(&builtin::BuiltinTheme::Light.values());
        let read = |name: &str, text: Rgba, ground: Rgba| {
            let ratio = contrast(drawn_on(ground, text), ground);
            assert!(ratio >= 4.5, "{name}: {ratio:.2} on #{:06x}", to_hex(ground));
        };
        let grounds = [BACKGROUND(), CARD(), SURFACE(), SURFACE_RAISED(), SIDEBAR_BG()];
        let texts = [
            ("foreground", FOREGROUND()),
            ("muted-foreground", MUTED_FG()),
            ("destructive", DESTRUCTIVE()),
            ("neutral-300", NEUTRAL_300()),
            ("neutral-400", NEUTRAL_400()),
            ("neutral-500", SUBTLE_FG()),
            ("amber-50", rgb(AMBER_50)),
            ("amber-100", rgb(AMBER_100)),
            ("amber-200", rgb(AMBER_200)),
            ("amber-300", rgb(AMBER_300)),
            ("amber-400", rgb(AMBER_400)),
            ("amber-500", rgb(AMBER_TEXT)),
            ("cyan-200", rgb(CYAN_200)),
            ("cyan-300", rgb(CYAN_300)),
            ("emerald-300", rgb(EMERALD_300)),
            ("emerald-400", rgb(EMERALD_400)),
            ("emerald-500", rgb(EMERALD_TEXT)),
            ("sky-200", rgb(SKY_200)),
            ("sky-300", rgb(SKY_300)),
            ("sky-400", rgb(SKY_400)),
            ("violet-200", rgb(VIOLET_200)),
            ("violet-300", rgb(VIOLET_300)),
            ("violet-400", rgb(VIOLET_400)),
            ("blue-300", rgb(BLUE_300)),
            ("blue-400", rgb(BLUE_400)),
            ("red-300", rgb(RED_300)),
            ("red-400", rgb(RED_400)),
            ("rose-500", rgb(ROSE_500)),
        ];
        read("foreground", FOREGROUND(), HIGHLIGHT());
        for ground in grounds {
            for (name, text) in texts {
                read(name, text, ground);
            }
            for (name, text, mark) in [
                ("amber-200", rgb(AMBER_200), alpha(AMBER, 0x1a)),
                ("amber-300", rgb(AMBER_300), alpha(AMBER, 0x26)),
                ("amber-400", rgb(AMBER_400), alpha(AMBER, 0x1a)),
                ("cyan-200", rgb(CYAN_200), alpha(CYAN, 0x26)),
                ("cyan-300", rgb(CYAN_300), alpha(CYAN, 0x1a)),
                ("emerald-300", rgb(EMERALD_300), alpha(EMERALD, 0x26)),
                ("emerald-400", rgb(EMERALD_400), alpha(EMERALD, 0x1a)),
                ("sky-300", rgb(SKY_300), alpha(SKY, 0x26)),
                ("violet-200", rgb(VIOLET_200), alpha(VIOLET, 0x26)),
                ("violet-300", rgb(VIOLET_300), alpha(VIOLET, 0x1a)),
                ("red-300", rgb(RED_300), alpha(RED_500, 0x33)),
                ("red-400", rgb(RED_400), alpha(RED_500, 0x1a)),
                ("red-400", rgb(RED_400), alpha(ROSE_500, 0x1a)),
                ("destructive", DESTRUCTIVE_ON_RED(), alpha(RED_500, 0x1a)),
            ] {
                read(name, text, drawn_on(ground, mark));
            }
        }
    }

    /// As [`light_s_text_stands_out_from_its_ground`], on what is laid over those grounds: a card, a row picked or under
    /// the pointer, and a chip on it.
    #[cfg(feature = "canary")]
    #[test]
    fn light_s_text_stands_out_from_what_is_laid_over_a_ground() {
        use gasho_gpui::turns::TurnState;

        use super::super::bubble::GROUND;
        use super::super::detail::bubble_ground;
        use super::super::graph_panel::head_background;
        use super::super::session_pages::turn_color;
        use super::super::{clone_palette, markdown_view};

        set(&builtin::BuiltinTheme::Light.values());
        let read = |name: &str, text: Rgba, ground: Rgba| {
            let ratio = contrast(drawn_on(ground, text), ground);
            assert!(ratio >= 4.5, "{name}: {ratio:.2} on #{:06x}", to_hex(ground));
        };
        // A session's card on the home screen, and under the pointer.
        let cards = [0x08, 0x0d].map(|over| drawn_on(BACKGROUND(), overlay(over)));
        let chips = cards.map(|card| drawn_on(card, overlay(0x0f)));
        // A row picked in a list of the sidebar's color, the darkest a row gets.
        let rows = [0x0a, 0x14].map(|over| drawn_on(SURFACE(), overlay(over)));
        let plain = [HIGHLIGHT(), SECONDARY(), NEUTRAL_900(), head_background()];
        // What the person sent, and what lies sunk: a plan or a question's own answer in the panel of what is asked, what
        // a command printed in what the person sent.
        let sent = drawn_on(BACKGROUND(), bubble_ground());
        let sunk = [(SURFACE(), 0x33), (SURFACE(), 0x4d), (sent, 0x40)].map(|(on, deep)| drawn_on(on, well(deep)));
        for ground in [&[BACKGROUND(), SURFACE(), CARD(), sent][..], &sunk].concat() {
            read("a list's number and a quote", markdown_view::quiet(), ground);
            // On white it is 1.26.
            let line = contrast(drawn_on(ground, markdown_view::line()), ground);
            assert!(line >= 1.2, "a quote's line: {line:.2} on #{:06x}", to_hex(ground));
        }
        read("a step not come to yet", clone_palette::dimmed(), SURFACE());
        for ground in [&cards[..], &chips, &rows, &plain, &[sent], &sunk].concat() {
            read("muted-foreground", MUTED_ON_GRAY(), ground);
            read("neutral-500", SUBTLE_ON_GRAY(), ground);
            read("destructive", DESTRUCTIVE_ON_RED(), ground);
        }
        for card in cards {
            for (name, text, mark) in [
                ("amber-200", rgb(AMBER_200), alpha(AMBER, 0x1a)),
                ("cyan-200", rgb(CYAN_200), alpha(CYAN, 0x26)),
                ("violet-200", rgb(VIOLET_200), alpha(VIOLET, 0x26)),
            ] {
                read(name, text, drawn_on(card, mark));
            }
        }
        for state in [
            TurnState::Done,
            TurnState::Ask,
            TurnState::Work,
            TurnState::Post,
            TurnState::None,
        ] {
            let (text, mark) = (rgb(turn_color(state)), alpha(turn_color(state), 0x1f));
            for ground in [&[BACKGROUND(), SURFACE(), NEUTRAL_900()][..], &rows].concat() {
                read(&format!("{state:?}"), text, drawn_on(ground, mark));
            }
        }
        for ground in [BACKGROUND(), SURFACE()] {
            read("a line's number", faint(MUTED_FG(), 0x80), ground);
            read("a hint", faint(MUTED_FG(), 0xcc), ground);
            read("amber-100", faint(AMBER_100, 0xb3), drawn_on(ground, soft(AMBER)));
        }
        // The bubbles are dark in Light too.
        for (name, text) in [
            ("foreground", FOREGROUND_ON_DARK()),
            ("muted-foreground", MUTED_ON_DARK()),
            ("amber-400", AMBER_400.on_dark()),
            ("red-400", RED_400.on_dark()),
        ] {
            read(name, text, rgb(GROUND));
        }
    }

    /// What `laid` lays out, drawn in a window, as tall as it is.
    struct Laid(fn() -> gpui::Div);

    impl gpui::Render for Laid {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().flex().flex_col().child((self.0)())
        }
    }

    /// A part `width` across and 10 high, found by `name`.
    fn part(name: &'static str, width: f32) -> gpui::Div {
        div()
            .debug_selector(move || name.to_owned())
            .flex_none()
            .w(px(width))
            .h(px(10.))
    }

    /// Where `laid` puts each of `parts`, drawn in a window.
    fn laid_out<const N: usize>(laid: fn() -> gpui::Div, parts: [&'static str; N]) -> [(f32, f32); N] {
        let mut app = gpui::TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| Laid(laid));
        parts.map(|name| {
            let at = cx.debug_bounds(name).expect("the part is drawn").origin;
            (f32::from(at.x), f32::from(at.y))
        })
    }

    /// Parts 200 and 150 across, then one `last` across pushed to the end, in a row 400 across with gaps of 8 that
    /// wraps.
    fn wrapping(last: f32) -> gpui::Div {
        div()
            .w(px(400.))
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(part("a", 200.))
            .child(part("b", 150.))
            .child(part("c", last).ml_auto())
    }

    /// The screens push parts to the end with `ml_auto` and `mt_auto` where gasho-web has `ml-auto` and `mt-auto`.
    /// gpui 0.2.2's Taffy laid a line's parts one against the other once an auto margin took the room left, without
    /// its gaps; 0.3.0's keeps them, as a browser does.
    #[test]
    fn an_auto_margin_keeps_the_gaps_and_wraps_as_in_a_browser() {
        let row = || {
            div()
                .w(px(400.))
                .flex()
                .gap(px(8.))
                .child(part("a", 20.))
                .child(part("b", 20.))
                .child(part("c", 20.).ml_auto())
        };
        assert_eq!(laid_out(row, ["a", "b", "c"]).map(|(x, _)| x), [0., 28., 380.]);
        // 200 + 8 + 150 + 8 + 30 = 396: at the end of the line; 466: at the end of the next, under it and a gap.
        assert_eq!(laid_out(|| wrapping(30.), ["c"]), [(370., 0.)]);
        assert_eq!(laid_out(|| wrapping(100.), ["c"]), [(300., 18.)]);

        let column = || {
            div()
                .h(px(200.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(part("a", 20.))
                .child(part("b", 20.))
                .child(part("c", 20.).mt_auto())
        };
        assert_eq!(laid_out(column, ["a", "b", "c"]).map(|(_, y)| y), [0., 18., 190.]);
    }

    /// A switch, on or off, in a window.
    struct Switched(bool);

    impl gpui::Render for Switched {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .p_10()
                .child(switch("switch", self.0, true).debug_selector(|| "switch".into()))
        }
    }

    #[test]
    fn a_switch_s_knob_sits_3px_in_at_its_left_while_off_and_at_its_right_while_on() {
        for (on, left) in [(false, 3.), (true, 17.)] {
            let mut app = gpui::TestAppContext::single();
            let (_, cx) = app.add_window_view(|_, _| Switched(on));
            let track = cx.debug_bounds("switch").expect("the switch is drawn");
            let knob = cx.debug_bounds("switch-knob").expect("its knob is drawn");
            assert_eq!(track.size, gpui::size(px(36.), px(20.)));
            assert_eq!(
                (knob.origin - track.origin, knob.size),
                (gpui::point(px(left), px(2.)), gpui::size(px(16.), px(16.))),
                "on: {on}"
            );
        }
    }

    /// A command line under a part 10 high, 300 across, on lines of 16px.
    struct Commanded;

    impl gpui::Render for Commanded {
        fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div()
                .w(px(300.))
                .flex()
                .flex_col()
                .line_height(px(16.))
                .child(part("above", 300.))
                .child(command_line("command", "gasho-daemon attach".into()).debug_selector(|| "command-line".into()))
        }
    }

    // gasho-web's `CommandLine`: `mt-1.5 … items-start gap-2 … border … px-2 py-1.5`, its command `flex-1` and its icon
    // `mt-0.5 size-3.5`; the screens using it add no room above it.
    #[test]
    fn a_command_line_is_laid_out_as_gasho_web_s() {
        let mut app = gpui::TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| Commanded);
        let [line, text, copy] = ["command-line", "command-line-text", "command-line-copy"]
            .map(|name| cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn")));
        assert_eq!(line.origin, point(px(0.), px(16.)));
        assert_eq!(line.size, gpui::size(px(300.), px(30.)));
        assert_eq!(text.origin - line.origin, point(px(9.), px(7.)));
        assert_eq!(copy.origin - line.origin, point(px(300. - 9. - 14.), px(9.)));
        assert_eq!(copy.size, gpui::size(px(14.), px(14.)));
        assert_eq!(copy.left() - text.right(), px(8.));
    }

    // gasho-web's `CommandLine`: `bg-background font-mono text-[11px] text-foreground/80`, its icon in the text's color.
    #[test]
    fn a_command_line_is_colored_as_gasho_web_s() {
        let mut line = command_line("command", "gasho-daemon attach".into());
        assert_eq!(line.style().background, Some(BACKGROUND().into()));
        let text = line.text_style().clone();
        assert_eq!(text.color, Some(alpha(FOREGROUND(), 0xcc).into()));
        assert_eq!(text.font_size, Some(px(11.).into()));
        assert_eq!(text.font_family, Some(MONO.into()));
    }

    #[test]
    fn tabular_nums_sets_the_tnum_feature() {
        let style = text_in(vec![div().tabular_nums(), div().tw_text_sm()]);
        assert_eq!(style.font_features.tag_value_list(), [("tnum".to_owned(), 1)]);
    }
}

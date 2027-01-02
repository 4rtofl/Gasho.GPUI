// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The colors a theme plugin (P16) sets: gasho-web's theme variables (`--background` … of `apps/web/src/index.css`'s
//! `.dark`) and the steps of Tailwind CSS's neutral gray (`--color-neutral-*`), read as the screen is drawn. Each is
//! Gasho's own until a theme plugin is enabled, as gasho-web's `plugins/theme.ts` sets the enabled theme's values over
//! its own CSS variables. Gasho Canary's are those of the theme picked in its settings instead (gasho-gpui's
//! `src/ui/theme/builtin.rs`). The colors Tailwind's other classes draw with (emerald-400, …) are not a theme's, and stay
//! the constants of [`super`], which Light alone draws in others ([`super::Shade`]).
//!
//! The functions keep the names of the constants they took the place of, so that `FOREGROUND()` reads as the
//! `text-foreground` it is.

use std::collections::BTreeMap;

use gpui::{Rgba, rgba};

macro_rules! variables {
    ($($slot:ident = $name:literal, $default:literal;)*) => {
        /// A theme's variable, by its name in the manifest (`PluginThemeName` of gasho-web's protocol).
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Var {
            $($slot,)*
        }

        const NAMES: &[&str] = &[$($name,)*];

        /// Gasho's own colors, 0xRRGGBBAA: `.dark` of gasho-web's `index.css` and Tailwind 4.3.5's neutral gray, their
        /// oklch in sRGB.
        const DEFAULTS: [u32; NAMES.len()] = [$($default,)*];
    };
}

variables! {
    Background = "background", 0x0a0a0aff;
    Foreground = "foreground", 0xfafafaff;
    Card = "card", 0x171717ff;
    Surface = "surface", 0x121212ff;
    SurfaceRaised = "surface-raised", 0x1b1b1bff;
    SurfaceHover = "surface-hover", 0x242424ff;
    Primary = "primary", 0xe5e5e5ff;
    PrimaryForeground = "primary-foreground", 0x171717ff;
    MutedForeground = "muted-foreground", 0xa1a1a1ff;
    Destructive = "destructive", 0xff6467ff;
    // White at 10%, 22% and 15%.
    Border = "border", 0xffffff1a;
    BorderHover = "border-hover", 0xffffff38;
    Input = "input", 0xffffff26;
    Ring = "ring", 0x737373ff;
    Neutral50 = "neutral-50", 0xfafafaff;
    Neutral100 = "neutral-100", 0xf5f5f5ff;
    Neutral200 = "neutral-200", 0xe5e5e5ff;
    Neutral300 = "neutral-300", 0xd4d4d4ff;
    Neutral400 = "neutral-400", 0xa1a1a1ff;
    Neutral500 = "neutral-500", 0x737373ff;
    Neutral600 = "neutral-600", 0x525252ff;
    Neutral700 = "neutral-700", 0x404040ff;
    Neutral800 = "neutral-800", 0x262626ff;
    Neutral900 = "neutral-900", 0x171717ff;
    Neutral950 = "neutral-950", 0x0a0a0aff;
    // Of a code (code-highlight), Gasho.GPUI's own: a gray between neutral-400 and neutral-500, and Tailwind's
    // emerald-300, violet-300, amber-300, blue-300, cyan-200 and red-300, the last and the first again for the lines of a
    // diff.
    CodeComment = "code-comment", 0x949494ff;
    CodeString = "code-string", 0x5ee9b5ff;
    CodeKeyword = "code-keyword", 0xc4b4ffff;
    CodeConstant = "code-constant", 0xffd230ff;
    CodeFunction = "code-function", 0x8ec5ffff;
    CodeType = "code-type", 0xa2f4fdff;
    CodeTag = "code-tag", 0xffa2a2ff;
    CodeDeleted = "code-deleted", 0xffa2a2ff;
    CodeInserted = "code-inserted", 0x5ee9b5ff;
}

const COUNT: usize = NAMES.len();

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Overrides {
    selected_fg: Option<u32>,
    selected_bg: Option<u32>,
    row_hover: Option<u32>,
    input_focus: Option<u32>,
}

/// The color of each of a theme's variables, and whether the theme is a light one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColors {
    colors: [u32; COUNT],
    light: bool,
    overrides: Overrides,
}

impl ThemeColors {
    const GASHO: Self = Self {
        colors: DEFAULTS,
        light: false,
        // Default::default is not const.
        overrides: Overrides {
            selected_fg: None,
            selected_bg: None,
            row_hover: None,
            input_focus: None,
        },
    };

    /// Those of the theme's `values` (by name, as a theme plugin's manifest has them) over Gasho's own colors, which
    /// those it leaves out keep, as gasho-web sets the values of the enabled theme over its own CSS variables. The names
    /// it does not know and the values it cannot read as a color leave Gasho's own.
    pub fn of(values: &BTreeMap<String, String>) -> Self {
        let mut colors = DEFAULTS;
        for (name, value) in values {
            if let Some(i) = NAMES.iter().position(|n| n == name)
                && let Some(color) = parse(value)
            {
                colors[i] = color;
            }
        }
        let overrides = if cfg!(feature = "canary") {
            let read = |name: &str| values.get(name).and_then(|value| parse(value));
            Overrides {
                selected_fg: read("selected-foreground"),
                selected_bg: read("selected-background"),
                row_hover: read("row-hover"),
                input_focus: read("input-focus"),
            }
        } else {
            Overrides::default()
        };
        Self {
            colors,
            overrides,
            // Gasho draws every theme as a dark one, a light theme plugin too.
            light: cfg!(feature = "canary") && values.get("color-scheme").is_some_and(|scheme| scheme == "light"),
        }
    }

    pub fn get(self, var: Var) -> Rgba {
        rgba(self.colors[var as usize])
    }
}

// The colors in use. The app draws on one thread, and reads them there: they are the process's. Each test has its own
// (its own thread), so that one that sets a theme does not change the colors another draws with.
#[cfg(not(any(test, feature = "test-support")))]
static IN_USE: std::sync::RwLock<ThemeColors> = std::sync::RwLock::new(ThemeColors::GASHO);
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static IN_USE: std::cell::Cell<ThemeColors> = const { std::cell::Cell::new(ThemeColors::GASHO) };
}

fn in_use() -> ThemeColors {
    #[cfg(not(any(test, feature = "test-support")))]
    let colors = *IN_USE.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    #[cfg(any(test, feature = "test-support"))]
    let colors = IN_USE.with(std::cell::Cell::get);
    colors
}

fn put(colors: ThemeColors) {
    #[cfg(not(any(test, feature = "test-support")))]
    {
        *IN_USE.write().unwrap_or_else(std::sync::PoisonError::into_inner) = colors;
    }
    #[cfg(any(test, feature = "test-support"))]
    IN_USE.with(|c| c.set(colors));
}

/// The color of `var` now.
pub fn color(var: Var) -> Rgba {
    in_use().get(var)
}

/// The text and icon color of a selected item, or the component's own color.
pub fn selected_fg(fallback: Rgba) -> Rgba {
    in_use().overrides.selected_fg.map_or(fallback, rgba)
}

/// The background of a selected item, or the component's own background.
pub fn selected_bg(fallback: Rgba) -> Rgba {
    in_use().overrides.selected_bg.map_or(fallback, rgba)
}

/// Whether the theme specifies a background for selected items.
pub fn has_selected_bg() -> bool {
    in_use().overrides.selected_bg.is_some()
}

/// Uses muted text on a custom selection background to keep secondary labels readable.
pub fn selected_subtle_fg(fallback: Rgba) -> Rgba {
    if has_selected_bg() { MUTED_ON_GRAY() } else { fallback }
}

/// Hover background for rows on [`BACKGROUND`], [`SURFACE`] or [`SIDEBAR_BG`].
/// Do not use on [`CARD`] or [`SURFACE_RAISED`], where it may darken the row.
pub fn row_hover_bg(fallback: Rgba) -> Rgba {
    in_use().overrides.row_hover.map_or(fallback, rgba)
}

/// The border color of a focused input, or the component's own focus color.
pub fn input_focus_border(fallback: Rgba) -> Rgba {
    in_use().overrides.input_focus.map_or(fallback, rgba)
}

/// Whether a custom focus border can replace the input's outer ring.
pub fn has_input_focus_border() -> bool {
    in_use().overrides.input_focus.is_some()
}

/// Whether the theme drawn with is a light one.
pub fn is_light() -> bool {
    in_use().light
}

/// Draws with the theme's `values` ([`ThemeColors::of`]). Whether a color changed: the windows are drawn again then
/// ([`super::draw_with`]).
pub fn set(values: &BTreeMap<String, String>) -> bool {
    let colors = ThemeColors::of(values);
    let changed = colors != in_use();
    put(colors);
    changed
}

/// A CSS color as 0xRRGGBBAA: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()`, `hsl()`/`hsla()`,
/// `oklch()` and `transparent`, as the themes of GashoPlugins write theirs. A color out of sRGB's gamut is clipped
/// to it, as browsers draw one.
pub fn parse(value: &str) -> Option<u32> {
    let value = value.trim().to_ascii_lowercase();
    if value == "transparent" {
        return Some(0);
    }
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex(hex);
    }
    let (function, args) = value.strip_suffix(')')?.split_once('(')?;
    let (channels, alpha) = arguments(args)?;
    let alpha = match alpha {
        Some(a) => number_or_percent(a, 1.)?,
        None => 1.,
    };
    let [r, g, b] = match (function.trim(), channels.as_slice()) {
        ("rgb" | "rgba", [r, g, b]) => [
            number_or_percent(r, 255.)? / 255.,
            number_or_percent(g, 255.)? / 255.,
            number_or_percent(b, 255.)? / 255.,
        ],
        ("hsl" | "hsla", [h, s, l]) => hsl(
            angle(h)?,
            number_or_percent(s, 100.)? / 100.,
            number_or_percent(l, 100.)? / 100.,
        ),
        ("oklch", [l, c, h]) => oklch(number_or_percent(l, 1.)?, number_or_percent(c, 0.4)?, angle(h)?),
        _ => return None,
    };
    Some(pack(r, g, b, alpha))
}

fn parse_hex(hex: &str) -> Option<u32> {
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let digits = match hex.len() {
        3 | 4 => hex.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 | 8 => hex.to_owned(),
        _ => return None,
    };
    let value = u32::from_str_radix(&digits, 16).ok()?;
    Some(if digits.len() == 6 { (value << 8) | 0xff } else { value })
}

/// A CSS color function's arguments: three channels and the alpha, by spaces and `/` or by commas.
fn arguments(args: &str) -> Option<(Vec<&str>, Option<&str>)> {
    let (channels, alpha) = match args.split_once('/') {
        Some((channels, alpha)) => (channels, Some(alpha.trim())),
        None => (args, None),
    };
    let mut parts: Vec<&str> = if channels.contains(',') {
        channels.split(',').map(str::trim).collect()
    } else {
        channels.split_whitespace().collect()
    };
    let alpha = match (alpha, parts.len()) {
        (Some(_), 4) => return None,
        (None, 4) => parts.pop(),
        (alpha, 3) => alpha,
        _ => return None,
    };
    Some((parts, alpha))
}

/// A number, or a percentage of `whole`; `none` is 0, as CSS takes it.
fn number_or_percent(text: &str, whole: f64) -> Option<f64> {
    if text == "none" {
        return Some(0.);
    }
    match text.strip_suffix('%') {
        Some(percent) => Some(percent.trim().parse::<f64>().ok()? / 100. * whole),
        None => text.parse().ok(),
    }
    .filter(|n: &f64| n.is_finite())
}

/// An angle in degrees: a number, or one with `deg`, `rad`, `grad` or `turn`.
fn angle(text: &str) -> Option<f64> {
    let (number, per_degree) = if let Some(n) = text.strip_suffix("deg") {
        (n, 1.)
    } else if let Some(n) = text.strip_suffix("grad") {
        (n, 0.9)
    } else if let Some(n) = text.strip_suffix("rad") {
        (n, 180. / std::f64::consts::PI)
    } else if let Some(n) = text.strip_suffix("turn") {
        (n, 360.)
    } else {
        (text, 1.)
    };
    number_or_percent(number, 1.).map(|n| n * per_degree)
}

fn hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    let (s, l) = (s.clamp(0., 1.), l.clamp(0., 1.));
    let f = |n: f64| {
        let k = (n + h.rem_euclid(360.) / 30.) % 12.;
        l - s * l.min(1. - l) * (k - 3.).min(9. - k).clamp(-1., 1.)
    };
    [f(0.), f(8.), f(4.)]
}

/// An oklch color in sRGB (CSS Color 4's conversion), each channel 0 … 1 before it is clipped.
fn oklch(l: f64, c: f64, h: f64) -> [f64; 3] {
    let (a, b) = (c.max(0.) * h.to_radians().cos(), c.max(0.) * h.to_radians().sin());
    let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m_ = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s_ = (l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    [
        4.076_741_662_1 * l_ - 3.307_711_591_3 * m_ + 0.230_969_929_2 * s_,
        -1.268_438_004_6 * l_ + 2.609_757_401_1 * m_ - 0.341_319_396_5 * s_,
        -0.004_196_086_3 * l_ - 0.703_418_614_7 * m_ + 1.707_614_701 * s_,
    ]
    .map(|x| {
        let x = x.clamp(0., 1.);
        if x <= 0.003_130_8 {
            12.92 * x
        } else {
            1.055 * x.powf(1. / 2.4) - 0.055
        }
    })
}

fn pack(r: f64, g: f64, b: f64, alpha: f64) -> u32 {
    [r, g, b, alpha]
        .iter()
        .fold(0, |packed, &x| (packed << 8) | (x.clamp(0., 1.) * 255.).round() as u32)
}

/// What a color can be given as: a constant (0xRRGGBB, or a [`super::Shade`]) or one of a theme's.
pub trait Tint: Copy + 'static {
    fn tint(self) -> Rgba;

    /// The color to lay translucent over a ground ([`super::alpha`]).
    fn wash(self) -> Rgba {
        self.tint()
    }
}

impl Tint for u32 {
    fn tint(self) -> Rgba {
        gpui::rgb(self)
    }
}

impl Tint for Rgba {
    fn tint(self) -> Rgba {
        self
    }
}

/// `color` as gpui draws it: gpui's `rgb` for a constant, and a theme's color as it is.
pub fn rgb(color: impl Tint) -> Rgba {
    color.tint()
}

/// `color` as 0xRRGGBB, its alpha left out: for what takes a color as a number.
pub fn to_hex(color: Rgba) -> u32 {
    [color.r, color.g, color.b]
        .iter()
        .fold(0, |hex, &x| (hex << 8) | (x.clamp(0., 1.) * 255.).round() as u32)
}

macro_rules! colors {
    ($($(#[$doc:meta])* $name:ident = $var:ident;)*) => {
        $(
            $(#[$doc])*
            #[allow(non_snake_case)]
            pub fn $name() -> Rgba {
                color(Var::$var)
            }
        )*
    };
}

colors! {
    /// `--background`.
    BACKGROUND = Background;
    /// `--foreground`.
    FOREGROUND = Foreground;
    /// `--surface`.
    SURFACE = Surface;
    /// `--card`.
    CARD = Card;
    /// `--surface-raised`.
    SURFACE_RAISED = SurfaceRaised;
    /// `--surface-hover`.
    SURFACE_HOVER = SurfaceHover;
    /// neutral-800 (`dark:bg-neutral-800`), the ground of a row picked or under the pointer: gasho-web draws nothing
    /// with its `--secondary`, `--muted` and `--accent`, so a theme's values of them change nothing here either.
    SECONDARY = Neutral800;
    /// `--muted-foreground`.
    MUTED_FG = MutedForeground;
    /// neutral-500: text dimmer than [`MUTED_FG`] (the line under a row, a hint).
    SUBTLE_FG = Neutral500;
    /// `--primary`.
    PRIMARY = Primary;
    /// `--primary-foreground`.
    PRIMARY_FG = PrimaryForeground;
    /// `--destructive`.
    DESTRUCTIVE = Destructive;
    /// `--ring`.
    RING = Ring;
    /// `dark:bg-neutral-950`.
    SIDEBAR_BG = Neutral950;
    /// `dark:border-neutral-800`.
    SIDEBAR_BORDER = Neutral800;
    NEUTRAL_50 = Neutral50;
    NEUTRAL_100 = Neutral100;
    NEUTRAL_200 = Neutral200;
    /// neutral-300: a neutral badge's words.
    NEUTRAL_300 = Neutral300;
    NEUTRAL_400 = Neutral400;
    NEUTRAL_500 = Neutral500;
    NEUTRAL_600 = Neutral600;
    NEUTRAL_700 = Neutral700;
    /// neutral-800: a neutral badge's ground.
    NEUTRAL_800 = Neutral800;
    NEUTRAL_900 = Neutral900;
    NEUTRAL_950 = Neutral950;
    /// No session (neutral-500).
    NEUTRAL_DOT = Neutral500;
    /// A state not known, as while its working server is offline (neutral-700).
    UNKNOWN_DOT = Neutral700;
    CODE_COMMENT = CodeComment;
    CODE_STRING = CodeString;
    CODE_KEYWORD = CodeKeyword;
    /// Numbers, `true` and `null`, and what is escaped in a string.
    CODE_CONSTANT = CodeConstant;
    CODE_FUNCTION = CodeFunction;
    CODE_TYPE = CodeType;
    /// The names of tags, of attributes and of keys.
    CODE_TAG = CodeTag;
    /// The lines a diff removes, and those it adds.
    CODE_DELETED = CodeDeleted;
    CODE_INSERTED = CodeInserted;
}

/// The ground that sets a row, a chip or a button off from the surface it is on: `--surface-raised`, and in Light, where
/// that is as white as the surface, `--surface-hover`.
#[allow(non_snake_case)]
pub fn HIGHLIGHT() -> Rgba {
    color(if is_light() {
        Var::SurfaceHover
    } else {
        Var::SurfaceRaised
    })
}

/// `--destructive` of words on a red ground, which in Light has too little contrast there: red-700.
#[allow(non_snake_case)]
pub fn DESTRUCTIVE_ON_RED() -> Rgba {
    if is_light() {
        super::RED_400.tint()
    } else {
        DESTRUCTIVE()
    }
}

/// [`MUTED_FG`] of words on a ground set off from the screen's, always or under the pointer: [`HIGHLIGHT`], neutral-800
/// or -900, an [`overlay`](super::overlay), a wash of a color. In Light it has 4.5:1 on white and `--surface` alone, and
/// is neutral-400 here.
#[allow(non_snake_case)]
pub fn MUTED_ON_GRAY() -> Rgba {
    if is_light() { NEUTRAL_400() } else { MUTED_FG() }
}

/// [`SUBTLE_FG`] of words on such a ground, as [`MUTED_ON_GRAY`].
#[allow(non_snake_case)]
pub fn SUBTLE_ON_GRAY() -> Rgba {
    if is_light() { NEUTRAL_400() } else { SUBTLE_FG() }
}

/// [`FOREGROUND`] on a ground that is dark in every theme.
#[allow(non_snake_case)]
pub fn FOREGROUND_ON_DARK() -> Rgba {
    if is_light() { gpui::rgb(0xfafafa) } else { FOREGROUND() }
}

/// [`MUTED_FG`] on a ground that is dark in every theme.
#[allow(non_snake_case)]
pub fn MUTED_ON_DARK() -> Rgba {
    if is_light() { gpui::rgb(0xa1a1a1) } else { MUTED_FG() }
}

/// `--border`: white at 10%.
pub fn border() -> Rgba {
    color(Var::Border)
}

/// `border-border/60`: the thin lines in what is drawn itself with [`border`].
pub fn border_60() -> Rgba {
    super::alpha(border(), 0x99)
}

/// `--border-hover`: white at 22%.
pub fn border_hover() -> Rgba {
    color(Var::BorderHover)
}

/// `--input`: white at 15%.
pub fn input_border() -> Rgba {
    color(Var::Input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_colors() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("selected-foreground".into(), "#123".into()),
            ("selected-background".into(), "#456".into()),
            ("row-hover".into(), "#789".into()),
            ("input-focus".into(), "#abc".into()),
        ])
    }

    fn assert_no_overrides() {
        let fallback = rgba(0x12345678);
        assert_eq!(selected_fg(fallback), fallback);
        assert_eq!(selected_bg(fallback), fallback);
        assert_eq!(row_hover_bg(fallback), fallback);
        assert_eq!(input_focus_border(fallback), fallback);
        assert!(!has_input_focus_border());
        assert!(!has_selected_bg());
        assert_eq!(selected_subtle_fg(fallback), fallback);
    }

    #[cfg(feature = "canary")]
    #[test]
    fn state_colors_apply_only_while_their_theme_is_in_use() {
        for next in [BTreeMap::new(), BTreeMap::from([("background".into(), "#fff".into())])] {
            assert!(set(&state_colors()));
            let fallback = rgba(0x12345678);
            assert_eq!(selected_fg(fallback), rgb(0x112233));
            assert_eq!(selected_bg(fallback), rgb(0x445566));
            assert_eq!(row_hover_bg(fallback), rgb(0x778899));
            assert_eq!(input_focus_border(fallback), rgb(0xaabbcc));
            assert!(has_input_focus_border());
            assert!(has_selected_bg());
            assert_eq!(selected_subtle_fg(fallback), MUTED_ON_GRAY());
            assert!(set(&next));
            assert_no_overrides();
        }
    }

    #[cfg(not(feature = "canary"))]
    #[test]
    fn plugin_state_colors_are_ignored() {
        assert!(!set(&state_colors()));
        assert_no_overrides();
    }

    #[test]
    fn css_colors_read_as_browsers_read_them() {
        assert_eq!(parse("#10141c"), Some(0x10141cff));
        assert_eq!(parse("#fcf8ecbd"), Some(0xfcf8ecbd));
        assert_eq!(parse("#abc"), Some(0xaabbccff));
        assert_eq!(parse("#abcd"), Some(0xaabbccdd));
        assert_eq!(parse(" #ABCDEF "), Some(0xabcdefff));
        assert_eq!(parse("transparent"), Some(0));
        assert_eq!(parse("rgb(255 0 0)"), Some(0xff0000ff));
        assert_eq!(parse("rgba(0, 128, 255, 0.5)"), Some(0x0080ff80));
        assert_eq!(parse("rgb(100% 0% 0% / 50%)"), Some(0xff000080));
        assert_eq!(parse("hsl(120 100% 50%)"), Some(0x00ff00ff));
        assert_eq!(parse("hsl(0deg, 0%, 100%)"), Some(0xffffffff));
        // gasho-web's own, as theme.rs takes them: oklch(0.145 0 0) is #0a0a0a, destructive is #ff6467.
        assert_eq!(parse("oklch(0.145 0 0)"), Some(0x0a0a0aff));
        assert_eq!(parse("oklch(14.5% 0 0)"), Some(0x0a0a0aff));
        assert_eq!(parse("oklch(0.704 0.191 22.216)"), Some(0xff6467ff));
        assert_eq!(parse("oklch(1 0 0 / 10%)"), Some(0xffffff1a));
        for bad in [
            "",
            "#12",
            "#ggg",
            "red",
            "rgb(1 2)",
            "oklch(a b c)",
            "var(--x)",
            "rgb(1 2 3 4 / 5)",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_defaults_are_gasho_web_s_dark_theme() {
        for (name, css) in [
            ("background", "oklch(0.145 0 0)"),
            ("foreground", "oklch(0.985 0 0)"),
            ("card", "oklch(0.205 0 0)"),
            ("surface", "oklch(0.18 0 0)"),
            ("surface-raised", "oklch(0.22 0 0)"),
            ("surface-hover", "oklch(0.26 0 0)"),
            ("primary", "oklch(0.922 0 0)"),
            ("primary-foreground", "oklch(0.205 0 0)"),
            ("muted-foreground", "oklch(0.708 0 0)"),
            ("destructive", "oklch(0.704 0.191 22.216)"),
            ("border", "oklch(1 0 0 / 10%)"),
            ("border-hover", "oklch(1 0 0 / 22%)"),
            ("input", "oklch(1 0 0 / 15%)"),
            ("ring", "oklch(0.556 0 0)"),
            ("neutral-50", "oklch(0.985 0 0)"),
            ("neutral-100", "oklch(0.97 0 0)"),
            ("neutral-200", "oklch(0.922 0 0)"),
            ("neutral-300", "oklch(0.87 0 0)"),
            ("neutral-400", "oklch(0.708 0 0)"),
            ("neutral-500", "oklch(0.556 0 0)"),
            ("neutral-600", "oklch(0.439 0 0)"),
            ("neutral-700", "oklch(0.371 0 0)"),
            ("neutral-800", "oklch(0.269 0 0)"),
            ("neutral-900", "oklch(0.205 0 0)"),
            ("neutral-950", "oklch(0.145 0 0)"),
        ] {
            let i = NAMES.iter().position(|n| *n == name).unwrap();
            assert_eq!(Some(DEFAULTS[i]), parse(css), "{name}");
        }
    }

    #[test]
    fn values_it_cannot_read_leave_gasho_s_own() {
        let values = BTreeMap::from([
            ("background".to_owned(), "var(--x)".to_owned()),
            ("not-a-variable".to_owned(), "#ffffff".to_owned()),
            ("foreground".to_owned(), "#000".to_owned()),
        ]);
        set(&values);
        assert_eq!(BACKGROUND(), rgb(0x0a0a0a));
        assert_eq!(FOREGROUND(), rgb(0x000000));
    }

    #[test]
    fn tints_are_constants_or_theme_colors() {
        assert_eq!(0x00bc7d.tint(), rgb(0x00bc7d));
        assert_eq!(rgba(0x10203040).tint(), rgba(0x10203040));
    }
}

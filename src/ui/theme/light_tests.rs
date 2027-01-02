// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::turns::TurnState;
use gpui::Rgba;

use super::super::bubble::GROUND;
use super::super::detail::bubble_ground;
use super::super::graph_panel::head_background;
use super::super::session_pages::turn_color;
use super::super::{clone_palette, markdown_view};
use super::*;

/// `over` as it is drawn on the opaque `ground`.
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
#[test]
fn tokyo_night_s_text_stands_out_from_its_ground() {
    set(&builtin::BuiltinTheme::TokyoNight.values());
    assert_eq!(MUTED_FG(), rgb(0x8b95c2));
    assert_eq!(NEUTRAL_400(), rgb(0x8b95c2));
    assert_eq!(SUBTLE_FG(), gpui::rgba(parse("oklch(0.655 0.045 265)").unwrap()));
    assert_eq!(CODE_COMMENT(), rgb(0x8b95c2));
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

    let selected = selected_bg(SECONDARY());
    let hover = row_hover_bg(NEUTRAL_900());
    for ground in [selected, BACKGROUND(), SIDEBAR_BG(), SURFACE()] {
        read("selected-foreground", selected_fg(FOREGROUND()), ground);
    }
    assert_eq!(selected_subtle_fg(SUBTLE_ON_GRAY()), MUTED_ON_GRAY());
    for ground in [selected, hover] {
        read("foreground", FOREGROUND(), ground);
        read("muted-foreground", MUTED_FG(), ground);
        read("muted-on-gray", MUTED_ON_GRAY(), ground);
    }
    read("subtle-on-hover", SUBTLE_ON_GRAY(), hover);
    for ground in [BACKGROUND(), SURFACE(), SURFACE_RAISED()] {
        let ratio = contrast(drawn_on(ground, input_focus_border(border_hover())), ground);
        assert!(ratio >= 3., "input-focus: {ratio:.2} on #{:06x}", to_hex(ground));
    }
}

/// WCAG 2.1's 4.5:1 for text (its success criterion 1.4.3), on the grounds a screen, a card and the sidebar have,
/// and a state's on the ground of its mark.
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
        ("pink-300", rgb(PINK_300)),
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
#[test]
fn light_s_text_stands_out_from_what_is_laid_over_a_ground() {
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

/// WCAG 2.1's 4.5:1 for text (its success criterion 1.4.3) in Discord (4rtofl/Gasho.Epic#2023): basic text on the
/// grounds a screen, a card and the sidebar have, and primary text on the primary accent.
#[test]
fn discord_s_text_stands_out_from_its_ground() {
    set(&builtin::BuiltinTheme::Discord.values());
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
        ] {
            read(name, text, ground);
        }
    }
    read("primary-foreground", PRIMARY_FG(), PRIMARY());
}

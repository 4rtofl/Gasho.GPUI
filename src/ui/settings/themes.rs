// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「テーマ」 in 設定 › 表示 (the trial feature theme-setting, 4rtofl/Gasho.Epic#1255, Gasho Canary's alone): the themes
//! the app has ([`BuiltinTheme`]), each beside a small picture of it. The one picked is drawn with at once, and is kept on
//! this device: gasho-hub is told nothing. Until one is picked, the theme plugin enabled on gasho-hub is followed.

use gasho_gpui::config::Config;
use gasho_gpui::i18n;
use gasho_gpui::plugin::{PluginEntry, PluginInfo, Tone};
use gpui::{AnyElement, Context, Div, FontWeight, Role, div, prelude::*, px, relative};

use super::super::Root;
use super::super::anim::{HoverColors, HoverColorsExt};
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::builtin::BuiltinTheme;
use super::super::theme::{FOREGROUND, NEUTRAL_600, RADIUS_XL, ThemeColors, TwText, Var, alpha, border, draw_with};
use super::{Page, card_columns, error, headed, notes};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// What names the card for the tests.
const KEY: &str = "theme";

/// What the card of a theme plugin says on the plugins screen, by its id.
const PLUGIN_NOTE: &str = "settings-theme-plugin-note";

/// The theme picked on this device, as the settings kept it.
pub(in crate::ui) fn picked(saved: Option<&Config>) -> Option<BuiltinTheme> {
    BuiltinTheme::of_id(saved?.picked_theme.as_deref()?)
}

/// The theme drawn with: the one picked, or else the one whose plugin is enabled.
pub(in crate::ui) fn in_use(picked: Option<BuiltinTheme>, plugins: &[PluginInfo]) -> BuiltinTheme {
    picked.unwrap_or_else(|| BuiltinTheme::of_plugins(plugins))
}

/// What 「設定を探す」 finds the card by, besides the words of 「表示」.
pub(in crate::ui) fn words() -> String {
    let names = BuiltinTheme::ALL.map(BuiltinTheme::name);
    format!("{} {}", i18n::text("settings-theme-words"), names.join(" "))
}

/// The card, first in 「表示」.
pub(in crate::ui) fn card(page: &Page, cx: &Context<Root>) -> Div {
    let in_use = in_use(page.picked_theme, &page.live.machines.plugins);
    let choices = div()
        .debug_selector(|| format!("settings-body-{KEY}"))
        .grid()
        .grid_cols(card_columns(page).min(BuiltinTheme::ALL.len() as u16))
        .gap_2()
        .children(BuiltinTheme::ALL.map(|theme| choice(theme, theme == in_use, page, cx)));
    headed(
        KEY.to_owned(),
        (Some("palette"), i18n::text("settings-theme").into()),
        Some(i18n::text("settings-theme-description").into()),
        None,
        notes(error(page.settings.theme_error.as_ref())),
        page.settings,
        cx,
    )
    .child(div().flex().flex_col().px_4().pb_4().child(choices))
}

/// A theme to pick: its picture over its name, with a round mark filled while it is `in_use`. Followed from its plugin,
/// it is picked as the others are.
fn choice(theme: BuiltinTheme, in_use: bool, page: &Page, cx: &Context<Root>) -> AnyElement {
    let id = theme.id();
    let edge = if in_use { alpha(FOREGROUND(), 0xb3) } else { border() };
    let choice = div()
        .id(("theme", theme as usize))
        .debug_selector(move || format!("theme-{id}"))
        .role(Role::RadioButton)
        .aria_label(theme.name())
        .aria_selected(in_use)
        .min_w_0()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .rounded(px(RADIUS_XL))
        .border_1()
        .when(in_use, |b| b.bg(alpha(FOREGROUND(), 0x0d)))
        .when(page.picked_theme != Some(theme), |b| b.cursor_pointer())
        .child(picture(theme))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_sm()
                .child(div().flex_none().size_4().rounded_full().when_else(
                    in_use,
                    |b| {
                        b.debug_selector(move || format!("theme-{id}-in-use"))
                            .border(px(5.))
                            .border_color(FOREGROUND())
                    },
                    |b| b.border(px(1.5)).border_color(NEUTRAL_600()),
                ))
                .child(div().min_w_0().font_weight(FontWeight::MEDIUM).child(theme.name())),
        )
        .hover_colors(HoverColors::default().border(edge, if in_use { edge } else { alpha(FOREGROUND(), 0x4d) }));
    pressable(
        choice,
        &page.settings.stops.get(format!("theme-{id}"), cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.pick_theme(theme, cx))),
    )
}

/// A small picture of the window in `theme`'s own colors, whichever is drawn with: the sidebar, and beside it a card with
/// lines of text and a button.
fn picture(theme: BuiltinTheme) -> Div {
    let colors = ThemeColors::of(&theme.values());
    let line = |color: Var, share: f32| {
        div()
            .flex_none()
            .h(px(4.))
            .w(relative(share))
            .rounded_full()
            .bg(colors.get(color))
    };
    div()
        .h(px(88.))
        .flex()
        .rounded(px(9.))
        .border_1()
        .border_color(colors.get(Var::Border))
        .bg(colors.get(Var::Background))
        .child(
            div()
                .flex_none()
                .w(relative(0.3))
                .h_full()
                // Within the picture's border: gpui clips what is in it to a rectangle, not to its round corners.
                .rounded_l(px(8.))
                .p_2()
                .flex()
                .flex_col()
                .gap(px(7.))
                .bg(colors.get(Var::Neutral950))
                .border_r_1()
                .border_color(colors.get(Var::Neutral800))
                .child(line(Var::Foreground, 0.7))
                .child(line(Var::MutedForeground, 1.))
                .child(line(Var::MutedForeground, 0.8)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .p_2()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(line(Var::Foreground, 0.5))
                .child(
                    div()
                        .flex_1()
                        .p(px(7.))
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .rounded(px(5.))
                        .border_1()
                        .border_color(colors.get(Var::Border))
                        .bg(colors.get(Var::Card))
                        .child(line(Var::Foreground, 0.8))
                        .child(line(Var::MutedForeground, 0.6)),
                )
                .child(
                    div()
                        .flex_none()
                        .self_end()
                        .w(px(28.))
                        .h(px(10.))
                        .rounded(px(3.))
                        .bg(colors.get(Var::Primary)),
                ),
        )
}

impl Root {
    /// Draws with `theme` from now on, whichever theme plugin is enabled, and keeps it for the next run.
    fn pick_theme(&mut self, theme: BuiltinTheme, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.picked_theme = Some(theme);
        draw_with(&theme.values(), cx);
        let error = self
            .save_config(|saved| saved.picked_theme = Some(theme.id().to_owned()))
            .err()
            .map(|e| i18n::text_with("settings-theme-not-saved", [("error", e.into())]).into());
        self.change_settings(cx, |settings| settings.theme_error = error);
        cx.notify();
    }
}

/// Whether `entry`, installed or not, is a theme plugin.
pub(in crate::ui) fn is_theme(entry: &PluginEntry) -> bool {
    entry.info.is_some_and(|info| info.manifest.theme.is_some()) || entry.genre.as_deref() == Some("theme")
}

/// `status`, what the card of the theme plugin `entry` says of it, with where themes are picked: after what stands in the
/// plugin's way, and before the rest, as a card shows the first alone. That the catalog no longer lists a theme the app
/// has does not stand in its way.
pub(in crate::ui) fn plugin_status(entry: &PluginEntry, mut status: Vec<(String, Tone)>) -> Vec<(String, Tone)> {
    let unlisted = entry.catalog.is_none() && BuiltinTheme::of_id(&entry.id).is_some();
    let at = status
        .iter()
        .position(|(_, tone)| *tone == Tone::Muted || unlisted && *tone == Tone::Warning)
        .unwrap_or(status.len());
    status.insert(at, (i18n::text(PLUGIN_NOTE).into(), Tone::Muted));
    status
}

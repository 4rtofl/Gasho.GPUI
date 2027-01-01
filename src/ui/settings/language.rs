// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「言語」 in 設定 › 言語 (the trial feature display-language, 4rtofl/Gasho.Epic#1286, #2179, Gasho Canary's alone):
//! the languages the screens can be in, searched and looked at in a list, and beside it the one looked at, with a small
//! picture of the home screen in it. Its button puts the screens in it at once, and keeps it on this device. Until one
//! is picked, the OS's is followed.

use gasho_gpui::config::Config;
use gasho_gpui::i18n::{self, ENGLISH, JAPANESE, Language, resolve};
use gasho_gpui::trial::LANGUAGES;
use gpui::{
    App, Context, Div, Entity, Focusable, FontWeight, KeyDownEvent, Role, ScrollHandle, SharedString, Window, div,
    point, prelude::*, px, relative,
};
use std::borrow::Cow;
use std::cell::OnceCell;

use super::super::anim::{HoverColors, HoverColorsExt};
use super::super::focus_ring::FocusRingExt;
use super::super::fonts::{self, sans, sans_of};
use super::super::icons::icon;
use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::reading;
use super::super::scrollbar::ScrollbarsExt;
use super::super::search_bar::{BarShape, shaped_search_bar};
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::{
    BACKGROUND, EMERALD_300, FOREGROUND, MUTED_FG, MUTED_ON_GRAY, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_MD, RADIUS_XL,
    SURFACE, TwText, alpha, border, input_border, rgb, set_egpui_theme,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Root, Screen, trial};
use super::nav::{Category, categories, matches_query};
use super::{Page, card, error, modal, notes};

#[cfg(test)]
mod font_tests;
#[cfg(all(test, target_os = "linux"))]
mod tests;

/// What names the card for the tests.
const KEY: &str = "language";
/// The height of the list and of the language looked at beside it.
const HEIGHT: f32 = 600.;
/// The width of the list.
const LIST: f32 = 232.;
/// Where the card has less room than this, the list is over the language looked at.
const BESIDE: f32 = 560.;
const ROW: f32 = 48.;
/// The rows of the list there is room for over the language looked at: half of one more tells there are more.
const ROWS_OVER: f32 = 5.5;
/// The height of the picture under the list.
const PICTURE_UNDER: f32 = 280.;

/// The language set, and the one looked at before it is.
pub(in crate::ui) struct Picker {
    /// The language picked; none while the OS's is followed.
    picked: Option<&'static Language>,
    /// The one looked at, as `picked`.
    looked: Option<&'static Language>,
    /// The tag of the language the OS was set to as the app started.
    os: Option<String>,
    search: Entity<TextInput>,
    list: ScrollHandle,
    /// Why the language picked could not be kept.
    error: Option<SharedString>,
}

impl Picker {
    /// With the language the settings kept, on an OS set to `os`.
    pub(in crate::ui) fn new(saved: Option<&Config>, os: Option<String>, cx: &mut Context<Root>) -> Self {
        let search = cx.new(|cx| {
            TextInput::new(false, "", Placeholder::Text("language-search"), cx)
                .search()
                .pass_tab()
        });
        cx.subscribe(&search, |this, _, event, cx| match event {
            InputEvent::Edited => {
                this.language.list.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }
            InputEvent::Submit => {
                let found = this.language.rows(cx);
                if let Some(first) = found.first() {
                    this.look_at_language(*first, cx);
                }
            }
            _ => {}
        })
        .detach();
        let picked = saved
            .and_then(|c| c.language.as_deref())
            .and_then(|tag| LANGUAGES.iter().copied().find(|language| language.tag == tag));
        Self {
            picked,
            looked: picked,
            os,
            search,
            list: ScrollHandle::new(),
            error: None,
        }
    }

    /// The rows of the list: the OS's language (none) before the others, or those alone that the words typed find.
    fn rows(&self, cx: &App) -> Vec<Option<&'static Language>> {
        let query = self.search.read(cx).text();
        let languages = LANGUAGES.iter().copied();
        if query.trim().is_empty() {
            std::iter::once(None).chain(languages.map(Some)).collect()
        } else {
            languages.filter(|language| finds(query, language)).map(Some).collect()
        }
    }

    /// The language the screens are in where `row` is the one set.
    fn language_of(&self, row: Option<&'static Language>) -> &'static Language {
        row.unwrap_or_else(|| resolve(&LANGUAGES, None, self.os.as_deref()))
    }
}

/// Whether `query` finds `language`: by its tag, or its name in itself, in Japanese, in English or in the language used.
fn finds(query: &str, language: &Language) -> bool {
    let [japanese, english, used] = [&JAPANESE, &ENGLISH, i18n::in_use()].map(|of| language.name_in(of));
    matches_query(query, &[language.tag, language.name, &japanese, &english, &used])
}

/// What the row of 「言語」 in the list of the settings says under its name: the language picked, or that the OS's is
/// followed.
pub(in crate::ui) fn summary(picker: &Picker) -> String {
    match picker.picked {
        Some(language) => language.name.to_owned(),
        None => i18n::text("language-of-os").into_owned(),
    }
}

/// What 「設定を探す」 finds 「言語」 by, besides its name in the language used: its name in Japanese and English, and
/// the languages' in themselves, in Japanese, in English and in the language used.
pub(in crate::ui) fn words() -> String {
    let used = i18n::in_use();
    let card = [&JAPANESE, &ENGLISH].map(|of| of.text("language"));
    let names = LANGUAGES.iter().flat_map(|language| {
        [
            Cow::from(language.name),
            language.name_in(&JAPANESE),
            language.name_in(&ENGLISH),
            language.name_in(used),
        ]
    });
    card.into_iter().chain(names).collect::<Vec<_>>().join(" ")
}

/// The card, in 「言語」.
pub(in crate::ui) fn language_card(page: &Page, cx: &Context<Root>) -> Div {
    let beside = modal::section_width(page) >= BESIDE;
    let body = if beside {
        div().flex().gap_4().h(px(HEIGHT))
    } else {
        div().flex().flex_col().gap_4()
    };
    card(
        KEY.to_owned(),
        i18n::text("language").into(),
        Some(i18n::text("language-description").into()),
        None,
        notes(error(page.language.error.as_ref())),
        Some(
            body.child(languages(page, beside, cx))
                .child(looked_at(page, beside, cx)),
        ),
        page.settings,
        cx,
    )
}

/// The languages to look at, under the field that searches them. They are radios: Tab comes to them as one, and the
/// arrows go among them, round the ends.
fn languages(page: &Page, beside: bool, cx: &Context<Root>) -> Div {
    let picker = page.language;
    let rows = picker.rows(cx);
    let stop = (page.settings.stops).stop_in("language-list", &page.settings.scroll, cx);
    let focus = stop.focus.clone();
    let height = ROW * (rows.len() as f32).clamp(1., ROWS_OVER);
    let none_found = rows.is_empty();
    let search = shaped_search_bar(
        "language-search",
        &picker.search,
        BarShape::LANGUAGES,
        cx.listener(|this, _, window, cx| {
            let search = this.language.search.clone();
            search.update(cx, |input, cx| input.set_text("", cx));
            window.focus(&search.focus_handle(cx), cx);
            cx.notify();
        }),
    );
    let list = (stop.drawn(div().id("language-list")))
        .debug_selector(|| "language-list".into())
        .role(Role::RadioGroup)
        .aria_label(SharedString::from(i18n::text("language")))
        .track_focus(&focus)
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
            if !event.keystroke.modifiers.modified() && this.step_language(&event.keystroke.key, cx) {
                cx.stop_propagation();
            }
        }))
        .w_full()
        .flex()
        .flex_col()
        .when_else(beside, |b| b.flex_1().min_h_0(), |b| b.flex_none().h(px(height)))
        .child(
            div()
                .id("language-rows")
                .flex_1()
                .min_h_0()
                .scroll_down()
                .track_scroll(&picker.list)
                .flex()
                .flex_col()
                .children(rows.into_iter().map(|row| {
                    let on = row == picker.looked;
                    language_row(row, on, picker, cx)
                        .focus_ring(on.then_some(&focus))
                        .inset()
                }))
                .when(none_found, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "language-none-found".into())
                            .px_1()
                            .py_3()
                            .tw_text_sm()
                            .text_color(MUTED_FG())
                            .child(SharedString::from(i18n::text("language-none-found"))),
                    )
                })
                .scrollbars()
                .handle(&picker.list),
        );
    div()
        .flex()
        .flex_col()
        .gap_2()
        .when(beside, |b| b.flex_none().w(px(LIST)).h_full())
        .child(search)
        .child(list)
}

/// A language to look at: its name in itself over its name in the language used, marked while it is the one set.
fn language_row(
    row: Option<&'static Language>,
    on: bool,
    picker: &Picker,
    cx: &Context<Root>,
) -> impl Styled + IntoElement + use<> {
    let tag = row.map_or("os", |language| language.tag);
    let name = row.map_or_else(|| i18n::text("language-of-os"), |language| language.name.into());
    let name = SharedString::from(name);
    let family = row.map_or_else(sans, |language| sans_of(language.tag));
    let lit = alpha(FOREGROUND(), 0x12);
    div()
        .id(SharedString::from(format!("language-{tag}")))
        .debug_selector(move || format!("language-{tag}"))
        .role(Role::RadioButton)
        .aria_label(name.clone())
        .aria_selected(on)
        .flex_none()
        .h(px(ROW))
        .px(px(10.))
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().font_family(family).tw_text_sm().truncate().child(name))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .truncate()
                        .text_color(MUTED_ON_GRAY())
                        .child(SharedString::from(picker.language_of(row).name_in(i18n::in_use()))),
                ),
        )
        .when(row == picker.picked, |b| {
            b.child(
                div()
                    .debug_selector(move || format!("language-{tag}-set"))
                    .flex_none()
                    .child(icon("check", 16., FOREGROUND())),
            )
        })
        .on_click(cx.listener(move |this, _, _, cx| this.look_at_language(row, cx)))
        .hover_colors(HoverColors::default().bg(if on { lit } else { alpha(FOREGROUND(), 0) }, lit))
}

/// The language looked at: its name, a picture of the home screen in it, and the button that puts the screens in it.
fn looked_at(page: &Page, beside: bool, cx: &Context<Root>) -> Div {
    let picker = page.language;
    let language = picker.language_of(picker.looked);
    let set = picker.looked == picker.picked;
    let stop = (page.settings.stops).stop_in("language-use", &page.settings.scroll, cx);
    let button = div()
        .id("language-use")
        .debug_selector(|| "language-use".into())
        .role(Role::Button)
        .flex_none()
        .h(px(44.))
        .px_3()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .map(|b| {
            if set {
                b.bg(alpha(FOREGROUND(), 0x14)).text_color(MUTED_ON_GRAY())
            } else {
                b.bg(PRIMARY()).text_color(PRIMARY_FG()).cursor_pointer()
            }
        })
        .child(SharedString::from(match picker.looked {
            _ if set => i18n::text("language-in-use"),
            None => i18n::text("language-of-os"),
            Some(_) => i18n::text("language-use"),
        }))
        .hover_now(move |b| if set { b } else { b.opacity(0.9) });
    div()
        .debug_selector(|| "language-looked".into())
        .min_w_0()
        .when(beside, |b| b.flex_1())
        .flex()
        .flex_col()
        .gap_5()
        .p_5()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .child(
            div()
                .flex_none()
                .child(
                    div()
                        .font_family(sans_of(language.tag))
                        .text_size(px(30.))
                        .line_height(px(42.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .truncate()
                        .child(language.name),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(20.))
                        .text_color(MUTED_FG())
                        .child(SharedString::from(language.name_in(i18n::in_use()))),
                ),
        )
        .child(picture(language).when_else(beside, |b| b.flex_1().min_h_0(), |b| b.flex_none().h(px(PICTURE_UNDER))))
        .child(pressable(
            stop.drawn(button),
            &stop.focus,
            BUTTON_KEYS,
            (!set).then(|| act(cx, |this, window, cx| this.use_looked_language(window, cx))),
        ))
}

/// A small picture of the home screen in `language`: the sidebar, and beside it two sessions over the message box. They
/// start from the side `language` is read from, whichever side the screens now start from.
fn picture(language: &'static Language) -> Div {
    let text = |id: &str| SharedString::from(language.text(id));
    let tag = language.tag;
    let turned = language.reads_right_to_left() != i18n::reads_right_to_left();
    let row = || div().flex().when(turned, |row| row.flex_row_reverse());
    let item = |glyph: &'static str, name: SharedString| {
        row()
            .items_center()
            .gap_2()
            .h(px(30.))
            .px_2()
            .rounded(px(RADIUS_MD))
            .child(icon(glyph, 14., MUTED_FG()))
            .child(div().min_w_0().truncate().child(name))
    };
    let session = |name: &'static str| {
        row()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(40.))
            .px_3()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(
                div()
                    .flex_none()
                    .text_size(px(11.))
                    .text_color(rgb(EMERALD_300))
                    .child(text("language-sample-done")),
            )
    };
    row()
        .debug_selector(move || format!("language-sample-{tag}"))
        .font_family(sans_of(language.tag))
        .when(turned, |b| b.text_right())
        .rounded(px(12.))
        .border_1()
        .border_color(input_border())
        .bg(SURFACE())
        .text_size(px(12.))
        .line_height(px(18.))
        .child(
            div()
                .debug_selector(|| "language-sample-sidebar".into())
                .flex_none()
                .min_w(px(124.))
                .max_w(relative(0.5))
                .h_full()
                .flex()
                .flex_col()
                .gap_1()
                .px_2()
                .py(px(10.))
                .map(|b| if turned { b.border_l_1() } else { b.border_r_1() })
                .border_color(border())
                .child(item("home", text("language-sample-home")).bg(alpha(FOREGROUND(), 0x12)))
                .child(item("puzzle", text("language-sample-plugins")))
                .child(item("settings", text("language-sample-settings"))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .gap_2()
                .p(px(14.))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(15.))
                        .line_height(px(24.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(text("language-sample-home")),
                )
                .child(session("login-form"))
                .child(session("release-notes"))
                .child(div().flex_1())
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .map(|b| if turned { b.justify_start() } else { b.justify_end() })
                        .h(px(44.))
                        .px_2()
                        .rounded(px(12.))
                        .border_1()
                        .border_color(input_border())
                        .child(
                            div()
                                .debug_selector(|| "language-sample-send".into())
                                .px_3()
                                .py_1()
                                .rounded(px(RADIUS_MD))
                                .bg(PRIMARY())
                                .text_color(PRIMARY_FG())
                                .font_weight(FontWeight::MEDIUM)
                                .child(text("language-sample-send")),
                        ),
                ),
        )
}

/// The field that searches the languages, while 「言語」 is shown.
pub(in crate::ui) fn field<'a>(root: &'a Root, cx: &App) -> Option<&'a Entity<TextInput>> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    if !trial::settings_shown(root) {
        return None;
    }
    let rows = categories(
        live,
        root.chat_text_size,
        &root.notify,
        root.ctrl_enter_send,
        Some(summary(&root.language)),
    );
    let nav = &root.settings_page(cx).nav;
    let shown = nav.shown(&rows, trial::settings_narrow(&root.sidebar))?;
    (shown.id == Category::Language).then_some(&root.language.search)
}

/// Esc in the field, as in 「設定を探す」: it clears what was typed, then leaves the field. Whether the field had the keys.
pub(in crate::ui) fn leave_field(root: &Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    let search = root.language.search.clone();
    if !search.focus_handle(cx).is_focused(window) {
        return false;
    }
    if search.read(cx).text().is_empty() {
        window.focus(&root.focus, cx);
    } else {
        search.update(cx, |input, cx| input.set_text("", cx));
        cx.notify();
    }
    true
}

impl Root {
    fn look_at_language(&mut self, row: Option<&'static Language>, cx: &mut Context<Self>) {
        self.language.looked = row;
        cx.notify();
    }

    /// Goes by `key` to another language of the list, in view; whether it is a key that does.
    fn step_language(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let rows = self.language.rows(cx);
        let Some(last) = rows.len().checked_sub(1) else {
            return false;
        };
        let at = rows.iter().position(|row| *row == self.language.looked);
        let to = match (key, at) {
            ("home", _) | ("down", None) => 0,
            ("end", _) | ("up", None) => last,
            ("down", Some(at)) => (at + 1) % rows.len(),
            ("up", Some(at)) => at.checked_sub(1).unwrap_or(last),
            _ => return false,
        };
        self.language.list.scroll_to_item(to);
        self.look_at_language(rows[to], cx);
        true
    }

    /// Puts the screens in the language looked at from now on, and keeps it for the next run.
    fn use_looked_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        let picked = self.language.looked;
        self.language.picked = picked;
        put_in(self.language.language_of(picked));
        fonts::set_in(i18n::in_use().tag);
        set_egpui_theme(cx);
        reading::turn(window, cx);
        // Made in the language before: the sample of a conversation.
        self.change_settings(cx, |settings| settings.sample = OnceCell::new());
        self.language.error = self
            .save_config(|saved| saved.language = picked.map(|language| language.tag.to_owned()))
            .err()
            .map(|e| i18n::text_with("language-not-saved", [("error", e.into())]).into());
        cx.notify();
        // What is drawn of the screens is kept until what it shows changes, which the language is no part of.
        cx.refresh_windows();
    }
}

/// Puts the screens in `language`: in a test, on its own thread, as the tests beside it read theirs in Japanese.
fn put_in(language: &'static Language) {
    if cfg!(test) {
        i18n::use_language_on_this_thread(language);
    } else {
        i18n::use_language(language);
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The texts of the screens in each language (4rtofl/Gasho.Epic#1286): Fluent files, `locales/<tag>/<screen>.ftl`, built
//! into the program. A text is asked for by its id, the same in every language, and one a language has no translation
//! of is in English.
//!
//! To add a text, put it under the same id in the file of every language. To add a language, make its folder with the
//! files the others have, name it with [`language!`] and offer it in [`crate::trial::LANGUAGES`]. Ids are written out
//! where they are asked for, so that a text can be searched for by its id: only those of the languages' names are put
//! together ([`Language::name_in`]). What is left out fails the required check fmt (`scripts/check-translations.ts`); how
//! to translate is in `.agents/skills/translate-texts/SKILL.md`.

use std::borrow::Cow;
use std::cell::Cell;
use std::fmt;
use std::sync::{OnceLock, PoisonError, RwLock};

/// What fills a place of a text, for the screens, which do not depend on fluent-bundle themselves.
pub use fluent_bundle::FluentValue;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};

use crate::digits::in_threes;

/// A language the screens can be in.
pub struct Language {
    /// Its BCP 47 tag, such as `ja`: its folder's name, and how it is kept in `gpui.json`.
    pub tag: &'static str,
    /// Its name in itself.
    pub name: &'static str,
    /// What its files hold.
    files: &'static [&'static str],
    /// Read as its first text is asked for.
    texts: OnceLock<FluentBundle<FluentResource>>,
}

/// The language of the folder `locales/<tag>`.
macro_rules! language {
    ($tag:literal, $name:literal) => {
        Language::new(
            $tag,
            $name,
            &[
                include_str!(concat!("../../../locales/", $tag, "/accounts.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/app.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/browser.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/chat.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/clone.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/common.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/composer.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/conversation.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/devices.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/dialogs.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/files.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/g2rusl.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/graph.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/home.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/http.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/images.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/language.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/machines.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/number.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/orchestration.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/plugins.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/reactions.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/senju.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/settings.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/setup.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/sidebar.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/tabs.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/time.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/together.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/turns.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/usage.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/visuals.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/viewer.ftl")),
            ],
        )
    };
}

pub static ARABIC: Language = language!("ar", "العربية");
pub static ENGLISH: Language = language!("en", "English");
pub static HEBREW: Language = language!("he", "עברית");
pub static JAPANESE: Language = language!("ja", "日本語");

/// Gasho Canary's besides (4rtofl/Gasho.Epic#1291).
#[cfg(feature = "canary")]
mod canary {
    use super::Language;

    pub static BENGALI: Language = language!("bn", "বাংলা");
    pub static BRAZILIAN_PORTUGUESE: Language = language!("pt-BR", "Português (Brasil)");
    pub static CZECH: Language = language!("cs", "Čeština");
    pub static DANISH: Language = language!("da", "Dansk");
    pub static DUTCH: Language = language!("nl", "Nederlands");
    pub static EUROPEAN_PORTUGUESE: Language = language!("pt-PT", "Português (Portugal)");
    pub static FINNISH: Language = language!("fi", "Suomi");
    pub static FRENCH: Language = language!("fr", "Français");
    pub static GERMAN: Language = language!("de", "Deutsch");
    pub static GREEK: Language = language!("el", "Ελληνικά");
    pub static HINDI: Language = language!("hi", "हिन्दी");
    pub static HUNGARIAN: Language = language!("hu", "Magyar");
    pub static INDONESIAN: Language = language!("id", "Bahasa Indonesia");
    pub static ITALIAN: Language = language!("it", "Italiano");
    pub static KOREAN: Language = language!("ko", "한국어");
    pub static MALAY: Language = language!("ms", "Bahasa Melayu");
    pub static NORWEGIAN: Language = language!("nb", "Norsk bokmål");
    pub static POLISH: Language = language!("pl", "Polski");
    pub static ROMANIAN: Language = language!("ro", "Română");
    pub static RUSSIAN: Language = language!("ru", "Русский");
    pub static SIMPLIFIED_CHINESE: Language = language!("zh-Hans", "简体中文");
    pub static SPANISH: Language = language!("es", "Español");
    pub static SWEDISH: Language = language!("sv", "Svenska");
    pub static THAI: Language = language!("th", "ไทย");
    pub static TOKI_PONA: Language = language!("tok", "toki pona");
    pub static TRADITIONAL_CHINESE: Language = language!("zh-Hant", "繁體中文");
    pub static TURKISH: Language = language!("tr", "Türkçe");
    pub static UKRAINIAN: Language = language!("uk", "Українська");
    pub static VIETNAMESE: Language = language!("vi", "Tiếng Việt");
}
#[cfg(feature = "canary")]
pub use canary::*;

thread_local! {
    /// The language of the text being put together, for the numbers in it: what writes them is a function that can hold
    /// nothing ([`FluentBundle::set_formatter`]).
    static PUT_TOGETHER_IN: Cell<Option<&'static Language>> = const { Cell::new(None) };
}

impl Language {
    pub const fn new(tag: &'static str, name: &'static str, files: &'static [&'static str]) -> Self {
        Self {
            tag,
            name,
            files,
            texts: OnceLock::new(),
        }
    }

    /// Its name in `language`.
    pub fn name_in(&self, language: &'static Language) -> Cow<'static, str> {
        language.text(&format!("language-name-{}", self.tag))
    }

    /// Whether it is read from right to left.
    pub fn reads_right_to_left(&self) -> bool {
        matches!(self.tag, "ar" | "he")
    }

    /// The text `id`, which has nothing to fill in.
    pub fn text(&'static self, id: &str) -> Cow<'static, str> {
        self.or_english(id, None)
    }

    /// The text `id` with `args` in the places it names them, a number choosing the form the language has for it.
    pub fn text_with<'a>(
        &'static self,
        id: &str,
        args: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>,
    ) -> String {
        self.or_english(id, Some(&args.into_iter().collect())).into_owned()
    }

    /// Whether it has a translation of its own of the text `id`.
    pub fn has(&'static self, id: &str) -> bool {
        self.texts.get_or_init(|| self.read()).has_message(id)
    }

    /// The number `n` with its digits in groups of three: 1,234, or 1.234 in German.
    pub fn grouped(&'static self, n: u64) -> String {
        in_threes(&n.to_string(), &self.text("number-group"))
    }

    fn or_english(&'static self, id: &str, args: Option<&FluentArgs>) -> Cow<'static, str> {
        let text = self.own(id, args).or_else(|| ENGLISH.own(id, args));
        debug_assert!(text.is_some(), "no language has the text {id}");
        text.unwrap_or_else(|| id.to_owned().into())
    }

    /// Its own text `id`: none where it has no translation of it.
    fn own(&'static self, id: &str, args: Option<&FluentArgs>) -> Option<Cow<'static, str>> {
        let texts = self.texts.get_or_init(|| self.read());
        let pattern = texts.get_message(id)?.value()?;
        let mut errors = Vec::new();
        let around = PUT_TOGETHER_IN.replace(Some(self));
        let text = texts.format_pattern(pattern, args, &mut errors);
        PUT_TOGETHER_IN.set(around);
        debug_assert!(errors.is_empty(), "{id} in {}: {errors:?}", self.tag);
        Some(text)
    }

    /// What of its files can be read: a mistake in them stops the tests, and leaves an app out in the world the rest.
    fn read(&self) -> FluentBundle<FluentResource> {
        let tag = self.tag.parse().expect("a language is named by its BCP 47 tag");
        let mut texts = FluentBundle::new_concurrent(vec![tag]);
        // The marks Fluent puts around what it fills in keep an English name in an Arabic text from moving the words
        // beside it. In the other languages they would only be in every text copied or compared.
        texts.set_use_isolating(self.reads_right_to_left());
        texts.set_formatter(Some(|value, _| match value {
            // Fluent's NUMBER groups the digits unless told not to; fluent-bundle leaves that to its user.
            FluentValue::Number(n) if n.options.use_grouping && n.value >= 0. && n.value.fract() == 0. => {
                PUT_TOGETHER_IN.get().map(|language| language.grouped(n.value as u64))
            }
            _ => None,
        }));
        for file in self.files {
            let file = FluentResource::try_new((*file).to_owned()).unwrap_or_else(|(read, errors)| {
                debug_assert!(errors.is_empty(), "a file of {}: {errors:?}", self.tag);
                read
            });
            let added = texts.add_resource(file);
            debug_assert!(added.is_ok(), "two texts of {} have one id: {added:?}", self.tag);
        }
        texts
    }

    /// Whether `os`, the tag of a language and often of where it is spoken (`ja-JP`), is of this one.
    fn is_of(&self, os: &str) -> bool {
        os.get(..self.tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(self.tag))
            && matches!(os.as_bytes().get(self.tag.len()), None | Some(b'-'))
    }
}

impl PartialEq for Language {
    fn eq(&self, other: &Self) -> bool {
        self.tag == other.tag
    }
}

impl fmt::Debug for Language {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Language({})", self.tag)
    }
}

/// The language used among `offered`: the one `picked` in the settings, by its tag; until one is, or while it is not
/// offered, the OS's (`os`); and English where that is not offered either.
pub fn resolve(offered: &[&'static Language], picked: Option<&str>, os: Option<&str>) -> &'static Language {
    let os = os.map(as_named_here);
    let tagged = |tag: &str| offered.iter().copied().find(|language| language.tag == tag);
    picked
        .and_then(tagged)
        .or_else(|| {
            let of_os = offered
                .iter()
                .copied()
                .filter(|language| os.is_some_and(|os| language.is_of(os)));
            of_os.max_by_key(|language| language.tag.len())
        })
        .or_else(|| tagged(ENGLISH.tag))
        .or_else(|| offered.first().copied())
        .unwrap_or(&ENGLISH)
}

/// The tag `os` of an OS's language as the languages here are named. The OSes tell Chinese by its script or only by where
/// it is spoken, and this app by its script; Portuguese outside Brazil is Portugal's, and Norwegian is Bokmål.
fn as_named_here(os: &str) -> &str {
    let mut parts = os.split('-');
    let language = parts.next().unwrap_or_default();
    let is = |tag: &str| language.eq_ignore_ascii_case(tag);
    let says = |any: &[&str]| {
        parts
            .clone()
            .any(|part| any.iter().any(|tag| part.eq_ignore_ascii_case(tag)))
    };
    if is("zh") {
        let traditional = says(&["Hant"]) || !says(&["Hans"]) && says(&["TW", "HK", "MO"]);
        if traditional { "zh-Hant" } else { "zh-Hans" }
    } else if is("pt") {
        let brazil = says(&["BR"]) || parts.clone().next().is_none();
        if brazil { "pt-BR" } else { "pt-PT" }
    } else if is("no") || is("nn") {
        "nb"
    } else {
        os
    }
}

/// The tag of the language the OS is set to, such as `ja-JP`: the first of them where it has several.
pub fn os_language() -> Option<String> {
    sys_locale::get_locale()
}

/// The language the screens are in: Japanese until [`use_language`] says another.
static IN_USE: RwLock<&'static Language> = RwLock::new(&JAPANESE);

thread_local! {
    static ON_THIS_THREAD: Cell<Option<&'static Language>> = const { Cell::new(None) };
}

/// The language the screens are in.
pub fn in_use() -> &'static Language {
    ON_THIS_THREAD
        .get()
        .unwrap_or_else(|| *IN_USE.read().unwrap_or_else(PoisonError::into_inner))
}

/// Puts the screens in `language` from their next drawing on.
pub fn use_language(language: &'static Language) {
    *IN_USE.write().unwrap_or_else(PoisonError::into_inner) = language;
}

/// Puts what is drawn on this thread alone in `language`, for the tests: they run side by side, one to a thread, and
/// most of them read Japanese.
pub fn use_language_on_this_thread(language: &'static Language) {
    ON_THIS_THREAD.set(Some(language));
}

/// The text `id` in the language the screens are in ([`Language::text`]).
pub fn text(id: &str) -> Cow<'static, str> {
    in_use().text(id)
}

/// The text `id` with `args` in the language the screens are in ([`Language::text_with`]).
pub fn text_with<'a>(id: &str, args: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>) -> String {
    in_use().text_with(id, args)
}

/// A USD amount formatted to two decimal places using the current language's decimal mark.
pub fn cost_number(cost: f64) -> String {
    decimal(&format!("{cost:.2}"))
}

/// A USD amount formatted for the current language (e.g. `$1.23`, `1,23\u{00A0}$`, `US$\u{00A0}1,23`).
pub fn cost_usd(cost: f64) -> String {
    text_with("home-cost", [("cost", cost_number(cost).into())])
}

/// A labeled USD amount formatted for the current language (e.g. `Cost $1.23`, `Kosten: 1,23\u{00A0}$`).
pub fn cost_label(cost: f64) -> String {
    text_with("tabs-cost", [("cost", cost_number(cost).into())])
}

/// Whether the screens are in a language read from right to left.
pub fn reads_right_to_left() -> bool {
    in_use().reads_right_to_left()
}

/// The texts the text `id` lists, with spaces between them: the names of the months, for one. A no-break space is one
/// inside a name.
pub fn list(id: &str) -> Vec<String> {
    text(id).split_ascii_whitespace().map(str::to_owned).collect()
}

/// The text `id` with `args`, as what comes before the place `place` in it and what comes after, for what is drawn there
/// another way than the text: a command, a name in bold.
pub fn around<'a>(
    id: &str,
    place: &'a str,
    args: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>,
) -> (String, String) {
    // Of the characters kept for a program's own use: in no text.
    const HERE: &str = "\u{e000}";
    let text = text_with(id, args.into_iter().chain([(place, HERE.into())]));
    let (before, after) = text.split_once(HERE).unwrap_or((&text, ""));
    // The marks around the place (`Language::read`) hold nothing now.
    let before = before.strip_suffix('\u{2068}').unwrap_or(before);
    let after = after.strip_prefix('\u{2069}').unwrap_or(after);
    (before.to_owned(), after.to_owned())
}

/// The number `n` written without its digits grouped: `1234`, not `1,234`.
pub fn plain<'a>(n: impl Into<FluentValue<'a>>) -> FluentValue<'a> {
    match n.into() {
        FluentValue::Number(mut n) => {
            n.options.use_grouping = false;
            FluentValue::Number(n)
        }
        other => other,
    }
}

/// 「a、b」, "a, b": things listed in a sentence.
pub fn listed<T: AsRef<str>>(items: impl IntoIterator<Item = T>) -> String {
    joined(items, &text("common-comma"))
}

/// 「a・b」, "a · b": things put side by side, each by itself.
pub fn dotted<T: AsRef<str>>(items: impl IntoIterator<Item = T>) -> String {
    joined(items, &text("common-dot"))
}

/// "a · b": names, places and times in a row, with the same dot in every language. After an empty first one, the rest of
/// a row whose start is drawn apart from it: " · b".
pub fn in_a_row<T: AsRef<str>>(items: impl IntoIterator<Item = T>) -> String {
    joined(items, " · ")
}

fn joined<T: AsRef<str>>(items: impl IntoIterator<Item = T>, between: &str) -> String {
    let mut items = items.into_iter();
    let Some(first) = items.next() else {
        return String::new();
    };
    let mut joined = first.as_ref().to_owned();
    for (i, item) in items.enumerate() {
        if i == 0 {
            joined = starting(&joined);
        }
        joined.push_str(between);
        joined.push_str(&apart(item.as_ref()));
    }
    joined
}

/// 「1.2 → 1.3」: what changes, and what it changes to, or that alone (「→ 1.3」). The arrow goes as the line is read.
pub fn from_to(from: Option<&str>, to: &str) -> String {
    if !reads_right_to_left() {
        return from.map_or_else(|| format!("→ {to}"), |from| format!("{from} → {to}"));
    }
    let to = apart(to);
    let line = from.map_or_else(|| starting(""), starting);
    let space = if from.is_some() { " " } else { "" };
    format!("{line}{space}← {to}")
}

/// `item` where a line put together of several starts: from the right on screens read from there, whatever the item is
/// in. A name in English would start it from the left.
pub fn starting(item: &str) -> String {
    if !reads_right_to_left() {
        return item.to_owned();
    }
    let item = if item.is_empty() { String::new() } else { apart(item) };
    format!("\u{200f}{item}")
}

/// `item` with the marks that keep its letters from being put in order together with those beside it, as Fluent puts
/// around what a text takes ([`Language::text_with`]).
pub fn apart(item: &str) -> String {
    if reads_right_to_left() {
        format!("\u{2068}{item}\u{2069}")
    } else {
        item.to_owned()
    }
}

/// The units large numbers are cut short with in the language the screens are in, the smallest first, and how many
/// digits each takes: 4 and 万, 億, 兆, 京 in Japanese; 3 and K, M, B, T in English.
pub fn number_units() -> (usize, Vec<String>) {
    let mut units = list("number-units");
    let digits = (!units.is_empty()).then(|| units.remove(0).parse().ok()).flatten();
    debug_assert!(
        digits.is_some(),
        "number-units begins with how many digits a unit takes"
    );
    (digits.unwrap_or(3), units)
}

/// 1847 → "1,847", as the language the screens are in writes it ([`Language::grouped`]).
pub fn grouped(n: u64) -> String {
    in_use().grouped(n)
}

/// `number`, written of digits and a point, with the mark the language the screens are in puts before the decimals: 1.5,
/// or 1,5 in German.
pub fn decimal(number: &str) -> String {
    number.replace('.', &text("number-decimal"))
}

/// `number`, written of digits and a point, in the unit the text `unit` gives it: 1.5 MB, or 1,5 Mo in French.
pub fn bytes(unit: &str, number: &str) -> String {
    text_with(unit, [("number", decimal(number).into())])
}

/// `number`, as the screens show it, of the units `unit` ([`number_units`]): 1.2万, 12.3K, or 12,3 Tsd. in German.
pub fn in_units(number: String, unit: &str) -> String {
    text_with("number-in-units", [("number", number.into()), ("unit", unit.into())])
}

/// Dates as the language the screens are in writes them (`locales/<tag>/time.ftl`).
pub mod dates {
    use super::{list, plain, text_with};

    /// The names of the months, January first, as a date has them.
    pub fn months() -> Vec<String> {
        list("time-months")
    }

    /// The names of the days of the week, Sunday first.
    pub fn weekdays() -> Vec<String> {
        list("time-weekdays")
    }

    /// The name of the month `month`, from 1.
    fn name(month: i64) -> String {
        (usize::try_from(month - 1).ok())
            .and_then(|at| months().into_iter().nth(at))
            .unwrap_or_default()
    }

    /// The name of the day `weekday` of the week, 0 for Sunday.
    pub fn weekday(weekday: usize) -> String {
        weekdays().into_iter().nth(weekday).unwrap_or_default()
    }

    /// 「12月6日」, "Dec 6".
    pub fn month_day(month: i64, day: i64) -> String {
        text_with("time-month-day", [("month", name(month).into()), ("day", plain(day))])
    }

    /// 12/6, or 6.12. in German: `day` in figures, with the zero that it may have before it.
    pub fn month_day_in_figures(month: i64, day: &str) -> String {
        text_with("time-month-day-figures", [("month", plain(month)), ("day", day.into())])
    }

    /// 2026/12/6, or 6.12.2026 in German.
    pub fn year_month_day_in_figures(year: i64, month: i64, day: i64) -> String {
        text_with(
            "time-year-month-day-figures",
            [("year", plain(year)), ("month", plain(month)), ("day", plain(day))],
        )
    }

    /// 「2026年12月」, "Dec 2026".
    pub fn year_month(year: i64, month: i64) -> String {
        text_with(
            "time-year-month",
            [("year", plain(year)), ("month", name(month).into())],
        )
    }

    /// 「2026年12月6日」, "Dec 6, 2026".
    pub fn year_month_day(year: i64, month: i64, day: i64) -> String {
        text_with(
            "time-year-month-day",
            [
                ("year", plain(year)),
                ("month", name(month).into()),
                ("day", plain(day)),
            ],
        )
    }

    /// 「2026年12月6日(日)」, "Sun, Dec 6, 2026"; `of_week` is 0 for Sunday.
    pub fn year_month_day_weekday(year: i64, month: i64, day: i64, of_week: usize) -> String {
        text_with(
            "time-year-month-day-weekday",
            [
                ("year", plain(year)),
                ("month", name(month).into()),
                ("day", plain(day)),
                ("weekday", weekday(of_week).into()),
            ],
        )
    }
}

/// Japanese in the source that no screen shows, such as words looked for in what people write or what a Gasho server
/// sends: what is in it is left as it is, and `scripts/check-translations.ts` passes it over.
#[macro_export]
macro_rules! not_shown {
    ($($code:tt)*) => { $($code)* };
}

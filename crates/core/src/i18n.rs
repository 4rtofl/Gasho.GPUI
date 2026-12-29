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

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

use crate::digits::grouped;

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
                include_str!(concat!("../../../locales/", $tag, "/conversation.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/devices.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/http.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/language.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/settings.ftl")),
                include_str!(concat!("../../../locales/", $tag, "/viewer.ftl")),
            ],
        )
    };
}

pub static ENGLISH: Language = language!("en", "English");
pub static JAPANESE: Language = language!("ja", "日本語");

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
        let text = texts.format_pattern(pattern, args, &mut errors);
        debug_assert!(errors.is_empty(), "{id} in {}: {errors:?}", self.tag);
        Some(text)
    }

    /// What of its files can be read: a mistake in them stops the tests, and leaves an app out in the world the rest.
    fn read(&self) -> FluentBundle<FluentResource> {
        let tag = self.tag.parse().expect("a language is named by its BCP 47 tag");
        let mut texts = FluentBundle::new_concurrent(vec![tag]);
        // The marks Fluent puts around what it fills in, for text read in both directions, would be in every text copied
        // or compared.
        texts.set_use_isolating(false);
        texts.set_formatter(Some(|value, _| match value {
            // Fluent's NUMBER groups the digits unless told not to; fluent-bundle leaves that to its user.
            FluentValue::Number(n) if n.options.use_grouping && n.value >= 0. && n.value.fract() == 0. => {
                Some(grouped(n.value as u64))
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

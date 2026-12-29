// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The word the line at the end of a conversation says while the session works, picked as gasho-web picks it
//! (`lib/pondering/phrases.ts`, from the Pondering plugin 1.0.2): a language, then one of its words, from the session
//! and the time the Gasho server saw the work start. So it stays the same while the work goes on, and every screen that
//! shows the work shows the same word.

use std::sync::OnceLock;

use crate::i18n::{self, ENGLISH, JAPANESE};

/// A word for the work going on, and its language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub text: &'static str,
    /// A BCP 47 tag, as gasho-web's `lang` attribute has it.
    pub lang: &'static str,
}

/// How many of the languages of [`phrases`] are gasho-web's: the first ones, which it picks among.
const OF_GASHO_WEB: usize = 6;

/// The words by their languages: gasho-web's in its order, where a language's place picks it, then those of the other
/// languages the screens can be in.
fn phrases() -> &'static [(&'static str, Vec<&'static str>)] {
    static PHRASES: OnceLock<Vec<(&str, Vec<&str>)>> = OnceLock::new();
    PHRASES.get_or_init(|| {
        let mut languages: Vec<(&str, Vec<&str>)> = Vec::new();
        for line in include_str!("phrases.txt").lines() {
            if let Some(tag) = line.strip_prefix('[').and_then(|line| line.strip_suffix(']')) {
                languages.push((tag, Vec::new()));
            } else if let Some((_, words)) = languages.last_mut().filter(|_| !line.is_empty()) {
                words.push(line);
            }
        }
        languages
    })
}

impl Phrase {
    /// The word for `seed` (`<session>/<start of the work>`): each language of gasho-web's as likely as the others,
    /// then each of its words. On screens in another language than Japanese, of the words in that language alone, or in
    /// English where it has none (4rtofl/Gasho.Epic#1290).
    pub fn pick(seed: &str) -> Self {
        let phrases = phrases();
        let used = i18n::in_use();
        let (lang, list) = if *used == JAPANESE {
            &phrases[hash(&format!("lang:{seed}")) as usize % OF_GASHO_WEB]
        } else {
            let of = |tag: &str| phrases.iter().find(|(lang, _)| *lang == tag);
            (of(used.tag).or_else(|| of(ENGLISH.tag))).expect("English has its words")
        };
        Self {
            text: list[hash(&format!("phrase:{seed}")) as usize % list.len()],
            lang,
        }
    }
}

/// gasho-web's `hash`: FNV-1a (32 bits) over the characters, mixed at the end as MurmurHash3's fmix32, without which
/// the lowest bit would be the parity of the characters and the language would decide half of its words.
fn hash(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for c in s.chars() {
        h = (h ^ u32::from(c)).wrapping_mul(0x0100_0193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use super::*;

    #[test]
    fn on_screens_in_another_language_than_japanese_the_word_is_in_theirs() {
        use crate::i18n::{ARABIC, ENGLISH, HEBREW, use_language_on_this_thread};

        let seeds: Vec<_> = (0..200).map(|i| format!("s{i}/1731580000000")).collect();
        let langs = |seeds: &[String]| -> HashSet<_> { seeds.iter().map(|seed| Phrase::pick(seed).lang).collect() };
        assert_eq!(langs(&seeds).len(), 6);
        for language in [&ENGLISH, &ARABIC, &HEBREW] {
            use_language_on_this_thread(language);
            assert_eq!(langs(&seeds), HashSet::from([language.tag]));
        }
    }

    #[cfg(feature = "canary")]
    #[test]
    fn each_of_the_thirty_languages_has_words_of_its_own() {
        for language in crate::trial::LANGUAGES {
            if *language != JAPANESE {
                i18n::use_language_on_this_thread(language);
                assert_eq!(Phrase::pick("s1/1731580000000").lang, language.tag);
            }
        }
    }

    #[test]
    fn the_hash_is_gasho_webs() {
        // gasho-web's `hash` gives these (Node 24).
        for (s, want) in [
            ("", 2_872_998_923),
            ("a", 444_641_715),
            ("b", 2_193_908_274),
            ("lang:s1/1731580000000", 71_353_379),
            ("考え中", 1_299_190_447),
            ("😀x", 3_614_861_243),
        ] {
            assert_eq!(hash(s), want, "{s:?}");
        }
    }

    #[test]
    fn a_seed_gets_the_word_gasho_web_gives_it() {
        // gasho-web's `pickPhrase` gives these (Node 24).
        for (seed, lang, text) in [
            ("s1/1731580000000", "tok", "mi alasa e sona"),
            ("s1/", "de", "Entwirren"),
            ("d5f0c1aa-session/1731580037123", "ja", "うなっています"),
            ("s1/1765432100123.5", "tok", "mi toki insa"),
            ("abc/1", "zh-Hans", "绞尽脑汁中"),
        ] {
            assert_eq!(Phrase::pick(seed), Phrase { text, lang }, "{seed}");
        }
    }

    #[test]
    fn the_seeds_of_many_works_reach_every_word_and_each_language_as_often() {
        let mut seen: HashMap<&str, HashSet<&str>> = HashMap::new();
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for i in 0..6000_u64 {
            let phrase = Phrase::pick(&format!("d5f0c1aa-session/{}", 1_731_580_000_000 + i * 37_123));
            seen.entry(phrase.lang).or_default().insert(phrase.text);
            *counts.entry(phrase.lang).or_default() += 1;
        }
        for (lang, list) in &phrases()[..OF_GASHO_WEB] {
            assert_eq!(seen[lang].len(), list.len(), "{lang}");
            // A sixth of 6000 is 1000.
            assert!((800..1200).contains(&counts[lang]), "{counts:?}");
            assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len(), "{lang}");
        }
    }
}

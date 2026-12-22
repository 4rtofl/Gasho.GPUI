// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The word the line at the end of a conversation says while the session works, picked as gasho-web picks it
//! (`lib/pondering/phrases.ts`, from the Pondering plugin 1.0.2): a language, then one of its words, from the session
//! and the time the Gasho server saw the work start. So it stays the same while the work goes on, and every screen that
//! shows the work shows the same word.

/// A word for the work going on, and its language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phrase {
    pub text: &'static str,
    /// A BCP 47 tag, as gasho-web's `lang` attribute has it.
    pub lang: &'static str,
}

/// gasho-web's words, in its order of the languages: a language's place picks it.
const PHRASES: [(&str, &[&str]); 6] = [
    (
        "ja",
        &[
            "考え中",
            "思案中",
            "熟考中",
            "沈思黙考中",
            "頭をひねっています",
            "知恵を絞っています",
            "練っています",
            "こねています",
            "煮込んでいます",
            "醸しています",
            "ひらめき待ち",
            "段取り中",
            "吟味しています",
            "組み立てています",
            "うなっています",
            "腕を組んでいます",
        ],
    ),
    (
        "en",
        &[
            "Pondering",
            "Mulling",
            "Musing",
            "Ruminating",
            "Noodling",
            "Tinkering",
            "Puzzling",
            "Brewing",
            "Simmering",
            "Percolating",
            "Contemplating",
            "Deliberating",
            "Cogitating",
            "Brainstorming",
            "Untangling",
            "Crafting",
            "Weaving",
            "Whittling",
            "Kneading",
            "Wrangling",
        ],
    ),
    (
        "ko",
        &[
            "생각하는 중",
            "궁리하는 중",
            "고민하는 중",
            "숙고하는 중",
            "곰곰이 생각하는 중",
            "머리를 굴리는 중",
            "뚝딱뚝딱 만드는 중",
            "실타래를 푸는 중",
            "차근차근 정리하는 중",
            "아이디어를 굽는 중",
            "끙끙대는 중",
            "이리저리 맞춰 보는 중",
        ],
    ),
    (
        "zh-Hans",
        &[
            "思考中",
            "琢磨中",
            "酝酿中",
            "构思中",
            "推敲中",
            "斟酌中",
            "沉思中",
            "冥思苦想中",
            "绞尽脑汁中",
            "捣鼓中",
            "盘算中",
            "理清头绪中",
            "灵感孵化中",
            "慢慢炖着",
        ],
    ),
    (
        "de",
        &[
            "Grübeln",
            "Nachdenken",
            "Tüfteln",
            "Sinnieren",
            "Werkeln",
            "Basteln",
            "Brüten",
            "Knobeln",
            "Abwägen",
            "Köcheln",
            "Ausklamüsern",
            "Durchdenken",
            "Herumprobieren",
            "Sortieren",
            "Feilen",
            "Entwirren",
        ],
    ),
    // Toki Pona (ISO 639-3: tok).
    (
        "tok",
        &[
            "mi pali",
            "mi toki insa",
            "lawa mi li pali",
            "mi alasa e sona",
            "mi lukin e lipu",
            "mi pona e ijo",
            "mi kama sona",
            "mi pali e nasin",
            "mi pali e ilo",
        ],
    ),
];

impl Phrase {
    /// The word for `seed` (`<session>/<start of the work>`): each language as likely as the others, then each of
    /// its words.
    pub fn pick(seed: &str) -> Self {
        let (lang, list) = PHRASES[hash(&format!("lang:{seed}")) as usize % PHRASES.len()];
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
        use crate::i18n::{ENGLISH, use_language_on_this_thread};

        let seeds: Vec<_> = (0..200).map(|i| format!("s{i}/1731580000000")).collect();
        let langs = |seeds: &[String]| -> HashSet<_> { seeds.iter().map(|seed| Phrase::pick(seed).lang).collect() };
        assert_eq!(langs(&seeds).len(), 6);
        use_language_on_this_thread(&ENGLISH);
        assert_eq!(langs(&seeds), HashSet::from(["en"]));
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
        for (lang, list) in PHRASES {
            assert_eq!(seen[lang].len(), list.len(), "{lang}");
            // A sixth of 6000 is 1000.
            assert!((800..1200).contains(&counts[lang]), "{counts:?}");
            assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len(), "{lang}");
        }
    }
}

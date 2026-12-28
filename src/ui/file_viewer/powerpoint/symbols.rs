// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the fonts of symbols draw: a letter in one is a tick or an arrow. rpptx finds nothing in them, nor does every
//! machine have them.

/// What each of these fonts draws from 0x20 on, 16 in a row, as the character for it, or for one much like it that the
/// app's fonts have.
#[rustfmt::skip]
static FONTS: [(&str, [&str; 14]); 4] = [
    ("Wingdings", [
        " ✏✂✂👓🔔📖🕯☎☎✉📧📪📫📬📭",
        "📁📂📄📃📑🗄\u{231B}⌨🖱🖲💻🖥💾💾◎✍",
        "✍✌👌👍👎☜☞☝☟✋☺😐☹💣☠🏳",
        "🏳✈☼💧❄✝✝✝✝✡☪☯🕉☸♈♉",
        "♊♋♌♍♎♏♐♑♒♓&&●○■□",
        "□❑❒◆◆◆❖◆☒▲⌘✿❀“” ",
        "⓪①②③④⑤⑥⑦⑧⑨⑩⓿❶❷❸❹",
        "❺❻❼❽❾❿❖❖❖❖❖❖❖❖·•",
        "▪○○○◉◎○▪□▲◆★✳✳✳✳",
        "◎◎◇◇◇★☆🕐🕑🕒🕓🕔🕕🕖🕗🕘",
        "🕙🕚🕛↵↳↰↱↵↴↵↳❖❖❖❖❖",
        "❖❖❖❖❖⌫⌦◀➢▲▼⬅➡⬆⬇←",
        "→↑↓↖↗↙↘⬅➡⬆⬇↖↗↙↘⇦",
        "⇨⇧⇩⇔↕↖↗↙↘▫▫✗✓☒☑ ",
    ]),
    ("Wingdings 2", [
        " ✏✒🖌✏✂✂☎📞📄📄📑📄📃📑📄",
        "📄📑📋🗑□□📠📠💿📼🖱🖱👍👎☜☞",
        "☜☞☜☞☜☞☝☟☝☟👆👇👆👇✋✗",
        "✓☒☑☒☒⊗⊗⊘⊘&&&&‽‽‽",
        "‽❖❖❖❖❖❖❖❖⓪①②③④⑤⑥",
        "⑦⑧⑨⑩⓿❶❷❸❹❺❻❼❽❾❿ ",
        "◉○○○₵†✝🕐🕑🕒🕓🕔🕕🕖🕗🕘",
        "🕙🕚🕛❖❖·•●●○○○◎◉◎▪",
        "▪■■□▣▣▣▣▣▣▣·◆◆◆◇",
        "◇◇◇◇·◆◆◆◇◇●●◓◒■◆",
        "■■■■■■+++++++×××",
        "××××✳✳✳✳✳✳✳✳✳✳✳✳",
        "✳✳✳✳✳▲▲◆◆★★✳✳✳✳✳",
        "✳▲◆★✳✳◆◆※⁂      ",
    ]),
    ("Wingdings 3", [
        " ←→↑↓↖↗↙↘⇤⇥↑⤓↖↘⇞",
        "⇟↔↕←→↑↓↓↵↳↰↱↰↵↵↴",
        "↵↳↵↳⇆⇅⇆⇅←→↑↓←→↩↪",
        "↻↺⎋⌅⌃⌥␣␣⇪⇪⇦⇨⇦⇨⇦⇨",
        "⇦⇨⇦⇨⇦⇨←→↑↓↖↗↙↘↔↕",
        "▲▼△▽◀▶◁▷◣◢◤◥◀▶▲ ",
        "▼▲▼◀▶▶▶▲▼←→↑↓←→↑",
        "↓←→↑↓◀▶▲▼←→↑↓←→↑",
        "↓⬅➡⬆⬇←→←→←→⬅■■▪▪",
        "→⬅➡◀▶◀▶▲▼⬅➡⬆⬇◀▶▲",
        "▼◀▶▲▼⬅➡⬆⬇↵↳↰↱↑↑↓",
        "↓←→↑↓↖↗↙↘←→↑↓↖↗↙",
        "↘⬅➡⬆⬇↖↗↙↘◀▶▲▼◁▷△",
        "▽               ",
    ]),
    ("Symbol", [
        " !∀#∃%&∋()*+,−./",
        "0123456789:;<=>?",
        "≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟ",
        "ΠΘΡΣΤΥςΩΞΨΖ[∴]⊥_",
        "‾αβχδεφγηιϕκλμνο",
        "πθρστυϖωξψζ{|}~ ",
        "                ",
        "                ",
        "€ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓",
        "°±″≥×∝∂•÷≠≡≈…|—↵",
        "ℵIRP⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉",
        "∠∇®©™∏√·¬∧∨⇔⇐↑⇒↓",
        "◊\u{3008}®©™∑(│([│[{{{│",
        " \u{3009}∫⌠│⌡)│)]│]}}} ",
    ]),
];

/// What Windows has from 0x80 to 0x9F: a slide has the letters of a font of symbols by these too.
const OF_WINDOWS: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8D}Ž\u{8F}\u{90}‘’“”•–—˜™š›œ\u{9D}žŸ";

/// A font of symbols.
#[derive(Clone, Copy)]
pub(super) struct Symbols(&'static [&'static str; 14]);

impl Symbols {
    /// The font `name`, if it is one of these.
    pub(super) fn of(name: &str) -> Option<Self> {
        let (_, its) = FONTS.iter().find(|(its, _)| its.eq_ignore_ascii_case(name))?;
        Some(Self(its))
    }

    /// The one that a character of [`is_symbol`] is in with no font told.
    pub(super) fn first() -> Self {
        Self(&FONTS[0].1)
    }

    /// What it draws for `character`, if that is one of its own.
    pub(super) fn drawn(self, character: char) -> Option<char> {
        let code = match u32::from(character) {
            code @ (0x20..0x7F | 0xA0..0x100) => code,
            code @ 0xF020..0xF100 => code - 0xF000,
            _ => 0x80 + OF_WINDOWS.chars().position(|its| its == character)? as u32,
        };
        let row = self.0[code as usize / 16 - 2];
        row.chars().nth(code as usize % 16).filter(|its| *its != ' ')
    }
}

/// Whether `character` is one that fonts of symbols alone have.
pub(super) fn is_symbol(character: char) -> bool {
    ('\u{F020}'..'\u{F100}').contains(&character)
}

/// What Webdings draws for `bullet`, or a dot.
pub(super) fn of_webdings(bullet: char) -> char {
    match bullet {
        '3' => '◀',
        '4' => '▶',
        '5' => '▲',
        '6' => '▼',
        'a' => '✓',
        'c' => '□',
        'g' => '■',
        'r' => '✗',
        _ => '•',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_font_has_a_character_for_every_letter() {
        for (name, rows) in &FONTS {
            assert!(rows.iter().all(|row| row.chars().count() == 16), "{name}");
        }
        assert_eq!(OF_WINDOWS.chars().count(), 0x20);
        let drawn = |font: &str, letter: char| Symbols::of(font).unwrap().drawn(letter);
        assert_eq!(drawn("wingdings", 'l'), Some('●'));
        assert_eq!(drawn("Wingdings", '\u{F0FC}'), Some('✓'));
        assert_eq!(drawn("Wingdings", 'Ÿ'), Some('•'));
        assert_eq!(drawn("Symbol", 'a'), Some('α'));
        assert_eq!(drawn("Wingdings", '日'), None);
    }
}

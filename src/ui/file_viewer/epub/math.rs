// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A formula of a chapter (MathML) on one line, as it is typed where there is nothing to set it with: `(a + b)/2`, `x²`.

use super::xml::Element;

/// A formula as it is shown.
pub(super) enum Formula {
    Line(String),
    /// In TeX, where its parts stand under each other, as a matrix's; or as the book says it, where it has no parts.
    Source(String),
}

pub(super) fn read(math: &Element) -> Formula {
    let mut on_a_line = true;
    // The name of a function is apart from what it is of, unless that is in brackets.
    let line = set(math, &mut on_a_line)
        .replace("\u{2061}(", "(")
        .replace('\u{2061}', " ");
    let source = || {
        let is_tex =
            |note: &&&Element| (note.attribute("encoding")).is_some_and(|name| name.to_lowercase().contains("tex"));
        let tex = math.all("annotation").iter().find(is_tex).map(|note| note.text());
        // This may be in TeX too, or in words for who hears it, or say that there are none.
        let said = (math.attribute("alttext")).filter(|text| text.contains('\\') || line.trim().is_empty());
        tex.or_else(|| said.map(|text| text.trim().to_owned()))
            .filter(|source| !source.is_empty())
    };
    match (!on_a_line || line.trim().is_empty()).then(source).flatten() {
        Some(source) => Formula::Source(source),
        None => Formula::Line(line.trim().to_owned()),
    }
}

/// `element` on a line; `on_a_line` is cleared where it does not go on one.
fn set(element: &Element, on_a_line: &mut bool) -> String {
    let parts: Vec<&Element> = (element.elements())
        .filter(|part| !matches!(part.name.as_str(), "annotation" | "annotation-xml"))
        .collect();
    let mut part = |i: usize| parts.get(i).map(|part| set(part, on_a_line)).unwrap_or_default();
    match element.name.as_str() {
        "mi" | "mn" | "ms" | "mtext" => element.text(),
        // Marks for what multiplies without a sign, and the like.
        "mo" => element.text().replace(['\u{2062}', '\u{2063}', '\u{2064}'], ""),
        "mspace" => " ".into(),
        "mphantom" | "mprescripts" | "none" => String::new(),
        "maction" | "semantics" => part(0),
        "mfrac" => {
            let (over, under) = (part(0), part(1));
            // One over the other with no line between, as in a binomial coefficient, is no fraction.
            if element.attribute("linethickness").is_some_and(is_nothing) {
                *on_a_line = false;
                return format!("{over}; {under}");
            }
            // `2x/3`, but `3/(2x)`.
            let over = if over.chars().all(char::is_alphanumeric) {
                over
            } else {
                grouped(over)
            };
            format!("{over}/{}", grouped(under))
        }
        "msqrt" => format!("√{}", grouped(row(&parts, on_a_line))),
        "mroot" => {
            let (of, degree) = (part(0), part(1));
            match letters(&degree, superscript) {
                Some(degree) => format!("{degree}√{}", grouped(of)),
                None => format!("{}^(1/{})", grouped(of), grouped(degree)),
            }
        }
        "msup" => raised(based(part(0)), &part(1)),
        "msub" | "munder" => lowered(based(part(0)), &part(1)),
        "mover" => {
            let (of, over) = (part(0), part(1));
            match accent(&over).filter(|_| of.chars().count() == 1) {
                Some(accent) => format!("{of}{accent}"),
                None => raised(based(of), &over),
            }
        }
        "msubsup" | "munderover" => {
            let under = lowered(based(part(0)), &part(1));
            raised(under, &part(2))
        }
        "mmultiscripts" => {
            let before = (parts.iter())
                .position(|part| part.name == "mprescripts")
                .unwrap_or(parts.len());
            let mut text = String::new();
            for i in (before + 1..parts.len()).step_by(2) {
                text = raised(lowered(text, &part(i)), &part(i + 1));
            }
            text.push_str(&part(0));
            for i in (1..before).step_by(2) {
                text = raised(lowered(text, &part(i)), &part(i + 1));
            }
            text
        }
        "mfenced" => {
            let mark = |name: &str, usual: &str| element.attribute(name).unwrap_or(usual).trim().to_owned();
            let between = match mark("separators", ",").chars().next() {
                Some(mark) => format!("{mark} "),
                None => String::new(),
            };
            let (open, close) = (mark("open", "("), mark("close", ")"));
            let within = match parts[..] {
                [only] if unboxed(only).name == "mtable" && !open.is_empty() && !close.is_empty() => {
                    table(unboxed(only), true, on_a_line)
                }
                _ => (0..parts.len()).map(part).collect::<Vec<_>>().join(&between),
            };
            format!("{open}{within}{close}")
        }
        "mtable" => table(element, false, on_a_line),
        _ => row(&parts, on_a_line),
    }
}

/// The rows of `table` after one another: those of a matrix, or of what is only set under each other, as equations are.
fn table(table: &Element, is_matrix: bool, on_a_line: &mut bool) -> String {
    *on_a_line = false;
    let mut line = String::new();
    for row in table.elements() {
        let cells: Vec<String> = row.elements().map(|cell| set(cell, on_a_line)).collect();
        let row = if is_matrix { cells.join(", ") } else { aligned(&cells) };
        if row.is_empty() {
            continue;
        }
        if !line.is_empty() {
            let is_open = |c: char| matches!(c, ',' | ';' | '.') || is_infix_letter(c);
            let goes_on = !is_matrix && line.ends_with(is_open);
            line.push_str(if goes_on { " " } else { "; " });
        }
        line.push_str(&row);
    }
    line
}

/// The cells of a row that are only to stand under those of the others: apart, but around a sign.
fn aligned(cells: &[String]) -> String {
    let mut line = String::new();
    for cell in cells.iter().map(|cell| cell.trim()).filter(|cell| !cell.is_empty()) {
        let sign = cell.chars().next().filter(|c| is_infix_letter(*c));
        if !line.is_empty() {
            let is_near = sign.is_some() || line.ends_with(is_infix_letter);
            line.push(if is_near { ' ' } else { '\u{2003}' });
        }
        // `= 1`, but `-1`.
        let after = (sign.filter(|sign| !matches!(sign, '+' | '-' | '−' | '±' | '∓')))
            .map(|sign| (sign, cell[sign.len_utf8()..].trim_start()))
            .filter(|(_, after)| {
                !after.is_empty() && !after.starts_with(|c: char| matches!(c, '=' | '^' | '_') || is_small(c))
            });
        match after {
            Some((sign, after)) => line.push_str(&format!("{sign} {after}")),
            None => line.push_str(cell),
        }
    }
    line
}

/// Whether the length `length` is 0, in whatever it is said.
fn is_nothing(length: &str) -> bool {
    let number = length.trim().trim_end_matches(|c: char| !c.is_ascii_digit());
    number.parse::<f32>() == Ok(0.)
}

/// `parts` after one another, with room around the signs between them.
fn row(parts: &[&Element], on_a_line: &mut bool) -> String {
    let is_bracket = |part: Option<&&Element>| part.is_some_and(|part| part.name == "mo" && is_fence(&part.text()));
    let texts: Vec<String> = (parts.iter().enumerate())
        .map(|(i, part)| {
            let is_within = is_bracket(parts[..i].last()) && is_bracket(parts.get(i + 1));
            let own = unboxed(part);
            if is_within && own.name == "mtable" {
                table(own, true, on_a_line)
            } else {
                set(part, on_a_line)
            }
        })
        .collect();
    // As that of a function, which a book has upright among letters that are not.
    let is_name = |i: usize| {
        let text = texts[i].as_str();
        matches!(parts[i].name.as_str(), "mi" | "mo")
            && text.chars().count() > 1
            && text.starts_with(char::is_lowercase)
            && text.chars().all(char::is_alphabetic)
    };
    let ends_one = |c: char| c.is_alphanumeric() || matches!(c, ')' | ']' | '}') || is_small(c);
    let mut line = String::new();
    for (i, (part, text)) in parts.iter().zip(&texts).enumerate() {
        let before = line.chars().next_back();
        let after = texts[i + 1..].iter().find_map(|text| text.chars().next());
        let is_between = before.is_some_and(|c| !matches!(c, ' ' | '(' | '[' | '{' | '|' | '√') && !is_infix_letter(c));
        if (is_name(i) && before.is_some_and(ends_one))
            || (i > 0 && is_name(i - 1) && text.starts_with(char::is_alphanumeric))
        {
            line.push(' ');
        }
        match text.as_str() {
            sign if part.name == "mo" && is_between && is_infix(sign) => line.push_str(&format!(" {sign} ")),
            "," | ";" if part.name == "mo" => line.push_str(&format!("{text} ")),
            text => line.push_str(&beside_others(part, text, before, after)),
        }
    }
    line
}

/// `text`, as which `element` is set, between the letters `before` and `after`: a fraction or a root in brackets, where
/// more would be read as under its line than is, as in `1/2x`. 2 and a third is `2 1/3`.
fn beside_others(element: &Element, text: &str, before: Option<char>, after: Option<char>) -> String {
    let goes_on_before = before.is_some_and(|c| !matches!(c, ' ' | '(' | '[' | '{' | '|' | ',') && !is_infix_letter(c));
    let goes_on_after =
        after.is_some_and(|c| !matches!(c, ' ' | ')' | ']' | '}' | '|' | ',' | ';' | '.' | ':') && !is_infix_letter(c));
    let is_grouped = match unboxed(element).name.as_str() {
        "mfrac" => {
            let of_numbers = text.chars().all(|c| c.is_ascii_digit() || c == '/');
            if of_numbers && before.is_some_and(|c| c.is_ascii_digit()) && !goes_on_after {
                return format!(" {text}");
            }
            goes_on_before || goes_on_after
        }
        "msqrt" | "mroot" => goes_on_after && !text.ends_with(')'),
        _ => false,
    };
    if is_grouped && !is_bracketed(text) {
        format!("({text})")
    } else {
        text.to_owned()
    }
}

/// What `element` is but for the boxes around it, which only say how large it is set, and the like.
fn unboxed(element: &Element) -> &Element {
    let mut parts = element.elements();
    match (element.name.as_str(), parts.next(), parts.next()) {
        ("mrow" | "mstyle" | "mpadded", Some(only), None) => unboxed(only),
        _ => element,
    }
}

/// Whether `text` is a bracket, or a line in the place of one.
fn is_fence(text: &str) -> bool {
    let mut letters = text.chars();
    let is_one = |c: char| {
        matches!(
            c,
            '(' | ')' | '[' | ']' | '{' | '}' | '|' | '‖' | '∥' | '⌈'..='⌋' | '⟨' | '⟩'
        )
    };
    letters.next().is_some_and(is_one) && letters.next().is_none()
}

fn is_infix_letter(c: char) -> bool {
    is_infix(c.encode_utf8(&mut [0; 4]))
}

fn is_infix(sign: &str) -> bool {
    let mut letters = sign.chars();
    match (letters.next(), letters.next()) {
        (Some('+' | '-' | '=' | '<' | '>' | '±' | '×' | '÷'), None) => true,
        // Arrows, and the signs of what is alike, larger or smaller, or in another set.
        (Some('\u{2190}'..='\u{21ff}' | '\u{2208}'..='\u{2213}' | '\u{2227}'..='\u{222a}'), None) => {
            sign != "∏" && sign != "∑"
        }
        (Some('\u{223c}'..='\u{228b}'), None) => true,
        (Some(_), Some('=')) => letters.next().is_none(),
        _ => false,
    }
}

/// `text`, in brackets unless it is a number, one letter or one of either with what is above or below it.
fn grouped(text: String) -> String {
    let own: String = text.chars().filter(|c| !is_small(*c)).collect();
    let is_number = own.chars().all(|c| c.is_ascii_digit() || c == '.');
    if own.chars().count() <= 1 || is_number || is_bracketed(&text) {
        text
    } else {
        format!("({text})")
    }
}

/// `text` for something to be put above or below its end: in brackets where that would be above its last part alone.
fn based(text: String) -> String {
    if text.contains([' ', '/', '√']) && !is_bracketed(&text) {
        format!("({text})")
    } else {
        text
    }
}

/// Whether the bracket that `text` begins with is closed at its end.
fn is_bracketed(text: &str) -> bool {
    let mut open = 0;
    text.starts_with('(')
        && text.char_indices().all(|(at, c)| {
            match c {
                '(' => open += 1,
                ')' => open -= 1,
                _ => {}
            }
            (open == 0) == (at + 1 == text.len())
        })
}

/// Whether `c` is above or below the line.
fn is_small(c: char) -> bool {
    matches!(c, '²' | '³' | '¹' | '′' | '″' | '\u{300}'..='\u{36f}' | '\u{2070}'..='\u{209f}' | '\u{20d0}'..='\u{20ff}'
        | '\u{1d2c}'..='\u{1d7f}' | '\u{1d9b}'..='\u{1dbf}' | '\u{2c7c}')
}

/// The mark that is put over a letter for `over`, which some write as that mark itself.
fn accent(over: &str) -> Option<char> {
    let mut letters = over.chars();
    if let (Some(mark @ ('\u{300}'..='\u{36f}' | '\u{20d0}'..='\u{20ff}')), None) = (letters.next(), letters.next()) {
        return Some(mark);
    }
    Some(match over {
        "¯" | "‾" | "ˉ" | "―" | "_" => '\u{304}',
        "^" | "ˆ" => '\u{302}',
        "~" | "˜" | "∼" => '\u{303}',
        "˙" | "." => '\u{307}',
        "¨" => '\u{308}',
        "`" | "ˋ" => '\u{300}',
        "´" | "ˊ" => '\u{301}',
        "˘" => '\u{306}',
        "˚" => '\u{30a}',
        "ˇ" => '\u{30c}',
        "→" => '\u{20d7}',
        _ => return None,
    })
}

/// `of` with `text` above its end.
fn raised(of: String, text: &str) -> String {
    marked(of, text, superscript, '^')
}

/// `of` with `text` below its end.
fn lowered(of: String, text: &str) -> String {
    marked(of, text, subscript, '_')
}

fn marked(of: String, text: &str, letter: fn(char) -> Option<char>, mark: char) -> String {
    let text = text.replace(' ', "");
    match letters(&text, letter) {
        Some(small) => of + &small,
        None if text.chars().count() == 1 => format!("{of}{mark}{text}"),
        None => format!("{of}{mark}({text})"),
    }
}

/// `c`, as Latin's fonts have it: a digit, a letter or a sign as wide as kanji, or a hyphen that no line ends at.
fn narrow(c: char) -> char {
    match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        '\u{2010}' | '\u{2011}' => '-',
        _ => c,
    }
}

/// `text` in the small letters that `letter` has, where it has all of them.
fn letters(text: &str, letter: fn(char) -> Option<char>) -> Option<String> {
    text.chars().map(letter).collect()
}

/// A text above the line (`letter` is [`superscript`]) or below it, out of a formula: in small letters; or marked as in a
/// formula, where it would be read as one with what it is after. None where it is no part of a formula.
pub(super) fn beside(text: &str, letter: fn(char) -> Option<char>, mark: char) -> Option<String> {
    let text: String = text.chars().map(narrow).collect();
    // Beside the numbers of notes.
    let as_it_is = |c: char| matches!(c, ' ' | ',' | '[' | ']').then_some(c);
    let small: Option<String> = text.chars().map(|c| letter(c).or_else(|| as_it_is(c))).collect();
    if small.is_some() {
        return small;
    }
    let is_sign = |c: char| matches!(c, '+' | '-' | '−' | '–' | '=' | '/' | '×' | '·' | '<' | '>' | '^' | '_');
    let is_greek = |c: char| matches!(c, 'Α'..='Ω' | 'α'..='ω' | 'ϕ' | 'ϵ');
    // Not words.
    let has_number = text.contains(|c: char| c.is_ascii_digit()) && !text.contains(' ');
    let is_formula = (text.chars())
        .all(|c| c.is_ascii_alphanumeric() || is_greek(c) || is_sign(c) || matches!(c, ' ' | ',' | '.' | '(' | ')'))
        && text.contains(|c: char| c.is_ascii_alphanumeric() || is_greek(c))
        && (text.contains(is_sign) || text.contains(is_greek) || has_number || text.chars().count() == 1);
    is_formula.then(|| marked(String::new(), &text, letter, mark))
}

pub(super) fn superscript(c: char) -> Option<char> {
    const LETTERS: [char; 26] = [
        'ᵃ', 'ᵇ', 'ᶜ', 'ᵈ', 'ᵉ', 'ᶠ', 'ᵍ', 'ʰ', 'ⁱ', 'ʲ', 'ᵏ', 'ˡ', 'ᵐ', 'ⁿ', 'ᵒ', 'ᵖ', 'q', 'ʳ', 'ˢ', 'ᵗ', 'ᵘ', 'ᵛ',
        'ʷ', 'ˣ', 'ʸ', 'ᶻ',
    ];
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4'..='9' => char::from_u32('⁴' as u32 + c as u32 - '4' as u32)?,
        'q' => return None,
        'a'..='z' => LETTERS[c as usize - 'a' as usize],
        '+' => '⁺',
        // Books have a dash for a minus, and between two notes.
        '-' | '−' | '–' => '⁻',
        '=' => '⁼',
        '(' => '⁽',
        ')' => '⁾',
        // These are above the line as they are.
        '*' | '∗' => '*',
        '′' | '″' | '°' => c,
        '∘' => '°',
        _ => return None,
    })
}

pub(super) fn subscript(c: char) -> Option<char> {
    Some(match c {
        '0'..='9' => char::from_u32('₀' as u32 + c as u32 - '0' as u32)?,
        'a' => 'ₐ',
        'e' => 'ₑ',
        'h' => 'ₕ',
        'i' => 'ᵢ',
        'j' => 'ⱼ',
        'k' => 'ₖ',
        'l' => 'ₗ',
        'm' => 'ₘ',
        'n' => 'ₙ',
        'o' => 'ₒ',
        'p' => 'ₚ',
        'r' => 'ᵣ',
        's' => 'ₛ',
        't' => 'ₜ',
        'u' => 'ᵤ',
        'v' => 'ᵥ',
        'x' => 'ₓ',
        '+' => '₊',
        '-' | '−' | '–' => '₋',
        '=' => '₌',
        '(' => '₍',
        ')' => '₎',
        _ => return None,
    })
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A number, or a text, as Excel in Japanese shows it by its cell's format: `yyyy"年"m"月"d"日"`, `0.0%`, `"¥"#,##0`,
//! `@"様"`. The colors a format asks for are not kept: where one alone tells a negative number (`0;[Red]0`), it has its
//! minus. A fraction (`# ?/?`) is shown as a number is without a format, and digits in another script (`[DBNum1]0`) as
//! those of any number.
//!
//! The Japanese here is what a cell shows, the same in every language of the screens, and not a text of theirs
//! (`locales/`): it is written by its code points, each named beside it, for `scripts/check-translations.ts` to tell the
//! two apart.

/// The code of the format a file names by its number alone, as Excel in Japanese shows it.
pub(super) fn built_in(id: u32) -> &'static str {
    match id {
        1 => "0",
        2 => "0.00",
        3 => "#,##0",
        4 => "#,##0.00",
        5 | 6 => "\"¥\"#,##0;\"¥\"\\-#,##0",
        7 | 8 => "\"¥\"#,##0.00;\"¥\"\\-#,##0.00",
        9 => "0%",
        10 => "0.00%",
        11 => "0.00E+00",
        14 => "yyyy/m/d",
        15 => "d-mmm-yy",
        16 => "d-mmm",
        17 => "mmm-yy",
        18 => "h:mm AM/PM",
        19 => "h:mm:ss AM/PM",
        20 => "h:mm",
        21 => "h:mm:ss",
        22 => "yyyy/m/d h:mm",
        27 | 36 | 50 | 57 => "[$-411]ge.m.d",
        // 年・月・日
        28 | 29 | 51 | 54 | 58 => "[$-411]ggge\"\u{5E74}\"m\"\u{6708}\"d\"\u{65E5}\"",
        30 => "m/d/yy",
        // 年・月・日
        31 => "yyyy\"\u{5E74}\"m\"\u{6708}\"d\"\u{65E5}\"",
        // 時・分
        32 => "h\"\u{6642}\"mm\"\u{5206}\"",
        // 時・分・秒
        33 => "h\"\u{6642}\"mm\"\u{5206}\"ss\"\u{79D2}\"",
        // 年・月
        34 | 52 | 55 => "yyyy\"\u{5E74}\"m\"\u{6708}\"",
        // 月・日
        35 | 53 | 56 => "m\"\u{6708}\"d\"\u{65E5}\"",
        37 | 38 => "#,##0;\\-#,##0",
        39 | 40 => "#,##0.00;\\-#,##0.00",
        41 => "#,##0;\\-#,##0;\"-\"",
        42 => "\"¥\"#,##0;\"¥\"\\-#,##0;\"¥\"\"-\"",
        43 => "#,##0.00;\\-#,##0.00;\"-\"",
        44 => "\"¥\"#,##0.00;\"¥\"\\-#,##0.00;\"¥\"\"-\"",
        45 => "mm:ss",
        46 => "[h]:mm:ss",
        47 => "mm:ss.0",
        48 => "##0.0E+0",
        _ => "General",
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Literal(String),
    /// `0`, `#` or `?`.
    Digit(char),
    Point,
    Comma,
    Percent,
    /// `E+` or `E-`, whose letter is shown as it is written.
    Exponent {
        letter: char,
        plus: bool,
    },
    General,
    /// `@`: the text of the cell.
    Text,
    Year(usize),
    Month(usize),
    Day(usize),
    /// `aaa` or `aaaa`: the day of the week in Japanese.
    Weekday(usize),
    /// `g` to `ggg`, and `e` or `ee`: the Japanese era, and the year of it.
    Era(usize),
    EraYear(usize),
    Hour(usize),
    Minute(usize),
    Second(usize),
    /// `.0` to `.000` after the seconds.
    SecondFraction(usize),
    /// `[h]`, `[m]` or `[s]`: all the hours, minutes or seconds there are.
    Elapsed(char, usize),
    /// `AM/PM`, or `A/P` (short), whose letters are shown as small as they are written.
    AmPm {
        short: bool,
        small: bool,
    },
}

/// One of the parts of a format, for the numbers it is for.
#[derive(Debug, Clone, Default)]
struct Section {
    /// `[>=100]`.
    condition: Option<(Compare, f64)>,
    /// `?/?` or `?/8`.
    fraction: bool,
    /// `[Red]`.
    colored: bool,
    /// `[$-411]`: a date is written as in Japanese, whatever the language of Excel is.
    japanese: bool,
    /// `[$-ja-JP-x-gannen]`: the first year of an era is written 元年, and not 1年.
    gannen: bool,
    tokens: Vec<Token>,
}

impl Section {
    /// Whether nothing but its color tells its numbers, which are negative, from those of `positive`.
    fn says_by_color(&self, positive: &Section) -> bool {
        let literals = |section: &Section| -> String {
            let literals = section.tokens.iter().filter_map(|token| match token {
                Token::Literal(text) => Some(text.as_str()),
                _ => None,
            });
            literals.collect()
        };
        let of_positive = literals(positive);
        let mut own = literals(self);
        own.retain(|c| !c.is_whitespace() && !of_positive.contains(c));
        self.colored && own.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Compare {
    Less,
    AtMost,
    Greater,
    AtLeast,
    Equal,
    Not,
}

impl Compare {
    fn holds(self, value: f64, with: f64) -> bool {
        match self {
            Compare::Less => value < with,
            Compare::AtMost => value <= with,
            Compare::Greater => value > with,
            Compare::AtLeast => value >= with,
            Compare::Equal => value == with,
            Compare::Not => value != with,
        }
    }
}

/// How the number or the text of a cell is shown.
#[derive(Debug, Clone)]
pub(super) struct NumberFormat {
    /// For the numbers: at least one.
    sections: Vec<Section>,
    /// For a text, which is shown as it is without.
    text: Option<Vec<Token>>,
}

impl NumberFormat {
    pub(super) fn new(code: &str) -> Self {
        // The long date and the time as the system shows them.
        let code = if code.contains("[$-F800]") {
            built_in(31)
        } else if code.contains("[$-F400]") {
            built_in(21)
        } else if code.is_empty() {
            "General"
        } else {
            code
        };
        let mut sections = sections(code);
        // The fourth is for texts, or else the last, where it has `@`.
        let has_text = |section: &Section| section.tokens.contains(&Token::Text);
        let text = if sections.len() > 3 {
            Some(sections.swap_remove(3).tokens)
        } else {
            sections
                .pop_if(|section| has_text(section))
                .map(|section| section.tokens)
        };
        sections.truncate(3);
        sections.retain(|section| !has_text(section));
        // A number that no section is for is shown as without a format, as one in a cell for texts is.
        if sections.len() < 3 && sections.iter().all(|section| section.condition.is_some()) {
            sections.push(Section {
                condition: Some((Compare::AtLeast, f64::NEG_INFINITY)),
                tokens: vec![Token::General],
                ..Section::default()
            });
        }
        Self { sections, text }
    }

    /// `text` as the cell shows it.
    pub(super) fn show_text(&self, text: &str) -> String {
        let Some(tokens) = &self.text else {
            return text.to_owned();
        };
        let written = |tokens: &[Token]| -> String {
            let written = tokens.iter().map(|token| match token {
                Token::Literal(more) => more.as_str(),
                Token::Text | Token::General => text,
                _ => "",
            });
            written.collect()
        };
        let is_text = |token: &Token| matches!(token, Token::Text | Token::General);
        let first = tokens.iter().position(is_text).unwrap_or(tokens.len());
        let end = tokens.iter().rposition(is_text).map_or(first, |last| last + 1);
        // Without what Excel leaves around it, but with the spaces the text has itself.
        written(&tokens[..first]).trim_start().to_owned()
            + &written(&tokens[first..end])
            + written(&tokens[end..]).trim_end()
    }

    /// `value` as the cell shows it. `from_1904`: the days of the file's dates are counted from 1904, and not 1900.
    pub(super) fn show(&self, value: f64, from_1904: bool) -> String {
        let (section, signed) = self.section(value);
        let shown = if section.tokens.iter().any(is_date) {
            show_date(section, value, from_1904, signed)
        } else {
            show_number(section, value, signed)
        };
        // What Excel leaves around a number to line it up with the others of its column.
        shown.trim().to_owned()
    }

    /// The section for `value`, and whether a minus is put before a negative number: one of a section of its own has
    /// what that section says, unless this is a color alone.
    fn section(&self, value: f64) -> (&Section, bool) {
        let sections = &self.sections;
        if sections.iter().take(2).any(|section| section.condition.is_some()) {
            let place = |value: f64| {
                let holds = |(at, section): (usize, &Section)| match (at, section.condition) {
                    (0 | 1, Some((compare, with))) => compare.holds(value, with),
                    (0, None) => value > 0.,
                    // Of three, the second is for the negative numbers.
                    (1, None) => sections.len() == 2 || value < 0.,
                    // The third has what the first two leave, whatever condition it says.
                    _ => true,
                };
                sections.iter().enumerate().position(holds).unwrap_or(0)
            };
            let at = place(value);
            let section = &sections[at];
            let negatives = match section.condition {
                Some((Compare::Less, with)) => with <= 0.,
                Some((Compare::AtMost | Compare::Equal, with)) => with < 0.,
                Some(_) => false,
                // What the first leaves to the second: `[>=0]#,##0;▲#,##0`.
                None => {
                    let first = sections[0].condition;
                    let of_two = matches!(first, Some((Compare::Greater | Compare::AtLeast, 0.)));
                    at == 1 && (sections.len() > 2 || of_two)
                }
            };
            return (section, !negatives || section.says_by_color(&sections[place(-value)]));
        }
        match sections.len() {
            2.. if value < 0. => (&sections[1], sections[1].says_by_color(&sections[0])),
            3.. if value == 0. => (&sections[2], false),
            _ => (&sections[0], true),
        }
    }
}

fn is_date(token: &Token) -> bool {
    !matches!(
        token,
        Token::Literal(_)
            | Token::Digit(_)
            | Token::Point
            | Token::Comma
            | Token::Percent
            | Token::Exponent { .. }
            | Token::General
            | Token::Text
    )
}

/// The parts of `code`, which `;` parts: at least one.
fn sections(code: &str) -> Vec<Section> {
    let mut sections = vec![Section::default()];
    let mut left = code;
    while let Some(c) = left.chars().next() {
        let section = sections.last_mut().expect("it starts with one");
        let (token, rest) = match c {
            ';' => {
                sections.push(Section::default());
                left = &left[1..];
                continue;
            }
            '[' => {
                let (inside, rest) = left[1..].split_once(']').unwrap_or((&left[1..], ""));
                (bracket(inside, section), rest)
            }
            _ => {
                section.fraction |= c == '/' && section.tokens.last().is_some_and(is_digit);
                token(left, &section.tokens)
            }
        };
        left = rest;
        match (token, section.tokens.last_mut()) {
            (Some(Token::Literal(more)), Some(Token::Literal(text))) => text.push_str(&more),
            (Some(token), _) => section.tokens.push(token),
            (None, _) => {}
        }
    }
    for section in &mut sections {
        minutes(&mut section.tokens);
    }
    sections
}

/// What is in brackets: `$¥-411`, a currency's sign before the language; `h`, all the hours; `>=100`, a condition of
/// the section; `Red`, its color. The rest (`DBNum1`) changes nothing here.
fn bracket(inside: &str, section: &mut Section) -> Option<Token> {
    if let Some(currency) = inside.strip_prefix('$') {
        let (sign, language) = currency.split_once('-').unwrap_or((currency, ""));
        // Its number has the calendar and the digits before the language.
        section.japanese |= language.starts_with("ja")
            || u32::from_str_radix(language, 16).is_ok_and(|language| language & 0xffff == 0x411);
        section.gannen |= language.contains("gannen");
        return (!sign.is_empty()).then(|| literal(sign));
    }
    let first = inside.chars().next()?.to_ascii_lowercase();
    if matches!(first, 'h' | 'm' | 's') && inside.chars().all(|c| c.eq_ignore_ascii_case(&first)) {
        return Some(Token::Elapsed(first, inside.len()));
    }
    for (sign, compare) in [
        ("<=", Compare::AtMost),
        (">=", Compare::AtLeast),
        ("<>", Compare::Not),
        ("<", Compare::Less),
        (">", Compare::Greater),
        ("=", Compare::Equal),
    ] {
        if let Some(with) = inside.strip_prefix(sign) {
            section.condition = with.trim().parse().ok().map(|with| (compare, with));
            return None;
        }
    }
    let color = inside.to_ascii_lowercase();
    section.colored |= color.starts_with("color")
        || ["black", "blue", "cyan", "green", "magenta", "red", "white", "yellow"].contains(&color.as_str());
    None
}

/// `text` as it is, but for a `\`, which is how Excel in Japanese writes the sign of the yen: its fonts draw it as one.
fn literal(text: &str) -> Token {
    Token::Literal(text.replace('\\', "¥"))
}

/// The token `left` starts with, after those `before` it, and what is left after it.
fn token<'a>(left: &'a str, before: &[Token]) -> (Option<Token>, &'a str) {
    let c = left.chars().next().unwrap_or_default();
    let after = &left[c.len_utf8()..];
    let literal = |text: &str| Some(literal(text));
    // The character after `c`, and what is left after both.
    let next = || {
        let end = after.chars().next().map_or(0, char::len_utf8);
        after.split_at(end)
    };
    let starts = |word: &str| left.get(..word.len()).is_some_and(|s| s.eq_ignore_ascii_case(word));
    let run = left.chars().take_while(|other| other.eq_ignore_ascii_case(&c)).count();
    let word = |token: Token| (Some(token), &left[run..]);
    match c {
        '"' => {
            let (text, rest) = after.split_once('"').unwrap_or((after, ""));
            (literal(text), rest)
        }
        '\\' => {
            let (text, rest) = next();
            (literal(text), rest)
        }
        // As wide as the next character, and that character as often as the cell has room for.
        '_' => (literal(" "), next().1),
        '*' => (None, next().1),
        _ if starts("General") => (Some(Token::General), &left[7..]),
        _ if starts("AM/PM") => (
            Some(Token::AmPm {
                short: false,
                small: false,
            }),
            &left[5..],
        ),
        _ if starts("A/P") => (
            Some(Token::AmPm {
                short: true,
                small: c == 'a',
            }),
            &left[3..],
        ),
        '0' | '#' | '?' => (Some(Token::Digit(c)), after),
        '.' => {
            let zeros = after.chars().take_while(|&c| c == '0').count();
            let seconds = matches!(before.last(), Some(Token::Second(_) | Token::Elapsed('s', _)));
            if seconds && zeros > 0 {
                (Some(Token::SecondFraction(zeros)), &after[zeros..])
            } else {
                (Some(Token::Point), after)
            }
        }
        ',' => (Some(Token::Comma), after),
        '%' => (Some(Token::Percent), after),
        '@' => (Some(Token::Text), after),
        'E' | 'e' if after.starts_with(['+', '-']) => (
            Some(Token::Exponent {
                letter: c,
                plus: after.starts_with('+'),
            }),
            &after[1..],
        ),
        'y' | 'Y' => word(Token::Year(run)),
        'm' | 'M' => word(Token::Month(run)),
        'd' | 'D' => word(Token::Day(run)),
        'h' | 'H' => word(Token::Hour(run)),
        's' | 'S' => word(Token::Second(run)),
        'g' | 'G' => word(Token::Era(run)),
        'e' | 'E' => word(Token::EraYear(run)),
        'a' | 'A' if run >= 3 => word(Token::Weekday(run)),
        _ => (literal(&left[..c.len_utf8()]), after),
    }
}

/// `m` is the minutes after the hours or before the seconds, and the month elsewhere.
fn minutes(tokens: &mut [Token]) {
    let times: Vec<usize> = (0..tokens.len()).filter(|&i| is_date(&tokens[i])).collect();
    for (at, &i) in times.iter().enumerate() {
        let Token::Month(run @ 1..=2) = tokens[i] else {
            continue;
        };
        let before = at.checked_sub(1).map(|before| &tokens[times[before]]);
        let after = times.get(at + 1).map(|&after| &tokens[after]);
        if matches!(before, Some(Token::Hour(_) | Token::Elapsed('h', _)))
            || matches!(after, Some(Token::Second(_) | Token::Elapsed('s', _)))
        {
            tokens[i] = Token::Minute(run);
        }
    }
}

/// A number's 15 digits, all that Excel keeps of it, as an integer; and where its point is: after the first digit, that
/// many digits on.
fn digits(value: f64) -> (u64, i32) {
    let written = format!("{:.14e}", value.abs());
    let (digits, exponent) = written.split_once('e').unwrap_or(("0", "0"));
    let digits = digits.chars().filter(char::is_ascii_digit).collect::<String>();
    (digits.parse().unwrap_or(0), exponent.parse().unwrap_or(0))
}

/// `value` without its sign, rounded to `decimals` of them as Excel rounds, half of one up: its digits before the
/// point, none for 0, and after it.
fn rounded(value: f64, decimals: usize) -> (String, String) {
    let (digits, exponent) = digits(value);
    let kept = exponent + 1 + decimals as i32;
    let mut all = match kept {
        ..0 => String::new(),
        0..15 => {
            let unit = 10u64.pow((15 - kept) as u32);
            ((digits + unit / 2) / unit).to_string()
        }
        15.. => format!("{digits}{}", "0".repeat((kept - 15) as usize)),
    };
    if all.len() < decimals {
        all.insert_str(0, &"0".repeat(decimals - all.len()));
    }
    let after = all.split_off(all.len() - decimals);
    (all.trim_start_matches('0').to_owned(), after)
}

/// A number as Excel shows one without a format, in 11 characters at most with the point: 0.000012345, but 1.23456E-05.
/// But all the digits of a whole one, which it would write as 1.23457E+11.
fn general(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let (digits, exponent) = digits(value);
    if digits == 0 {
        return "0".into();
    }
    let sign = if value < 0. { "-" } else { "" };
    let decimal = |value: f64, decimals: usize| {
        let (before, after) = rounded(value, decimals);
        let before = if before.is_empty() { "0" } else { &before };
        match after.trim_end_matches('0') {
            "" => before.to_owned(),
            after => format!("{before}.{after}"),
        }
    };
    // Whether nine digits after the point are all of it.
    let is_short = (-9..-4).contains(&exponent) && digits.is_multiple_of(10u64.pow((5 - exponent) as u32));
    if is_short || (-4..15).contains(&exponent) {
        return format!("{sign}{}", decimal(value, (9 - exponent.max(0)).max(0) as usize));
    }
    let written = format!("{:.5e}", value.abs());
    let (mantissa, exponent) = written.split_once('e').unwrap_or((&written, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    format!(
        "{sign}{}E{}{:02}",
        decimal(mantissa.parse().unwrap_or(0.), 5),
        if exponent < 0 { '-' } else { '+' },
        exponent.abs()
    )
}

fn is_digit(token: &Token) -> bool {
    matches!(token, Token::Digit(_))
}

fn show_number(section: &Section, value: f64, signed: bool) -> String {
    if section.fraction {
        return general(value);
    }
    let tokens = &section.tokens[..];
    let minus = if signed && value < 0. { "-" } else { "" };
    let literals = |tokens: &[Token], number: &str| -> String {
        let shown = tokens.iter().map(|token| match token {
            Token::Literal(text) => text.as_str(),
            Token::General => number,
            Token::Percent => "%",
            _ => "",
        });
        shown.collect()
    };
    let Some(first) = tokens.iter().position(is_digit) else {
        // Only texts, or 「General」 among them.
        return if tokens.contains(&Token::General) {
            format!("{minus}{}", literals(tokens, &general(value.abs())))
        } else {
            literals(tokens, "")
        };
    };

    let exponent = tokens.iter().position(|token| matches!(token, Token::Exponent { .. }));
    let end = exponent.unwrap_or(tokens.len());
    let point = tokens[..end].iter().position(|token| *token == Token::Point);
    let whole = &tokens[..point.unwrap_or(end)];
    let part = point.map_or(&[][..], |point| &tokens[point + 1..end]);
    let last_whole = whole.iter().rposition(is_digit).unwrap_or(0);
    // A comma between the digits groups them by three; one after them all, before or after the point, divides by a
    // thousand.
    let grouped = whole.iter().take(last_whole).skip(first).any(|t| *t == Token::Comma);
    let after_digits = |tokens: &[Token]| {
        let after = tokens.iter().rev().take_while(|token| !is_digit(token));
        after.filter(|token| **token == Token::Comma).count()
    };
    let thousands = after_digits(whole) + after_digits(part);
    let percents = tokens.iter().filter(|token| **token == Token::Percent).count();
    let mut value = value.abs() * 100f64.powi(percents as i32) / 1000f64.powi(thousands as i32);
    let decimals = part.iter().filter(|token| is_digit(token)).count();

    let mut power = 0;
    if exponent.is_some() && value > 0. {
        let step = whole.iter().filter(|token| is_digit(token)).count().max(1) as i32;
        power = digits(value).1.div_euclid(step) * step;
        value /= 10f64.powi(power);
        // 9.99 rounds to 10.0, which is 1.0 of the next power.
        if rounded(value, decimals).0.len() as i32 > step {
            power += step;
            value /= 10f64.powi(step);
        }
    }
    let (before, after) = rounded(value, decimals);
    let zero = before.is_empty() && after.bytes().all(|b| b == b'0');

    let mut shown = if whole.iter().any(is_digit) {
        whole_part(whole, &before, grouped)
    } else {
        literals(whole, "") + &before
    };
    if point.is_some() {
        shown.push('.');
        shown.push_str(&fraction_part(part, &after));
    }
    if let Some(at) = exponent
        && let Token::Exponent { letter, plus } = tokens[at]
    {
        shown.push(letter);
        if power < 0 {
            shown.push('-');
        } else if plus {
            shown.push('+');
        }
        shown.push_str(&whole_part(&tokens[at + 1..], &power.abs().to_string(), false));
    }
    if zero { shown } else { format!("{minus}{shown}") }
}

/// The digits `number` in the places `tokens` has for them, from the last. The first place has all that are left, and
/// one without a digit has what it asks for: 0, a space or nothing.
fn whole_part(tokens: &[Token], number: &str, grouped: bool) -> String {
    let mut digits = number.bytes().rev().map(char::from).peekable();
    let first = tokens.iter().position(is_digit);
    let mut placed = 0;
    // From the last character to the first.
    let mut shown = String::new();
    for (i, token) in tokens.iter().enumerate().rev() {
        match token {
            Token::Literal(text) => shown.extend(text.chars().rev()),
            Token::Percent => shown.push('%'),
            Token::Digit(place) => loop {
                let digit = digits.next().or((*place == '0').then_some('0'));
                match digit {
                    Some(digit) => {
                        if grouped && placed > 0 && placed % 3 == 0 {
                            shown.push(',');
                        }
                        shown.push(digit);
                        placed += 1;
                    }
                    None if *place == '?' => shown.push(' '),
                    None => {}
                }
                if Some(i) != first || digits.peek().is_none() {
                    break;
                }
            },
            _ => {}
        }
    }
    shown.chars().rev().collect()
}

/// The digits `number` after the point, in the places `tokens` has for them, without the zeros at the end a `#` or a
/// `?` has the place of.
fn fraction_part(tokens: &[Token], number: &str) -> String {
    let places = tokens.iter().filter_map(|token| match token {
        Token::Digit(place) => Some(*place),
        _ => None,
    });
    let kept = (places.zip(number.chars()).enumerate())
        .filter(|(_, (place, digit))| *place == '0' || *digit != '0')
        .last()
        .map_or(0, |(i, _)| i + 1);
    let mut digits = number.chars().enumerate();
    let mut shown = String::new();
    for token in tokens {
        match token {
            Token::Literal(text) => shown.push_str(text),
            Token::Percent => shown.push('%'),
            Token::Digit(place) => match digits.next() {
                Some((i, digit)) if i < kept => shown.push(digit),
                _ if *place == '?' => shown.push(' '),
                _ => {}
            },
            _ => {}
        }
    }
    shown
}

/// A day, and the time of it.
struct Moment {
    year: i64,
    month: usize,
    day: i64,
    /// From Sunday.
    weekday: usize,
    /// The days since the first there is, whose hours `[h]` counts too.
    days: i64,
    milliseconds: i64,
}

const DAY: i64 = 24 * 60 * 60 * 1000;

/// The moment `value` days after the file's first day, rounded to `step` milliseconds. None for one Excel has not.
fn moment(value: f64, from_1904: bool, step: i64) -> Option<Moment> {
    // The day after 9999-12-31, which is the last: its end is not rounded to one that is not there.
    let end = if from_1904 { 2_957_004 } else { 2_958_466 };
    if !(0. ..end as f64).contains(&value) {
        return None;
    }
    let time = ((value * DAY as f64 / step as f64).round() as i64).min(end * DAY / step - 1) * step;
    let (days, milliseconds) = (time / DAY, time % DAY);
    // From here on, as counted from 1900.
    let serial = if from_1904 { days + 1462 } else { days };
    let (year, month, day) = match serial {
        // Excel has a day 0, and a February 29 in 1900, which had none.
        0 => (1900, 1, 0),
        60 => (1900, 2, 29),
        1..60 => civil(serial - 25568),
        _ => civil(serial - 25569),
    };
    Some(Moment {
        year,
        month,
        day,
        weekday: (serial + 6).rem_euclid(7) as usize,
        days,
        milliseconds,
    })
}

/// The date `days` after 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, usize, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month as usize, day)
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
// 日・月・火・水・木・金・土
const WEEKDAYS_IN_JAPANESE: [&str; 7] = [
    "\u{65E5}", "\u{6708}", "\u{706B}", "\u{6C34}", "\u{6728}", "\u{91D1}", "\u{571F}",
];
/// The Japanese eras there are dates of, the last first: the year, the month and the day each began, and its names.
const ERAS: [(i64, usize, i64, [&str; 3]); 5] = [
    // 令・令和
    (2019, 5, 1, ["R", "\u{4EE4}", "\u{4EE4}\u{548C}"]),
    // 平・平成
    (1989, 1, 8, ["H", "\u{5E73}", "\u{5E73}\u{6210}"]),
    // 昭・昭和
    (1926, 12, 25, ["S", "\u{662D}", "\u{662D}\u{548C}"]),
    // 大・大正
    (1912, 7, 30, ["T", "\u{5927}", "\u{5927}\u{6B63}"]),
    // 明・明治
    (1868, 1, 25, ["M", "\u{660E}", "\u{660E}\u{6CBB}"]),
];

/// The number of the day and the time `iso`, `2026-12-22T13:05:09`, or of one of them, counted from 1900 as Excel does.
pub(super) fn serial(iso: &str, from_1904: bool) -> Option<f64> {
    let (date, time) = match iso.split_once(['T', ' ']) {
        Some((date, time)) => (Some(date), Some(time)),
        None if iso.contains(':') => (None, Some(iso)),
        None => (Some(iso), None),
    };
    let numbers = |text: &str, sign: char| -> Option<[f64; 3]> {
        let mut numbers = text.split(sign).map(|number| number.parse().ok());
        let first = [numbers.next()??, numbers.next()??, numbers.next().unwrap_or(Some(0.))?];
        numbers.next().is_none().then_some(first)
    };
    let time = match time {
        Some(time) => {
            // Without the time zone, whose time it is.
            let time = time.split(['Z', '+', '-']).next()?;
            let [hours, minutes, seconds] = numbers(time, ':')?;
            (hours * 3600. + minutes * 60. + seconds) / 86400.
        }
        None => 0.,
    };
    let Some(date) = date else {
        return Some(time);
    };
    let [year, month, day] = numbers(date, '-')?;
    if !(1900. ..=9999.).contains(&year) || !(1. ..=12.).contains(&month) || !(1. ..=31.).contains(&day) {
        return None;
    }
    let days = days(year as i64, month as i64, day as i64) + 25569;
    // Excel has a February 29 in 1900, which had none.
    let days = if days > 60 { days } else { days - 1 };
    Some(days as f64 - if from_1904 { 1462. } else { 0. } + time)
}

/// The days from 1970-01-01 to a date: [`civil`] the other way round.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    year.div_euclid(400) * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

fn show_date(section: &Section, value: f64, from_1904: bool, signed: bool) -> String {
    let tokens = &section.tokens[..];
    let fraction = tokens.iter().find_map(|token| match token {
        Token::SecondFraction(run) => Some(*run),
        _ => None,
    });
    let step = 10i64.pow(3 - fraction.unwrap_or(0).min(3) as u32);
    // Where the days are counted from 1904, what is before the first has a minus. Excel shows none of it from 1900.
    let before = from_1904 && value < 0.;
    let after = if before { -value } else { value };
    let Some(at) = moment(after, from_1904, step) else {
        return general(value);
    };
    let minus = if before && signed && (at.days, at.milliseconds) != (0, 0) {
        "-"
    } else {
        ""
    };
    let half = tokens.iter().any(|token| matches!(token, Token::AmPm { .. }));
    let seconds = at.milliseconds / 1000;
    let hour = seconds / 3600;
    let all_seconds = at.days * 24 * 60 * 60 + seconds;
    let (first_year, .., era) = ERAS
        .iter()
        .find(|(year, month, day, _)| (at.year, at.month, at.day) >= (*year, *month, *day))
        .unwrap_or(&ERAS[ERAS.len() - 1]);
    let short = |name: &str| name[..3].to_owned();
    let padded = |number: i64, run: usize| {
        if run >= 2 {
            format!("{number:02}")
        } else {
            number.to_string()
        }
    };
    let weekday = |run: usize| {
        let name = WEEKDAYS_IN_JAPANESE[at.weekday];
        if run == 3 {
            name.to_owned()
        } else {
            // 曜日
            format!("{name}\u{66DC}\u{65E5}")
        }
    };
    let shown = tokens.iter().map(|token| match token {
        Token::Literal(text) => text.clone(),
        Token::Point => ".".into(),
        Token::Comma => ",".into(),
        Token::Percent => "%".into(),
        Token::Year(1..=2) => format!("{:02}", at.year % 100),
        Token::Year(_) => at.year.to_string(),
        Token::Month(3) => short(MONTHS[at.month - 1]),
        Token::Month(4) => MONTHS[at.month - 1].into(),
        Token::Month(5..) => MONTHS[at.month - 1][..1].into(),
        Token::Month(run) => padded(at.month as i64, *run),
        Token::Day(run @ 3..) if section.japanese => weekday(*run),
        Token::Day(3) => short(WEEKDAYS[at.weekday]),
        Token::Day(4..) => WEEKDAYS[at.weekday].into(),
        Token::Day(run) => padded(at.day, *run),
        Token::Weekday(run) => weekday(*run),
        Token::Era(run) => era[(*run).min(3) - 1].into(),
        // 元
        Token::EraYear(_) if section.gannen && at.year == *first_year => "\u{5143}".into(),
        Token::EraYear(run) => padded(at.year - first_year + 1, *run),
        Token::Hour(run) if half => padded((hour + 11) % 12 + 1, *run),
        Token::Hour(run) => padded(hour, *run),
        Token::Minute(run) => padded(seconds / 60 % 60, *run),
        Token::Second(run) => padded(seconds % 60, *run),
        Token::SecondFraction(run) => {
            let fraction = format!("{:03}{}", at.milliseconds % 1000, "0".repeat(run.saturating_sub(3)));
            format!(".{}", &fraction[..*run])
        }
        Token::Elapsed('h', run) => padded(all_seconds / 3600, *run),
        Token::Elapsed('m', run) => padded(all_seconds / 60, *run),
        Token::Elapsed(_, run) => padded(all_seconds, *run),
        Token::AmPm { short: false, .. } if section.japanese => {
            // 午前・午後
            // 午前・午後
            let name = if hour < 12 {
                "\u{5348}\u{524D}"
            } else {
                "\u{5348}\u{5F8C}"
            };
            name.into()
        }
        Token::AmPm { short, small } => {
            let name = match (hour < 12, *small) {
                (true, false) => "AM",
                (false, false) => "PM",
                (true, true) => "am",
                (false, true) => "pm",
            };
            name[..if *short { 1 } else { 2 }].into()
        }
        Token::Digit(_) | Token::Exponent { .. } | Token::General | Token::Text => String::new(),
    });
    minus.to_owned() + &shown.collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn shows(code: &str, values: &[(f64, &str)]) {
        let format = NumberFormat::new(code);
        for (value, shown) in values {
            assert_eq!(format.show(*value, false), *shown, "{value} by {code}");
        }
    }

    /// 2026-12-22 13:05:09.
    const NOW: f64 = 46378. + (13. * 3600. + 5. * 60. + 9.) / 86400.;

    #[test]
    fn a_date_is_shown_as_its_format_writes_it() {
        shows(
            "yyyy/m/d",
            &[
                (NOW, "2026/12/22"),
                (1., "1900/1/1"),
                (60., "1900/2/29"),
                (61., "1900/3/1"),
            ],
        );
        shows(
            "yyyy-mm-dd h:mm:ss",
            &[(NOW, "2026-12-22 13:05:09"), (46023., "2026-01-01 0:00:00")],
        );
        shows("yyyy\"年\"m\"月\"d\"日\"\\(aaa\\)", &[(NOW, "2026年12月22日(火)")]);
        shows(
            "[$-411]ggge\"年\"m\"月\"d\"日\";@",
            &[
                (NOW, "令和8年12月22日"),
                (43585., "平成31年4月30日"),
                (43586., "令和1年5月1日"),
            ],
        );
        shows("[$-411]ge.m.d", &[(NOW, "R8.12.22")]);
        shows(
            "[$-ja-JP-x-gannen]ggge\"年\"m\"月\"d\"日\";@",
            &[
                (43600., "令和元年5月15日"),
                (43585., "平成31年4月30日"),
                (NOW, "令和8年12月22日"),
            ],
        );
        // 23:59:59.997, the last moment of a day in many databases, is of the next day, whether its time is shown or not;
        // and so is a midnight that hours were added up to. But there is none after the last.
        shows(
            "yyyy/m/d",
            &[
                (46022.99999996528, "2026/1/1"),
                (45000.99999999994, "2023/3/16"),
                (45000.999994213, "2023/3/16"),
                (45000.9999942129, "2023/3/15"),
                (2958465.99999996, "9999/12/31"),
            ],
        );
        shows(
            "yyyy/m/d h:mm:ss",
            &[
                (46022.99999996528, "2026/1/1 0:00:00"),
                (2958465.99999996, "9999/12/31 23:59:59"),
            ],
        );
        shows("d-mmm-yy", &[(NOW, "22-Dec-26")]);
        shows("dddd, mmmm dd, yyyy", &[(NOW, "Tuesday, December 22, 2026")]);
        shows("[$-F800]dddd\\,\\ mmmm\\ dd\\,\\ yyyy", &[(NOW, "2026年12月22日")]);
        shows("aaaa", &[(NOW, "火曜日")]);
        // The month and the minutes are both `m`.
        shows("m/d h:mm", &[(NOW, "12/22 13:05")]);
        shows("mm:ss", &[(NOW, "05:09")]);
        shows("h:mm AM/PM", &[(NOW, "1:05 PM"), (0.5, "12:00 PM"), (0., "12:00 AM")]);
        shows("[$-411]AM/PM h:mm;@", &[(NOW, "午後 1:05"), (0.25, "午前 6:00")]);
        shows("[$-ja-JP]dddd", &[(NOW, "火曜日")]);
        shows("[$-409]h:mm AM/PM", &[(NOW, "1:05 PM")]);
        shows("h:mm A/P", &[(NOW, "1:05 P")]);
        shows("h:mm a/p", &[(NOW, "1:05 p"), (0.25, "6:00 a")]);
        shows("[h]:mm:ss", &[(1.5, "36:00:00"), (0.25, "6:00:00")]);
        shows("[mm]:ss.0", &[(0.0625 + 0.25 / 86400., "90:00.3")]);
        // 13:00, whose part of a day is a little less than it.
        shows("h:mm:ss", &[(45943.541666666664, "13:00:00")]);
        // No date of Excel's.
        shows("yyyy/m/d", &[(-1., "-1"), (3e6, "3000000")]);
        for (value, shown) in [
            (44916., "2026/12/22"),
            (2957003.99999996, "9999/12/31"),
            (2957004., "2957004"),
        ] {
            assert_eq!(NumberFormat::new("yyyy/m/d").show(value, true), shown);
        }
        // Files count from 1904 for their times to go below 0.
        for code in ["h:mm", "[h]:mm", "[h]:mm;-[h]:mm", "[h]:mm;[Red][h]:mm"] {
            assert_eq!(NumberFormat::new(code).show(-0.5 / 24., true), "-0:30", "{code}");
        }
        assert_eq!(NumberFormat::new("h:mm").show(0., true), "0:00");
    }

    #[test]
    fn a_percentage_and_money_are_shown_as_their_formats_write_them() {
        shows("0%", &[(0.125, "13%"), (1., "100%"), (-0.05, "-5%")]);
        shows("0.0%", &[(0.1234, "12.3%"), (0., "0.0%")]);
        shows(
            "\"¥\"#,##0;[Red]\"¥\"\\-#,##0",
            &[(1234567.5, "¥1,234,568"), (-980., "¥-980"), (0., "¥0")],
        );
        shows("[$¥-411]#,##0", &[(1234567., "¥1,234,567"), (-980., "-¥980")]);
        shows("[$€-2]\\ #,##0.00", &[(1234.5, "€ 1,234.50")]);
        shows(
            "_(\"$\"* #,##0.00_);_(\"$\"* \\(#,##0.00\\);_(\"$\"* \"-\"??_);_(@_)",
            &[(1234.5, "$1,234.50"), (-1234.5, "$(1,234.50)"), (0., "$-")],
        );
        shows("#,##0\"円\"", &[(1980., "1,980円")]);
        // Excel in Japanese writes its sign of the yen as this one, which its fonts draw as that.
        shows("\"\\\"#,##0;\"\\\"\\-#,##0", &[(1980., "¥1,980"), (-1980., "¥-1,980")]);
        shows("\\\\#,##0", &[(1980., "¥1,980")]);
        shows("[$\\-411]#,##0", &[(1980., "¥1,980")]);
    }

    #[test]
    fn the_formats_a_file_names_by_number_are_those_of_excel_in_japanese() {
        for (id, shown) in [
            (14, "2026/12/22"),
            (27, "R8.12.22"),
            (28, "令和8年12月22日"),
            (29, "令和8年12月22日"),
            (31, "2026年12月22日"),
            (33, "13時05分09秒"),
            (36, "R8.12.22"),
            (54, "令和8年12月22日"),
            (55, "2026年12月"),
            (57, "R8.12.22"),
            (58, "令和8年12月22日"),
        ] {
            assert_eq!(NumberFormat::new(built_in(id)).show(NOW, false), shown, "{id}");
        }
    }

    #[test]
    fn a_text_is_shown_as_its_format_writes_it() {
        for (code, text, shown) in [
            ("@\"様\"", "田中", "田中様"),
            ("General;General;General;\"→ \"@", "田中", "→ 田中"),
            ("0;-0;0;@\" 御中\"", "田中商店", "田中商店 御中"),
            // What is left around a text is not kept, and the spaces it has itself are.
            ("#,##0_);(#,##0);\"-\"_);_(@_)", "  内訳 ", "  内訳 "),
            (";;;", "見えない", ""),
            (";;", "見える", "見える"),
            ("yyyy/m/d", "未定", "未定"),
            ("General", "田中", "田中"),
            ("@", "0012", "0012"),
        ] {
            assert_eq!(NumberFormat::new(code).show_text(text), shown, "{code}");
        }
        // A number in a cell for texts.
        shows("@\"様\"", &[(5., "5"), (-12.5, "-12.5")]);
        shows(";;;", &[(5., ""), (-5., ""), (0., "")]);
    }

    #[test]
    fn a_date_written_in_words_is_the_number_excel_keeps() {
        for (iso, number) in [
            ("2026-12-22T13:05:09", NOW),
            ("2026-12-22", 46378.),
            ("2026-12-22T13:05:09.000Z", NOW),
            ("2026-12-22T13:05:09+09:00", NOW),
            ("2026-12-22T13:05:09-05:00", NOW),
            ("1900-03-01", 61.),
            ("1900-02-28", 59.),
            ("1900-01-01", 1.),
            ("2000-02-29", 36585.),
            ("18:00:00", 0.75),
        ] {
            let read = serial(iso, false).unwrap_or(f64::NAN);
            assert!((read - number).abs() < 1e-6, "{iso}: {read}");
        }
        assert_eq!(serial("2026-12-22", true), Some(44916.));
        for iso in ["", "T", "12月22日", "2026-13-01", "2026-12-22-1", "1:2:3:4", "-1-1-1"] {
            assert_eq!(serial(iso, false), None, "{iso}");
        }
    }

    /// Every day from 1900 to 2103, counted one by one: Excel has a 29 February in 1900, 2100 has none.
    #[test]
    fn every_day_is_the_date_excel_counts_it_as() {
        let format = NumberFormat::new("yyyy-mm-dd ddd");
        let mut day = 0;
        for year in 1900..2104 {
            let february = if year % 4 == 0 && year != 2100 { 29 } else { 28 };
            for (month, days) in (1..).zip([31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
                for date in 1..=days {
                    day += 1;
                    let iso = format!("{year}-{month:02}-{date:02}");
                    let weekday = &WEEKDAYS[(day as usize + 6) % 7][..3];
                    assert_eq!(format.show(f64::from(day), false), format!("{iso} {weekday}"));
                    if day != 60 {
                        assert_eq!(serial(&iso, false), Some(f64::from(day)), "{iso}");
                    }
                }
            }
        }
        assert_eq!(day, 74_510);
        // A date its month has not is counted on from the month's first.
        assert_eq!(serial("2026-02-31", false), serial("2026-03-03", false));
    }

    #[test]
    fn a_number_is_shown_as_its_format_writes_it() {
        // Half of a unit goes up, also where the number is a little less than it as the machine keeps it.
        shows(
            "0.00",
            &[
                (1.005, "1.01"),
                (0.125, "0.13"),
                (-2.5, "-2.50"),
                (1e20, "100000000000000000000.00"),
            ],
        );
        shows(
            "#,##0",
            &[
                (1234.5, "1,235"),
                (999.5, "1,000"),
                (-1000., "-1,000"),
                (0.4, "0"),
                (-0.4, "0"),
            ],
        );
        shows("#,###", &[(0., ""), (12., "12")]);
        shows("#.##", &[(1.5, "1.5"), (2., "2."), (0.25, ".25")]);
        shows(".00", &[(12.5, "12.50"), (0.25, ".25")]);
        shows("00000", &[(42., "00042")]);
        shows("000-0000", &[(1500001., "150-0001"), (600001., "060-0001")]);
        shows("#,##0,", &[(1234567., "1,235")]);
        shows("0.0,,\"M\"", &[(12345678., "12.3M")]);
        shows("#,##0,.0", &[(1234567., "1,234.6")]);
        shows(
            "0.00E+00",
            &[(12345., "1.23E+04"), (0.00099999, "1.00E-03"), (0., "0.00E+00")],
        );
        shows("##0.0E+0", &[(12345., "12.3E+3")]);
        shows("0.0e+0", &[(12345., "1.2e+4")]);
        shows(
            "[>=1000]#,##0\"以上\";[<0]\"負\"0;0",
            &[(1500., "1,500以上"), (5., "5"), (-5., "負5")],
        );
        // What is left to the second section is of the negative numbers, which it marks itself.
        shows("[>=0]#,##0;▲#,##0", &[(1500., "1,500"), (-1500., "▲1,500")]);
        shows("[Blue][>0]0.0%;[Red]▲0.0%", &[(0.5, "50.0%"), (-0.5, "▲50.0%")]);
        shows("[>=100]0;0\"未満\"", &[(-5., "-5未満")]);
        shows("#,##0;[<0]\"▲\"#,##0", &[(5., "5"), (0., "0"), (-5., "▲5")]);
        shows("General;[=0]\"-\"", &[(5., "5"), (0., "-"), (-5., "-5")]);
        shows(
            "#,##0;\"▲\"#,##0;[=0]\"-\"",
            &[(5., "5"), (0., "-"), (-1234., "▲1,234")],
        );
        // What no section is for is shown as without a format.
        shows(
            "[>=1000000]0.0,,\"M\"",
            &[(1234567., "1.2M"), (500., "500"), (-5., "-5")],
        );
        shows("[<-10]0\"以下\"", &[(-11., "11以下"), (-10., "-10")]);
        shows("[<0]\"▲\"#,##0", &[(-1234., "▲1,234"), (5., "5")]);
        shows("[=-1]\"なし\"0", &[(-1., "なし1"), (-2., "-2")]);
        // One that has 0 too is not of the negative numbers alone.
        shows("[>0]0;[<=0]\"以下\"0", &[(-5., "-以下5"), (0., "以下0")]);
        shows("[>=0]0.0", &[(5., "5.0"), (-5., "-5")]);
        shows(
            "[>=1000000]0.0,,\"M\";[>=1000]0.0,\"K\"",
            &[(1234567., "1.2M"), (1500., "1.5K"), (500., "500"), (-500., "-500")],
        );
        shows("[>=100]0\"大\";[>=10]0\"中\";[>=1]0\"小\"", &[(0.4, "0小")]);
        // The second of three is for the negative numbers alone.
        shows(
            "[Blue][>0]\"▲\"0.0%;[Red]\"▼\"0.0%;0.0%",
            &[(0.5, "▲50.0%"), (-0.5, "▼50.0%"), (0., "0.0%")],
        );
        // Red in Excel, which is not kept.
        shows("#,##0;[Red]#,##0", &[(980., "980"), (-980., "-980")]);
        shows("\"¥\"#,##0_);[Red]\"¥\"#,##0", &[(-980., "-¥980")]);
        shows("[Blue]0.0%;[Red]0.0%", &[(-0.031, "-3.1%")]);
        shows("[>=0]0;[Color10]0", &[(-5., "-5")]);
        shows("0_);[Red]\\(0\\)", &[(-5., "(5)")]);
        shows("[Blue]\"↑\"0.0%;[Red]\"↓\"0.0%", &[(0.031, "↑3.1%"), (-0.031, "↓3.1%")]);
        shows("0\"円\";[Red]0\"円不足\"", &[(-5., "5円不足")]);
        shows("0\"円\";[Red]0\"円\"", &[(-5., "-5円")]);
        shows("[<0][Red]\"▲\"0;0", &[(-5., "▲5"), (5., "5")]);
        shows("[<0][Red]0;0", &[(-5., "-5"), (5., "5")]);
        shows("0;0", &[(-5., "5")]);
        shows("0;;", &[(3., "3"), (-3., ""), (0., "")]);
        shows("\"なし\"", &[(3., "なし")]);
        shows("General\"件\"", &[(3., "3件"), (-3., "-3件")]);
        // A fraction is not written as one.
        shows("# ?/?", &[(0.5, "0.5")]);
        shows("0/8", &[(0.5, "0.5")]);
        // A `/` written as a text is one.
        shows("0\"/10\"", &[(8., "8/10")]);
        shows("0000\"/\"00\"/\"00", &[(20261222., "2026/12/22")]);
        shows("0000\\/00\\/00", &[(20261222., "2026/12/22")]);
    }

    #[test]
    fn a_number_without_a_format_has_the_digits_excel_shows() {
        shows(
            "General",
            &[
                (0., "0"),
                (1234567., "1234567"),
                (123456789012., "123456789012"),
                (0.1 + 0.2, "0.3"),
                (1. / 3., "0.333333333"),
                (1234.56789012, "1234.56789"),
                (-12.5, "-12.5"),
                (0.00012, "0.00012"),
                (1.5e20, "1.5E+20"),
                (0.00001, "0.00001"),
                (0.000012345, "0.000012345"),
                (-0.000000001, "-0.000000001"),
                (0.0000000012, "1.2E-09"),
                (0.0000012345, "1.2345E-06"),
            ],
        );
        shows("", &[(3., "3")]);
        // A number in a cell whose format is a text's.
        shows("@", &[(1234.5, "1234.5"), (-3., "-3")]);
        shows("0.0;@", &[(-3., "-3.0")]);
        shows("0\"@\"", &[(3., "3@")]);
    }

    #[test]
    fn a_format_that_means_nothing_shows_something_and_does_not_crash() {
        for code in [
            "[",
            "\"",
            "\\",
            "_",
            "*",
            "[$",
            "[>",
            "E+",
            ".",
            "0.",
            ",",
            "%",
            ";;;;;",
            "AM",
            "[h",
            "y",
            "日",
            "0日0.日0",
        ] {
            for value in [0., -1.5, 1e300, 1e-300, f64::NAN, f64::INFINITY, 46378.5] {
                NumberFormat::new(code).show(value, false);
            }
            NumberFormat::new(code).show_text("text");
        }
        for id in 0..70 {
            NumberFormat::new(built_in(id)).show(NOW, false);
        }
    }
}

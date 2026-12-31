// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A number as a cell of a table shows it. A chart has the numbers of its table and how the cells write them: 0.256 and
//! 「0.0%」. oxml-chart, which rpptx draws charts with, reads few of those.
//!
//! The Japanese in it is what the format of a file asks for, whatever the language of the screens: it is no text of
//! theirs, and is written in escapes for `scripts/check-translations.ts` not to take it for one.

use std::fmt::Write;

use self::Token::{Comma, Digit, General, Half, Itself, Parts, Percent, Point, Power, Unit, Whole};

/// What there is in the format of a cell.
#[derive(Clone, Copy, PartialEq)]
enum Token {
    /// A sign that is there for itself.
    Itself(char),
    /// The number as it is.
    General,
    /// A digit, and whether it is there where the number has none.
    Digit(bool),
    Point,
    /// Between the thousands, or for a number a thousand times smaller.
    Comma,
    Percent,
    /// How many tens it is times, and whether that has a sign if it is more than none.
    Power(bool),
    /// So many of a letter of a date or of a time: 「yyyy」.
    Unit(char, usize),
    /// All the hours there are, or the minutes or the seconds: 「[h]」.
    Whole(char, usize),
    /// So many places after the point of a second.
    Parts(usize),
    /// AM or PM, or the first letter of it.
    Half(bool),
}

/// Those that are written in one way.
const WORDS: [(&str, Token); 11] = [
    ("General", General),
    ("general", General),
    ("GENERAL", General),
    ("G/\u{6A19}\u{6E96}", General),
    ("@", General),
    ("AM/PM", Half(true)),
    ("am/pm", Half(true)),
    ("A/P", Half(false)),
    ("a/p", Half(false)),
    ("E+", Power(true)),
    ("E-", Power(false)),
];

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
/// The days of a week, from that of the day before the first one of 1900.
const DAYS: [(&str, &str); 7] = [
    ("Saturday", "\u{571F}"),
    ("Sunday", "\u{65E5}"),
    ("Monday", "\u{6708}"),
    ("Tuesday", "\u{706B}"),
    ("Wednesday", "\u{6C34}"),
    ("Thursday", "\u{6728}"),
    ("Friday", "\u{91D1}"),
];

/// The first day and the first year of each emperor since those of Excel begin, and what those years go by.
const REIGNS: [(i64, i64, &str, &str); 5] = [
    (43_586, 2019, "R", "\u{4EE4}\u{548C}"),
    (32_516, 1989, "H", "\u{5E73}\u{6210}"),
    (9_856, 1926, "S", "\u{662D}\u{548C}"),
    (4_595, 1912, "T", "\u{5927}\u{6B63}"),
    (0, 1868, "M", "\u{660E}\u{6CBB}"),
];

/// How a format writes some of the numbers.
#[derive(Default)]
struct Section {
    tokens: Vec<Token>,
    /// Which of them, if it tells that: those 「>=」 1000, say.
    limit: Option<(String, f64)>,
}

/// `value` as a cell of `format` shows it. A date is by the days after the one that is `later` than the last but one of
/// 1899.
pub(super) fn written(value: f64, later: f64, format: &str) -> String {
    let format = match format {
        "" => return general(value),
        // Those that are for the country of who looks at them to tell.
        "mm-dd-yy" | "m/d/yyyy" => "yyyy/m/d",
        "m/d/yy h:mm" | "m/d/yyyy h:mm" => "yyyy/m/d h:mm",
        its if ["[$-F800]", "[$-x-sysdate]"].iter().any(|code| its.starts_with(*code)) => {
            "yyyy\"\u{5E74}\"m\"\u{6708}\"d\"\u{65E5}\""
        }
        its if ["[$-F400]", "[$-x-systime]"].iter().any(|code| its.starts_with(*code)) => "h:mm:ss",
        its => its,
    };
    let mut sections = sections(format);
    // The fourth is for a text.
    sections.truncate(3);
    let count = sections.len();
    let is_for = |at: usize| match (&sections[at].limit, at) {
        (Some((how, than)), _) => match how.as_str() {
            "<" => value < *than,
            "<=" => value <= *than,
            ">" => value > *than,
            ">=" => value >= *than,
            "<>" => value != *than,
            _ => value == *than,
        },
        (None, 0) if count == 2 => value >= 0.,
        (None, 0) if count == 3 => value > 0.,
        (None, 1) if count == 3 => value < 0.,
        _ => true,
    };
    let at = (0..count).find(|at| is_for(*at)).unwrap_or(count - 1);
    // One for none but those below zero tells that in its own way.
    let is_of_those_below = match (&sections[at].limit, &sections[0].limit) {
        (Some((how, than)), _) => matches!(how.as_str(), "<" | "<=") && *than <= 0.,
        (None, None) => at == 1,
        (None, Some((how, than))) => at == 1 && (count == 3 || how.starts_with('>') && *than == 0.),
    };
    let its = if is_of_those_below { -value } else { value };
    let section = sections.swap_remove(at);
    let is_of_time = section.tokens.iter().any(|token| matches!(token, Unit(..) | Whole(..)));
    let made = if is_of_time {
        section.time(its, later)
    } else {
        section.number(its)
    };
    made.unwrap_or_else(|| general(value))
}

/// `value` where nothing tells how to write it.
fn general(value: f64) -> String {
    // Without what is left at the end by counting in twos.
    let places = 9 - value.abs().max(1e-90).log10().floor() as i32;
    let unit = 10_f64.powi(places.max(0));
    ((value * unit).round() / unit + 0.).to_string()
}

/// What `format` has for the numbers above zero, for those below it, and so on.
fn sections(format: &str) -> Vec<Section> {
    let mut all = vec![Section::default()];
    let mut rest = format;
    while let Some(sign) = rest.chars().next() {
        let last = all.len() - 1;
        let Section { tokens, limit } = &mut all[last];
        let word = WORDS
            .iter()
            .find_map(|(word, token)| Some((rest.strip_prefix(*word)?, *token)));
        if let Some((after, token)) = word {
            tokens.push(token);
            rest = after;
            continue;
        }
        let after = &rest[sign.len_utf8()..];
        let next = after.chars().next();
        let after_next = &after[next.map_or(0, char::len_utf8)..];
        rest = match sign {
            ';' => {
                all.push(Section::default());
                after
            }
            '"' => {
                let (said, after) = after.split_once('"').unwrap_or((after, ""));
                tokens.extend(said.chars().map(Itself));
                after
            }
            '\\' => {
                tokens.extend(next.map(Itself));
                after_next
            }
            // Room, as much as the next sign takes or as much as there is.
            '_' | '*' => after_next,
            '[' => {
                let (told, after) = after.split_once(']').unwrap_or((after, ""));
                let letter = told.chars().next().unwrap_or(' ').to_ascii_lowercase();
                if let Some(money) = told.strip_prefix('$') {
                    // With the language that it is of after it.
                    let money = money.split('-').next().unwrap_or_default();
                    tokens.extend(money.chars().map(Itself));
                } else if told.starts_with(['<', '>', '=']) {
                    let than = told.trim_start_matches(['<', '>', '=']);
                    let how = told[..told.len() - than.len()].to_owned();
                    *limit = than.trim().parse().ok().map(|than| (how, than));
                } else if "hms".contains(letter) && told.chars().all(|its| its.eq_ignore_ascii_case(&letter)) {
                    tokens.push(Whole(letter, told.len()));
                }
                after
            }
            '.' if matches!(tokens.last(), Some(Unit('s', _) | Whole('s', _))) && next == Some('0') => {
                let after_parts = after.trim_start_matches('0');
                tokens.push(Parts(after.len() - after_parts.len()));
                after_parts
            }
            _ => {
                let letter = sign.to_ascii_lowercase();
                let long = rest.chars().take_while(|its| its.eq_ignore_ascii_case(&sign)).count();
                let is_of_time = "ymdhsge".contains(letter) || letter == 'a' && long > 2;
                let (token, long) = match sign {
                    _ if is_of_time => (Unit(letter, long), long),
                    '0' => (Digit(true), 1),
                    '#' | '?' => (Digit(false), 1),
                    '.' => (Point, 1),
                    ',' => (Comma, 1),
                    '%' => (Percent, 1),
                    _ => (Itself(sign), sign.len_utf8()),
                };
                tokens.push(token);
                &rest[long..]
            }
        };
    }
    all
}

/// The digits among `tokens`: whether each is there where the number has none.
fn digits(tokens: &[Token]) -> impl DoubleEndedIterator<Item = bool> {
    tokens.iter().filter_map(|token| match token {
        Digit(is_needed) => Some(*is_needed),
        _ => None,
    })
}

/// The digits of `value`, which is not below zero, before its point, and `places` of those after it: up from a half, and
/// of the 15 that Excel has of a number.
fn rounded(value: f64, places: usize) -> (String, String) {
    let long = format!("{value:.14e}");
    let (its, power) = long.split_once('e').unwrap_or((&long, "0"));
    let mut digits: Vec<u8> = its.bytes().filter(u8::is_ascii_digit).collect();
    let mut before = power.parse::<i32>().unwrap_or(0) + 1;
    while before < 1 {
        digits.insert(0, b'0');
        before += 1;
    }
    let mut before = before as usize;
    let is_up = digits.get(before + places).is_some_and(|digit| *digit >= b'5');
    digits.resize(before + places, b'0');
    if is_up {
        let nines = digits.iter().rev().take_while(|digit| **digit == b'9').count();
        let last = digits.len() - nines;
        digits[last..].fill(b'0');
        if last > 0 {
            digits[last - 1] += 1;
        } else {
            digits.insert(0, b'1');
            before += 1;
        }
    }
    let part = digits.split_off(before);
    let text = |digits: Vec<u8>| -> String { digits.into_iter().map(char::from).collect() };
    (text(digits), text(part))
}

impl Section {
    /// `value` by its digits, or none if it is to be told in another way: 「# ?/?」.
    fn number(mut self, value: f64) -> Option<String> {
        let tokens = &mut self.tokens;
        let is_of_two = |its: &[Token]| matches!(its, [Digit(_), Itself('/'), Digit(_) | Itself('1'..='9')]);
        if tokens.windows(3).any(is_of_two) {
            return None;
        }
        let is_power = |token: &Token| matches!(token, Power(_));
        let end = tokens.iter().position(is_power).unwrap_or(tokens.len());
        let point = tokens[..end].iter().position(|token| *token == Point).unwrap_or(end);
        // 「.0」 is with what there is before the point.
        let is_short = digits(&tokens[..point]).next().is_none() && digits(&tokens[point..end]).next().is_some();
        if is_short {
            tokens.insert(point, Digit(false));
        }
        let [point, end] = [point, end].map(|at| at + usize::from(is_short));
        let tokens = self.tokens.as_slice();
        let has_digits = |tokens: &[Token]| digits(tokens).next().is_some();

        let mut left = value.abs();
        let mut has_commas = false;
        for (at, token) in tokens[..end].iter().enumerate() {
            match token {
                Percent => left *= 100.,
                Comma if at < point && has_digits(&tokens[..at]) && has_digits(&tokens[at..point]) => has_commas = true,
                Comma if has_digits(&tokens[..at]) => left /= 1000.,
                _ => {}
            }
        }
        let places = digits(&tokens[point..end]).count();
        let count = digits(&tokens[..point]).count();
        let mut power = 0_i32;
        if end < tokens.len() && left > 0. {
            let each = count.max(1) as i32;
            let by = |power: i32| left / 10_f64.powi(power);
            power = (left.log10().floor() as i32).div_euclid(each) * each;
            // What is up from 9.99 is 10.0.
            if rounded(by(power), places).0.len() > count.max(1) {
                power += each;
            }
            left = by(power);
        }

        let (whole, part) = rounded(left, places);
        let least = digits(&tokens[..point]).skip_while(|is_needed| !is_needed).count();
        let whole = if whole == "0" { String::new() } else { whole };
        let whole = format!("{whole:0>least$}");
        let mut part = part.as_str();
        for is_needed in digits(&tokens[point..end]).rev() {
            match part.strip_suffix('0') {
                Some(shorter) if !is_needed => part = shorter,
                _ => break,
            }
        }

        let mut made = String::new();
        if value < 0. && (has_digits(tokens) || tokens.contains(&General)) {
            made.push('-');
        }
        // How many of the digits before the point there is a place for after this one.
        let mut after = count;
        let mut part = part.chars();
        for (at, token) in tokens.iter().enumerate() {
            match *token {
                Digit(_) if at < point => {
                    // The first of them has what there is no other place for.
                    let from = if after == count {
                        0
                    } else {
                        whole.len().saturating_sub(after)
                    };
                    after -= 1;
                    let to = whole.len().saturating_sub(after);
                    for (at, digit) in whole.char_indices().take(to).skip(from) {
                        made.push(digit);
                        let left = whole.len() - at - 1;
                        if has_commas && left > 0 && left.is_multiple_of(3) {
                            made.push(',');
                        }
                    }
                }
                Digit(_) if at < end => made.extend(part.next()),
                Power(is_told) => {
                    let sign = if power < 0 { "-" } else { "+" };
                    let sign = if is_told || power < 0 { sign } else { "" };
                    let long = digits(&tokens[at..]).count();
                    let _ = write!(made, "E{sign}{:0long$}", power.abs());
                }
                Point => made.push('.'),
                Comma if !has_digits(&tokens[..at]) => made.push(','),
                Percent => made.push('%'),
                General => made += &general(value.abs()),
                Itself(sign) => made.push(sign),
                _ => {}
            }
        }
        Some(made)
    }

    /// The date and the time that `value` is, or how long, or none for one that there is no such date of.
    fn time(&self, value: f64, later: f64) -> Option<String> {
        let has = |is_it: fn(&Token) -> bool| self.tokens.iter().any(is_it);
        if has(|token| matches!(token, Digit(_) | Power(_) | General)) {
            return None;
        }
        let mut made = String::new();
        // How long something takes is from nothing on, whatever the days are after.
        let value = if !has(|token| matches!(token, Whole(..))) {
            value + later
        } else {
            made += if value < 0. { "-" } else { "" };
            value.abs()
        };
        if !(0. ..2_958_466.).contains(&value) {
            return None;
        }

        // To the last place that is told: a time is not kept as exactly as that.
        let places = self.tokens.iter().find_map(|token| match token {
            Parts(places) => Some((*places).min(3)),
            _ => None,
        });
        let places = places.unwrap_or(0);
        let parts = 10_i64.pow(places as u32);
        let all = (value * 86_400. * parts as f64).round() as i64;
        let seconds = all / parts;
        let (days, of_day) = (seconds / 86_400, seconds % 86_400);
        // By years from March on, of which the leap day is the last, 400 of them at a time.
        let from_march = days + 693_899;
        let (cycle, day) = (from_march / 146_097, from_march % 146_097);
        let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let day = day - (153 * month + 2) / 5 + 1;
        let month = if month < 10 { month + 3 } else { month - 9 };
        let year = year + cycle * 400 + i64::from(month <= 2);
        // Excel has a 29th of February 1900, which there never was: those before it are a day off, down to a day 0.
        let (year, month, day) = match days {
            0..=31 => (1900, 1, days),
            32..=60 => (1900, 2, days - 31),
            _ => (year, month, day),
        };
        let (_, first, letter, reign) = REIGNS.into_iter().find(|its| days >= its.0).unwrap_or(REIGNS[4]);
        let (of_week, in_japanese) = DAYS[(days % 7) as usize];
        let of_year = MONTHS[month as usize - 1];

        let letter_of = |token: &Token| match token {
            Unit(letter, _) | Whole(letter, _) => Some(*letter),
            _ => None,
        };
        // The letter before the one that is written.
        let mut before = None;
        for (at, token) in self.tokens.iter().enumerate() {
            let is_of_minutes = before == Some('h') || self.tokens[at + 1..].iter().find_map(letter_of) == Some('s');
            before = letter_of(token).or(before);
            // How many seconds it has, and how many of it the next larger one has.
            let of_time = match token {
                Unit('h', _) if has(|token| matches!(token, Half(_))) => Some((of_day / 3600 + 11) % 12 + 1),
                Unit('h', _) => Some(of_day / 3600),
                Unit('m', _) if is_of_minutes => Some(of_day / 60 % 60),
                Unit('s', _) => Some(of_day % 60),
                Whole('h', _) => Some(seconds / 3600),
                Whole('m', _) => Some(seconds / 60),
                Whole(..) => Some(seconds),
                _ => None,
            };
            let _ = match (*token, of_time) {
                (Unit(_, long) | Whole(_, long), Some(its)) => write!(made, "{its:0long$}", long = long.min(2)),
                (Parts(_), _) => write!(made, ".{:0places$}", all % parts),
                (Half(is_long), _) => {
                    let its = if of_day < 43_200 { "AM" } else { "PM" };
                    write!(made, "{}", if is_long { its } else { &its[..1] })
                }
                (Unit('y', 1 | 2), _) => write!(made, "{:02}", year % 100),
                (Unit('y', _), _) => write!(made, "{year}"),
                (Unit('e', long), _) => write!(made, "{:0long$}", year - first + 1, long = long.min(2)),
                (Unit('g', 1), _) => write!(made, "{letter}"),
                (Unit('g', 2), _) => write!(made, "{}", &reign[..3]),
                (Unit('g', _), _) => write!(made, "{reign}"),
                (Unit('m', long @ (1 | 2)), _) => write!(made, "{month:0long$}"),
                (Unit('m', 3), _) => write!(made, "{}", &of_year[..3]),
                (Unit('m', 5), _) => write!(made, "{}", &of_year[..1]),
                (Unit('m', _), _) => write!(made, "{of_year}"),
                (Unit('d', long @ (1 | 2)), _) => write!(made, "{day:0long$}"),
                (Unit('d', 3), _) => write!(made, "{}", &of_week[..3]),
                (Unit('d', _), _) => write!(made, "{of_week}"),
                (Unit('a', 3), _) => write!(made, "{in_japanese}"),
                (Unit('a', _), _) => write!(made, "{in_japanese}\u{66DC}\u{65E5}"),
                (Itself(sign), _) => write!(made, "{sign}"),
                (Point, _) => write!(made, "."),
                (Comma, _) => write!(made, ","),
                (Percent, _) => write!(made, "%"),
                _ => Ok(()),
            };
        }
        Some(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_written_as_the_cells_of_a_table_show_it() {
        for (value, format, its) in [
            (0.1 + 0.2, "General", "0.3"),
            (1_234_567., "General", "1234567"),
            (12.5, "general", "12.5"),
            (1_234_567., "#,##0", "1,234,567"),
            (0.256, "0.0%", "25.6%"),
            (46_357., "yyyy/m/d", "2026/12/1"),
            (45_351., "m\"月\"d\"日\"(aaa)", "2月29日(木)"),
            (45_352., "[$-409]mmm\\-yy;@", "Mar-24"),
            (46_357., "[$-411]ggge\"年\"m\"月\"d\"日\"", "令和8年12月1日"),
            (46_357.375, "yyyy/m/d h:mm", "2026/12/1 9:00"),
            (46_357.375, "m/d hh\"時\"", "12/1 09時"),
            (0.75, "h:mm", "18:00"),
            (0.75, "h:mm AM/PM", "6:00 PM"),
            // A minute that is not over is not told, but one that is only just is.
            (35_970. / 86_400., "h:mm", "9:59"),
            (8. / 24. + 5. / 1440., "h:mm", "8:05"),
            (1.5, "h:mm:ss", "12:00:00"),
            (1.5, "[h]:mm:ss", "36:00:00"),
            (225. / 86_400., "mm:ss", "03:45"),
            (0.0625, "[m]", "90"),
            (225.46 / 86_400., "mm:ss.0", "03:45.5"),
            (5., ";;;", ""),
            (5., "[$¥-ja-JP]#,##0", "¥5"),
            (-0.256, "[Color10]0.0%;[Red]\"▲\"0.0%", "▲25.6%"),
            (1_234_567., "[>=1000000]0.0,,\"M\";[>=1000]0.0,\"K\";0", "1.2M"),
            (1_500., "[>=1000000]0.0,,\"M\";[>=1000]0.0,\"K\";0", "1.5K"),
            (-12., "[>=1000000]0.0,,\"M\";[>=1000]0.0,\"K\";0", "-12"),
            (1_234_567., "#,##0.0,,\"M\"", "1.2M"),
            (-1_234_567., "0.00,\"K\";-0.0,\"K\"", "-1234.6K"),
            (12_345_678_901., "General", "12345678901"),
            (1_234_567., "#,0", "1,234,567"),
            (0.256, ".0%", "25.6%"),
            (0.125, "0%", "13%"),
            (0.285, "0%", "29%"),
            (1.15, "0.0", "1.2"),
            (2.5, "0", "3"),
            (9.96, "0.0", "10.0"),
            (1_234_567., "0.00E+00", "1.23E+06"),
            (930., "0\"時\"00\"分\"", "9時30分"),
            (46_357., "m/d/yyyy", "2026/12/1"),
            (46_357., "[$-F800]dddd\\,\\ mmmm\\ dd\\,\\ yyyy", "2026年12月1日"),
            (46_357., "aaaa", "火曜日"),
            (46_357., "\"令和\"e\"年\"", "令和8年"),
            (43_585., "ge.m.d", "H31.4.30"),
            (9_856., "ggee", "昭01"),
            // How many days there are before the time, as well.
            (1.5, "d\"日\"h\"時間\"", "1日12時間"),
            (0.5, "d\"日\"h\"時間\"", "0日12時間"),
            (59., "yyyy/m/d", "1900/2/28"),
            (61., "yyyy/m/d", "1900/3/1"),
            (-1.5, "[h]\"時間\"", "-36時間"),
            (0., "#,##0;-#,##0;\"-\"", "-"),
            (-0.1, "[>0]\"▲\"0.0%;\"▼\"0.0%", "▼10.0%"),
            (25., "General\"件\"", "25件"),
            (-3., "\\+General;[Red]\"▲\"General", "▲3"),
        ] {
            assert_eq!(written(value, 0., format), its, "{value} {format}");
        }
        // The days of a table may be counted from those of 1904, but how long something takes is not.
        assert_eq!(written(44_895., 1462., "yyyy/m/d"), "2026/12/1");
        assert_eq!(written(1.5, 1462., "[h]:mm"), "36:00");
    }
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The charts on a slide, as the shapes that draw them. Those rpptx draws are not told apart from one another: each slice
//! of a pie is of one color, the titles are left out, the names of what is along an axis run into one another; and one
//! with a gradient in it is 「Unsupported chart」.

use std::collections::HashMap;
use std::f64::consts::TAU;
use std::fmt::Write;

use oxml_chart::NumberFormat;
use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::colors::Colors;
use super::xml::{R, at, brought, called, child, children, copied, escaped, in_place_of, is, is_on, number, text, val};

const NOT_DRAWN: &str = "このグラフは表示できません。";
/// How a point is told on a slide.
const EMU: f64 = 12_700.;
/// The most points of a series that are drawn.
const MOST_POINTS: usize = 20_000;
/// The most points with a text by each of them.
const MOST_LABELS: usize = 400;

/// What the values along an axis may be told in, how many of them that is, and what it is called.
const UNITS: [(&str, f64, &str); 9] = [
    ("hundreds", 1e2, "百"),
    ("thousands", 1e3, "千"),
    ("tenThousands", 1e4, "万"),
    ("hundredThousands", 1e5, "十万"),
    ("millions", 1e6, "百万"),
    ("tenMillions", 1e7, "千万"),
    ("hundredMillions", 1e8, "億"),
    ("billions", 1e9, "十億"),
    ("trillions", 1e12, "兆"),
];

const RECT: &str = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#;
const NOTHING: &str = "<a:noFill/><a:ln><a:noFill/></a:ln>";
/// The line of an axis, and those across from it, where the chart does not tell.
const FAINT: &str = r#"<a:ln w="9525"><a:solidFill><a:schemeClr val="tx1"><a:lumMod val="50000"/><a:lumOff val="50000"/></a:schemeClr></a:solidFill></a:ln>"#;

/// The left, the top, the right and the bottom of a place.
type Edges = [f64; 4];
const LEFT: usize = 0;
const TOP: usize = 1;
const RIGHT: usize = 2;
const BOTTOM: usize = 3;

/// The shapes of the chart that `frame` on the slide `part` has, if it has one. `last` is the last id that something on
/// the slide has.
pub(super) fn shapes(package: &mut OpcPackage, part: &str, frame: Node, last: &mut u32) -> Option<String> {
    let data = at(frame, &["graphic", "graphicData"])?;
    // Those of a later kind are written in another way, with a picture of each by them, which rpptx draws.
    if data.attribute("uri") != Some("http://schemas.openxmlformats.org/drawingml/2006/chart") {
        return None;
    }
    let chart = child(data, "chart")?.attribute((R, "id"))?;
    let chart = called(package, part, chart)?;
    let xml = text(package, &chart)?;
    let document = Document::parse(&xml).ok()?;
    let size = at(frame, &["xfrm", "ext"])?;
    let size = [number(size, "cx")?, number(size, "cy")?].map(|side| side / EMU);
    // rpptx draws none of one as small, and nothing can be read on it.
    if size.iter().any(|side| *side < 20.) {
        return None;
    }
    let ids = brought(package, &chart, part);
    let mut canvas = Canvas {
        shapes: String::new(),
        last,
        ids,
    };
    if canvas.draw(document.root_element(), size).is_none() {
        canvas.shapes.clear();
        let whole = [0., 0., size[0], size[1]];
        canvas.shape(whole, 0., RECT, &format!("<a:noFill/>{FAINT}"), "");
        canvas.say(NOT_DRAWN, whole, &Look::default(), Placed::default());
    }
    if let Some(colors) = Colors::of_chart(package, part, &chart, document.root_element()) {
        canvas.shapes = colors.told_in(&canvas.shapes);
    }
    in_place_of(frame, &canvas.shapes)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bar,
    Line,
    Area,
    Pie,
    Scatter,
    Radar,
}

/// One of the charts laid over one another in a chart.
struct Plot<'a, 'i: 'a> {
    node: Node<'a, 'i>,
    kind: Kind,
    series: Vec<Series<'a, 'i>>,
}

struct Series<'a, 'i: 'a> {
    node: Node<'a, 'i>,
    name: String,
    /// Which of the colors of the theme it has if none is told.
    color: usize,
    values: Vec<Option<f64>>,
    /// How its numbers are written.
    format: &'a str,
    /// The same for those that are written in a way of their own, by the point.
    formats: HashMap<usize, &'a str>,
}

impl<'a, 'i: 'a> Plot<'a, 'i> {
    /// None for a kind that is not drawn here.
    fn of(node: Node<'a, 'i>) -> Option<Self> {
        let kind = match node.tag_name().name() {
            "barChart" | "bar3DChart" => Kind::Bar,
            "lineChart" | "line3DChart" => Kind::Line,
            "areaChart" | "area3DChart" => Kind::Area,
            "pieChart" | "pie3DChart" | "ofPieChart" | "doughnutChart" => Kind::Pie,
            "scatterChart" => Kind::Scatter,
            "radarChart" => Kind::Radar,
            _ => return None,
        };
        let series = children(node, "ser").enumerate().map(|(at, node)| {
            let values = child(node, if kind == Kind::Scatter { "yVal" } else { "val" });
            let formats = values.map(formats_in).unwrap_or_default();
            let (values, format) = values.and_then(kept).unwrap_or_default();
            let name = child(node, "tx").map(told).filter(|name| !name.is_empty());
            Series {
                node,
                name: name.unwrap_or_else(|| format!("系列{}", at + 1)),
                color: val(node, "idx").and_then(|its| its.parse().ok()).unwrap_or(at),
                values: values.iter().map(|its| its.and_then(as_number)).collect(),
                format: format.unwrap_or("General"),
                formats,
            }
        });
        Some(Self {
            node,
            kind,
            series: series.collect(),
        })
    }

    /// The names of what is along it, those that are numbers as `format` has them if there is one.
    fn names(&self, format: Option<&str>) -> Vec<String> {
        let its = self.series.iter().find_map(|its| {
            let names = child(its.node, "cat")?;
            Some((kept(names)?, formats_in(names)))
        });
        let ((names, own), formats) = its.unwrap_or_default();
        let count = self
            .series
            .iter()
            .map(|its| its.values.len())
            .fold(names.len(), usize::max);
        // Counted from the first day of 1904, as the first tables on a Mac were.
        let is_later = is_on(val(self.node.document().root_element(), "date1904"));
        let later = if is_later { 1462. } else { 0. };
        let name = |at: usize| match (names.get(at).copied().flatten(), own) {
            (Some(name), Some(own)) => as_number(name).map_or(name.to_owned(), |its| {
                let format = format.or(formats.get(&at).copied()).unwrap_or(own);
                date(its, later, format).unwrap_or_else(|| written(its, format))
            }),
            (Some(name), None) => name.to_owned(),
            (None, _) if names.is_empty() => (at + 1).to_string(),
            (None, _) => String::new(),
        };
        (0..count).map(name).collect()
    }

    /// The days that its points are of, if the axis that they are along is one of those.
    fn days(&self, axis: Option<Node>) -> Option<Vec<f64>> {
        axis.filter(|its| is(*its, "dateAx"))?;
        let kept = self.series.iter().find_map(|its| kept(child(its.node, "cat")?));
        let (days, _) = kept.filter(|its| its.1.is_some())?;
        days.into_iter().map(|its| its.and_then(as_number)).collect()
    }

    /// The axes in `area` that it is on: the one its points are along, and that of the values.
    fn axes(&self, area: Node<'a, 'i>) -> [Option<Node<'a, 'i>>; 2] {
        let mut axes = children(self.node, "axId").filter_map(|its| {
            let mut all = area.children().filter(|its| its.tag_name().name().ends_with("Ax"));
            all.find(|axis| val(*axis, "axId") == its.attribute("val"))
        });
        let [one, other] = [axes.next(), axes.next()];
        let is_of_values = |its: Option<Node>| its.is_some_and(|its| is(its, "valAx"));
        if is_of_values(one) && !is_of_values(other) {
            [other, one]
        } else {
            [one, other]
        }
    }

    /// How many of its values there are to one of what `axis`, one of its own, tells.
    fn unit_on(&self, axis: Option<Node>) -> f64 {
        unit_of(axis.filter(|_| !self.is_of_shares())).map_or(1., |its| its.0)
    }

    /// Where the points of `series` are along it, if by a number.
    fn along(&self, series: &Series) -> Vec<Option<f64>> {
        match child(series.node, "xVal").and_then(kept) {
            Some((its, Some(_))) => its.iter().map(|its| its.and_then(as_number)).collect(),
            _ => (0..series.values.len()).map(|at| Some(at as f64 + 1.)).collect(),
        }
    }

    fn is_lying(&self) -> bool {
        self.kind == Kind::Bar && val(self.node, "barDir") == Some("bar")
    }

    fn is_stacked(&self) -> bool {
        matches!(val(self.node, "grouping"), Some("stacked" | "percentStacked"))
    }

    fn is_of_shares(&self) -> bool {
        val(self.node, "grouping") == Some("percentStacked")
    }

    /// Whether each point is of a color of its own, and not each series.
    fn varies(&self) -> bool {
        match self.kind {
            Kind::Pie => !matches!(val(self.node, "varyColors"), Some("0" | "false")),
            _ => self.series.len() == 1 && is_on(val(self.node, "varyColors")),
        }
    }

    /// The values that an axis is to have a place for.
    fn reach(&self) -> Vec<f64> {
        let from = usize::from(!self.is_stacked());
        self.spans()
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|its| its[from..].to_vec())
            .collect()
    }

    /// From where to where the value of each point goes, by the series.
    fn spans(&self) -> Vec<Vec<Option<[f64; 2]>>> {
        let count = self.series.iter().map(|its| its.values.len()).max().unwrap_or(0);
        let value = |series: &Series, at: usize| series.values.get(at).copied().flatten();
        // Below zero and above it.
        let mut ends = vec![[0.; 2]; count];
        let total = |at: usize| {
            self.series
                .iter()
                .filter_map(|its| value(its, at))
                .map(f64::abs)
                .sum::<f64>()
        };
        let totals: Vec<f64> = (0..count).map(total).collect();
        let of_series = |series: &Series| {
            let span = |at: usize| {
                let its = value(series, at).or((self.kind == Kind::Area).then_some(0.))?;
                if !self.is_stacked() {
                    return Some([0., its]);
                }
                let its = if !self.is_of_shares() {
                    its
                } else if totals[at] > 0. {
                    its / totals[at]
                } else {
                    0.
                };
                let end = &mut ends[at][usize::from(its >= 0.)];
                let from = *end;
                *end += its;
                Some([from, *end])
            };
            (0..count).map(span).collect::<Vec<_>>()
        };
        self.series.iter().map(of_series).collect()
    }
}

/// What the chart keeps in `node` of the table it is of, and how its numbers are written, if they are numbers.
fn kept<'a, 'i: 'a>(node: Node<'a, 'i>) -> Option<(Vec<Option<&'a str>>, Option<&'a str>)> {
    let is_kept = |name: &str| name.ends_with("Cache") || name.ends_with("Lit");
    let its = node.descendants().find(|its| is_kept(its.tag_name().name()))?;
    let is_of_numbers = its.tag_name().name().starts_with("num");
    let format = child(its, "formatCode").and_then(|its| its.text()).unwrap_or("General");
    let count = val(its, "ptCount").and_then(|its| its.parse().ok()).unwrap_or(0);
    let mut points = vec![None; MOST_POINTS.min(count)];
    // Of names in more than one row, those next to the chart.
    for point in children(child(its, "lvl").unwrap_or(its), "pt") {
        let at = number(point, "idx").map(|at| at as usize);
        if let Some(place) = at.and_then(|at| points.get_mut(at)) {
            *place = child(point, "v").and_then(|its| its.text());
        }
    }
    Some((points, is_of_numbers.then_some(format)))
}

/// How those of the numbers in `node` are written that are not as the others are, by the place of each among them.
fn formats_in<'a, 'i: 'a>(node: Node<'a, 'i>) -> HashMap<usize, &'a str> {
    let points = node.descendants().filter(|its| is(*its, "pt"));
    points
        .filter_map(|its| Some((number(its, "idx")? as usize, its.attribute("formatCode")?)))
        .collect()
}

fn as_number(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|its: &f64| its.abs() < 1e100)
}

/// The text of `node`, a `tx`: written in the chart, or in the table it is of.
fn told(node: Node) -> String {
    told_with(node, &|_| None)
}

/// The same, with what `field` gives in place of what is looked up, by the kind of that.
fn told_with(node: Node, field: &dyn Fn(&str) -> Option<String>) -> String {
    let Some(rich) = child(node, "rich") else {
        if let Some(said) = child(node, "v").and_then(|its| its.text()) {
            return said.to_owned();
        }
        let its = kept(node).map(|(its, _)| its).unwrap_or_default();
        return its.into_iter().flatten().collect::<Vec<_>>().join(" ");
    };
    let run = |its: Node| {
        let kind = its
            .parent()
            .filter(|its| is(*its, "fld"))
            .and_then(|its| its.attribute("type"));
        kind.and_then(field)
            .unwrap_or_else(|| its.text().unwrap_or_default().to_owned())
    };
    let paragraph = |its: Node| -> String { its.descendants().filter(|its| is(*its, "t")).map(run).collect() };
    children(rich, "p").map(paragraph).collect::<Vec<_>>().join("\n")
}

/// `value` as the cells of a table of `format` show it.
fn written(value: f64, format: &str) -> String {
    if !matches!(format, "" | "General") {
        if let Some(date) = date(value, 0., format) {
            return date;
        }
        let (part, value) = part_for(value, format);
        let general = part.split_once("General");
        if let Some((before, after)) = general.and_then(|(before, after)| said(before).zip(said(after))) {
            return before + &written(value, "General") + &after;
        }
        let its = NumberFormat::new(with_commas_first(&part), false).and_then(|its| its.format_value(value));
        // There may be no number in it at all: 「;;;」 is for what nobody is to see.
        if let Some(its) = its.ok().or_else(|| said(&part)) {
            return its;
        }
    }
    // Without what is left at the end by counting in twos.
    let places = 9 - value.abs().max(1e-90).log10().floor() as i32;
    let unit = 10_f64.powi(places);
    ((value * unit).round() / unit + 0.).to_string()
}

/// The part of `format` that is for a number as `value` is, without its color and what tells which it is for: oxml-chart
/// knows few of those. And the number to write by it: without its sign, if none but those below zero are written so.
fn part_for(value: f64, format: &str) -> (String, f64) {
    let mut parts: Vec<(String, Option<(String, f64)>)> = vec![Default::default()];
    let mut signs = format.chars();
    while let Some(sign) = signs.next() {
        let last = parts.len() - 1;
        let (part, limit) = &mut parts[last];
        match sign {
            ';' => parts.push(Default::default()),
            '"' => {
                part.push(sign);
                part.extend(signs.by_ref().take_while(|its| *its != '"'));
                part.push(sign);
            }
            '\\' | '_' | '*' => {
                part.push(sign);
                part.extend(signs.next());
            }
            '[' => {
                let its: String = signs.by_ref().take_while(|its| *its != ']').collect();
                if let Some(money) = its.strip_prefix('$') {
                    // With the language that it is of after it.
                    let money = money.split('-').next().unwrap_or_default();
                    part.extend(money.chars().flat_map(|its| ['\\', its]));
                } else if its.starts_with(['<', '>', '=']) {
                    let than = its.trim_start_matches(['<', '>', '=']);
                    let how = its[..its.len() - than.len()].to_owned();
                    *limit = as_number(than).map(|than| (how, than));
                }
            }
            _ => part.push(sign),
        }
    }
    // The fourth is for a text.
    parts.truncate(3);
    let count = parts.len();
    let is_for = |at: usize| match (&parts[at].1, at) {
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
    let is_of_those_below = match &parts[at].1 {
        Some((how, than)) => matches!(how.as_str(), "<" | "<=") && *than <= 0.,
        None => at == 1 && (count == 3 || parts[0].1.is_none()),
    };
    let value = if is_of_those_below { -value } else { value };
    (parts.swap_remove(at).0, value)
}

/// What the part `format` of one says, if there is nothing in it but what is for itself.
fn said(format: &str) -> Option<String> {
    let mut made = String::new();
    let mut signs = format.chars();
    while let Some(sign) = signs.next() {
        match sign {
            '"' => made.extend(signs.by_ref().take_while(|its| *its != '"')),
            '\\' => made.extend(signs.next()),
            '_' | '*' => {
                let _ = signs.next();
            }
            _ if sign.is_ascii_alphanumeric() || "#?@".contains(sign) => return None,
            _ => made.push(sign),
        }
    }
    Some(made)
}

/// `format` with the commas that each make a number a thousand times smaller before its point, where oxml-chart looks for
/// them: 「0,.0」 for 「0.0,」.
fn with_commas_first(format: &str) -> String {
    let mut made = String::with_capacity(format.len());
    // Where the point of this part of it is, and whether what is before the next sign stands for a digit after that.
    let mut point = None;
    let mut is_after_digit = false;
    let mut signs = format.chars();
    while let Some(sign) = signs.next() {
        if let (',', Some(point), true) = (sign, point, is_after_digit) {
            made.insert(point, ',');
            continue;
        }
        is_after_digit = point.is_some() && "0#?".contains(sign);
        match sign {
            '.' => point = point.or(Some(made.len())),
            ';' => point = None,
            _ => {}
        }
        made.push(sign);
        match sign {
            '"' => {
                for its in signs.by_ref() {
                    made.push(its);
                    if its == '"' {
                        break;
                    }
                }
            }
            '\\' | '_' | '*' => made.extend(signs.next()),
            _ => {}
        }
    }
    made
}

/// The date and the time that `value` is, if `format` is of one: by the days after the one that is `later` than the last
/// but one of 1899.
fn date(value: f64, later: f64, format: &str) -> Option<String> {
    // Each sign of it, and whether that is for itself.
    let mut signs: Vec<(char, bool)> = Vec::new();
    // Whether it is of a time that may be longer than a day.
    let mut is_whole = false;
    let format = ["AM/PM", "am/pm", "A/P"]
        .iter()
        .fold(format.split(';').next()?.to_owned(), |format, halves| {
            format.replace(halves, "p")
        });
    let mut rest = format.chars();
    while let Some(sign) = rest.next() {
        match sign {
            '"' => signs.extend(rest.by_ref().take_while(|its| *its != '"').map(|its| (its, true))),
            '\\' => signs.extend(rest.next().map(|its| (its, true))),
            '_' | '*' => {
                let _ = rest.next();
            }
            // The parts of a second: a letter for each place of them.
            '.' if signs.last() == Some(&('s', false)) && rest.clone().next() == Some('0') => {
                let places = rest.clone().take_while(|its| *its == '0').count();
                signs.push(('.', true));
                signs.extend(rest.by_ref().take(places).map(|_| ('f', false)));
            }
            '[' => {
                let its: String = rest.by_ref().take_while(|its| *its != ']').collect();
                let its = its.to_ascii_lowercase();
                if ["h", "hh", "m", "mm", "s", "ss"].contains(&its.as_str()) {
                    is_whole = true;
                    signs.extend(its.chars().map(|its| (its, false)));
                }
            }
            _ => signs.push((
                sign.to_ascii_lowercase(),
                !sign.is_ascii_alphanumeric() && !"#?".contains(sign),
            )),
        }
    }
    // How long something takes is from nothing on, whatever the days are after.
    let value = if is_whole { value } else { value + later };
    let has = |any: &str| signs.iter().any(|(sign, is_itself)| !is_itself && any.contains(*sign));
    if has("0#?") || !has("ymdhs") || !(0. ..2_958_466.).contains(&value) {
        return None;
    }

    // To the last place that is told: a time is not kept as exactly as that.
    let places = signs.iter().filter(|its| **its == ('f', false)).count().min(3);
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

    const MONTHS: &str = "JanFebMarAprMayJunJulAugSepOctNovDec";
    const DAYS: &str = "SatSunMonTueWedThuFri";
    const DAYS_IN_JAPANESE: [&str; 7] = ["土", "日", "月", "火", "水", "木", "金"];
    let of_week = (days % 7) as usize;
    let mut made = String::new();
    // The letter before the one that is written.
    let mut before = ' ';
    let units: Vec<&[(char, bool)]> = signs.chunk_by(|one, other| one == other).collect();
    for (at, same) in units.iter().enumerate() {
        let (sign, is_itself) = same[0];
        if is_itself {
            made.extend(same.iter().map(|its| its.0));
            continue;
        }
        let long = same.len();
        let after = units[at + 1..].iter().find(|its| !its[0].1).map(|its| its[0].0);
        let is_of_minutes = is_whole || before == 'h' || after == Some('s');
        before = sign;
        // How many seconds it has, and how many of it the next larger one has.
        let of_time = match sign {
            'h' => Some((3600, 24)),
            'm' if is_of_minutes => Some((60, 60)),
            's' => Some((1, 60)),
            _ => None,
        };
        let _ = match (sign, of_time) {
            (_, Some((each, count))) => {
                // The first one of a time that is whole has all of that.
                let its = if std::mem::take(&mut is_whole) {
                    seconds / each
                } else if sign == 'h' && has("p") {
                    (of_day / each + 11) % 12 + 1
                } else {
                    of_day / each % count
                };
                write!(made, "{its:0long$}", long = long.min(2))
            }
            ('f', _) => write!(made, "{:0places$}", all % parts),
            ('p', _) => write!(made, "{}", if of_day < 43_200 { "AM" } else { "PM" }),
            // The years of an emperor are told as the others are.
            ('y', _) if long < 3 => write!(made, "{:02}", year % 100),
            ('y' | 'e', _) => write!(made, "{year}"),
            ('m', _) if long < 3 => write!(made, "{month:0long$}"),
            ('m', _) => write!(made, "{}", &MONTHS[month as usize * 3 - 3..month as usize * 3]),
            ('d', _) if long < 3 => write!(made, "{day:0long$}"),
            ('d', _) => write!(made, "{}", &DAYS[of_week * 3..of_week * 3 + 3]),
            ('a', _) => write!(made, "{}", DAYS_IN_JAPANESE[of_week]),
            _ => Ok(()),
        };
    }
    Some(made)
}

/// How a text looks.
#[derive(Clone)]
struct Look {
    size: f64,
    is_bold: bool,
    is_italic: bool,
    paint: String,
    fonts: String,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            size: 10.,
            is_bold: false,
            is_italic: false,
            paint: r#"<a:solidFill><a:schemeClr val="tx1"/></a:solidFill>"#.into(),
            fonts: String::new(),
        }
    }
}

impl Look {
    /// About how long `text` is in it.
    fn long(&self, text: &str) -> f64 {
        let long = |character: char| if character < '\u{2E80}' { 0.55 } else { 1. };
        let lines = text.split('\n').map(|line| line.chars().map(long).sum::<f64>());
        lines.fold(0., f64::max) * self.size
    }

    /// In how many rows `text` is in a place as `wide`, if no word of it is longer than that.
    fn rows(&self, text: &str, wide: f64) -> Option<usize> {
        let mut words = text.split(|character: char| character.is_whitespace() || character >= '\u{2E80}');
        let fits = !words.any(|word| self.long(word) > wide) && wide >= self.size;
        let row = |line: &str| (self.long(line) / wide).ceil().max(1.) as usize;
        fits.then(|| text.split('\n').map(row).sum())
    }

    /// About how high `text` is in it.
    fn high(&self, text: &str) -> f64 {
        text.split('\n').count() as f64 * self.size * 1.3
    }

    /// About how high it is in a place as `wide`, and no higher than `most`.
    fn high_in(&self, text: &str, wide: f64, most: f64) -> f64 {
        // A row ends before what does not fit in it.
        let row = |line: &str| (self.long(line) / (wide * 0.95)).ceil().max(1.);
        let rows: f64 = text.split('\n').map(row).sum();
        (rows * self.size * 1.3).min(most).max(self.high(text))
    }
}

/// Where a text is in its place, and which way it goes.
#[derive(Clone, Copy)]
struct Placed {
    along: &'static str,
    down: &'static str,
    way: &'static str,
    turned: f64,
}

impl Default for Placed {
    fn default() -> Self {
        Self {
            along: "ctr",
            down: "ctr",
            way: "horz",
            turned: 0.,
        }
    }
}

/// The values along an axis, and where they are on it.
struct Scale {
    ends: [f64; 2],
    step: f64,
    /// Of an axis on which each step is this many times the one before it: `ends` and `step` are of the power of it.
    base: Option<f64>,
    is_back: bool,
}

impl Scale {
    /// The one of `axis` for values from the first of `ends` to the second, in no more than about `room` steps.
    fn of(axis: Option<Node>, ends: [f64; 2], room: f64, is_of_shares: bool) -> Self {
        let scaling = axis.and_then(|its| child(its, "scaling"));
        let told = |name: &str| scaling.and_then(|its| val(its, name)).and_then(as_number);
        let base = told("logBase").filter(|base| *base > 1.);
        let on = |value: f64| power(base, value);
        let [mut low, mut high] = if ends[0] > ends[1] { [0., 1.] } else { ends };
        if low == high {
            [low, high] = [low.min(0.), high.max(0.)];
        }
        if low == high {
            high = 1.;
        }
        if base.is_some() {
            high = on(high);
            low = if low > 0. { on(low) } else { high.min(0.) };
        } else if !is_of_shares {
            // From zero, unless all of them are far from there.
            if low > 0. && low < high * 5. / 6. {
                low = 0.;
            } else if high < 0. && high > low * 5. / 6. {
                high = 0.;
            }
            let more = (high - low) * 0.05;
            low -= if low == 0. { 0. } else { more };
            high += if high == 0. { 0. } else { more };
        }
        let step = axis.and_then(|its| val(its, "majorUnit")).and_then(as_number);
        let step = step.filter(|step| *step > 0. && base.is_none());
        let step = step.unwrap_or_else(|| if base.is_some() { 1. } else { round((high - low) / room) });
        let low = told("min").map_or((low / step + 1e-9).floor() * step, on);
        let high = told("max").map_or((high / step - 1e-9).ceil() * step, on);
        let high = if high > low { high } else { low + step };
        Self {
            ends: [low, high],
            // A chart may tell one of which there would be no end.
            step: step.max((high - low) / 50.),
            base,
            is_back: scaling.and_then(|its| val(its, "orientation")) == Some("maxMin"),
        }
    }

    /// How much of it is from one of the values told along it to the next.
    fn each(&self) -> f64 {
        self.step / (self.ends[1] - self.ends[0])
    }

    /// Where `value` is, from 0 to 1.
    fn at(&self, value: f64) -> f64 {
        let [low, high] = self.ends;
        let at = ((power(self.base, value) - low) / (high - low)).clamp(0., 1.);
        if self.is_back { 1. - at } else { at }
    }

    /// The values told along it.
    fn steps(&self) -> Vec<f64> {
        let [low, high] = self.ends;
        let count = ((high - low) / self.step + 1e-6) as usize;
        let steps = (0..=count).map(|at| low + at as f64 * self.step);
        // What is left of 0 by counting in twos is none.
        let steps = steps.map(|step| if step.abs() < self.step * 1e-6 { 0. } else { step });
        steps
            .map(|step| self.base.map_or(step, |base| base.powf(step)))
            .collect()
    }
}

/// The least and the greatest of `values`: the first the greater if there are none.
fn ends(values: Vec<f64>) -> [f64; 2] {
    let none = [f64::INFINITY, f64::NEG_INFINITY];
    values
        .into_iter()
        .fold(none, |[low, high], its| [low.min(its), high.max(its)])
}

/// Which power of `base` the number `value` is, or itself without one.
fn power(base: Option<f64>, value: f64) -> f64 {
    base.map_or(value, |base| value.max(f64::MIN_POSITIVE).log(base))
}

/// The least of 1, 2, 5, 10, 20 and so on that is not less than `step`.
fn round(step: f64) -> f64 {
    let unit = 10_f64.powf(step.log10().floor());
    let steps = [1., 2., 5.].map(|its| its * unit);
    steps
        .into_iter()
        .find(|its| *its >= step * 0.999_999)
        .unwrap_or(10. * unit)
}

/// Where the values and what they are of are.
struct Field {
    inside: Edges,
    /// Whether what the values are of goes up, and the values go across.
    is_lying: bool,
}

impl Field {
    /// The place `along` what the values are of, and `up` as they go: each from 0 to 1.
    fn spot(&self, along: f64, up: f64) -> [f64; 2] {
        let [left, top, right, bottom] = self.inside;
        let [across, up] = if self.is_lying { [up, along] } else { [along, up] };
        [left + across * (right - left), bottom - up * (bottom - top)]
    }
}

/// What the points of a plot are along.
struct Along {
    /// If they are by a number, and not each next to the one before it.
    scale: Option<Scale>,
    /// Where each is if not, from 0 to 1.
    spots: Vec<f64>,
    /// How much of it each has: less than nothing if they go back.
    each: f64,
}

impl Along {
    /// For as many as `count` points, or for those of `days`.
    fn of(axis: Option<Node>, days: Option<Vec<f64>>, count: usize, is_between: bool) -> Self {
        let days = days.filter(|its| its.len() == count);
        let days = days.unwrap_or_else(|| (0..count).map(|at| at as f64).collect());
        let mut in_order = days.clone();
        in_order.sort_by(f64::total_cmp);
        let first = in_order.first().copied().unwrap_or(0.);
        let steps = in_order.windows(2).map(|its| its[1] - its[0]).filter(|its| *its > 0.);
        let step = steps.reduce(f64::min).unwrap_or(1.);
        let last = in_order.last().map_or(0., |last| (last - first) / step);
        let (before, all) = if is_between {
            (0.5, last + 1.)
        } else {
            (0., last.max(1.))
        };
        let scaling = axis.and_then(|its| child(its, "scaling"));
        let is_back = scaling.and_then(|its| val(its, "orientation")) == Some("maxMin");
        let spot = |day: f64| {
            let spot = ((day - first) / step + before) / all;
            if is_back { 1. - spot } else { spot }
        };
        Self {
            scale: None,
            spots: days.into_iter().map(spot).collect(),
            each: if is_back { -1. } else { 1. } / all,
        }
    }
}

/// What a plot is drawn by.
struct On<'a> {
    field: &'a Field,
    along: &'a Along,
    up: &'a Scale,
    names: &'a [String],
    look: &'a Look,
}

impl On<'_> {
    fn spot(&self, along: f64, value: f64) -> [f64; 2] {
        self.field.spot(along, self.up.at(value))
    }
}

/// An axis with something by it.
struct Axis<'a, 'i: 'a> {
    node: Node<'a, 'i>,
    side: usize,
    /// From where to where its line goes, each as [`Field::spot`] has it.
    line: [[f64; 2]; 2],
    look: Look,
    /// What is told along it, and where.
    names: Vec<(f64, String)>,
    /// How much of it each of them has.
    each: f64,
    /// Whether they may be in more than one row, or slanted.
    may_turn: bool,
}

/// How the values along `axis` are written, if it is not as those in the table are.
fn format_of<'a, 'i: 'a>(axis: Option<Node<'a, 'i>>) -> Option<&'a str> {
    let its = child(axis?, "numFmt")?;
    its.attribute("formatCode")
        .filter(|_| !is_on(its.attribute("sourceLinked")))
}

/// How many of the values along `axis` there are to one of what it tells, and what that is called, if it tells them in a
/// unit.
fn unit_of(axis: Option<Node>) -> Option<(f64, String)> {
    let units = child(axis?, "dispUnits")?;
    if let Some(unit) = child(units, "builtInUnit") {
        let unit = unit.attribute("val").unwrap_or("thousands");
        let its = UNITS.iter().find(|its| its.0 == unit)?;
        return Some((its.1, its.2.to_owned()));
    }
    let unit = val(units, "custUnit").and_then(as_number).filter(|unit| *unit > 0.)?;
    Some((unit, format!("×{}", written(unit, "General"))))
}

/// Where on `scale`, across from it, the axis `node` is.
fn crossing(node: Node, scale: &Scale) -> f64 {
    match val(node, "crosses") {
        Some("max") => f64::from(!scale.is_back),
        Some("min") => f64::from(scale.is_back),
        _ => scale.at(val(node, "crossesAt").and_then(as_number).unwrap_or(0.)),
    }
}

/// Which way from `center` a text by `spot` is.
fn away(spot: [f64; 2], center: [f64; 2]) -> [f64; 2] {
    let [across, down] = [spot[0] - center[0], spot[1] - center[1]];
    let far = across.hypot(down);
    if across.abs() < far * 0.3 {
        [0., down.signum()]
    } else {
        [across / far, down / far / 2.]
    }
}

/// A text by a point: the point, and which way from it the text is.
struct Label {
    said: String,
    spot: [f64; 2],
    way: [f64; 2],
    look: Look,
}

struct Key {
    name: String,
    line: Option<String>,
    mark: Option<Mark>,
}

/// What is at the points of a series.
#[derive(Clone)]
struct Mark {
    size: f64,
    shape: &'static str,
    paint: String,
}

/// Cuts a place as deep as `deep` off `edges` at `side`.
fn cut(edges: &mut Edges, side: usize, deep: f64) -> [f64; 4] {
    let [left, top, right, bottom] = *edges;
    let (across, down) = (right - left, bottom - top);
    match side {
        LEFT => {
            edges[LEFT] += deep;
            [left, top, deep, down]
        }
        TOP => {
            edges[TOP] += deep;
            [left, top, across, deep]
        }
        RIGHT => {
            edges[RIGHT] -= deep;
            [right - deep, top, deep, down]
        }
        _ => {
            edges[BOTTOM] -= deep;
            [left, bottom - deep, across, deep]
        }
    }
}

/// The color that a theme has for the series `at`.
fn color_of(at: usize) -> String {
    let changes = match at / 6 {
        0 => "",
        1 => r#"<a:lumMod val="60000"/>"#,
        2 => r#"<a:lumMod val="80000"/><a:lumOff val="20000"/>"#,
        _ => r#"<a:lumMod val="80000"/>"#,
    };
    let accent = at % 6 + 1;
    format!(r#"<a:solidFill><a:schemeClr val="accent{accent}">{changes}</a:schemeClr></a:solidFill>"#)
}

fn fill_of<'a, 'i: 'a>(node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
    node.children().find(|its| its.tag_name().name().ends_with("Fill"))
}

/// `points` as a slide tells them. Nothing that is not a number is in one, for which rpptx would draw no slide at all.
fn emu(points: f64) -> f64 {
    if points.is_finite() { (points * EMU).round() } else { 0. }
}

/// The step `name` of a way for [`Canvas::path`] in `within`.
fn step(name: &str, spots: &[[f64; 2]], within: Edges) -> String {
    let mut made = format!("<a:{name}>");
    for spot in spots {
        let [x, y] = [spot[0] - within[LEFT], spot[1] - within[TOP]].map(emu);
        let _ = write!(made, r#"<a:pt x="{x}" y="{y}"/>"#);
    }
    made + "</a:" + name + ">"
}

/// The way through `spots`, straight from each to the next one.
fn through(spots: impl IntoIterator<Item = [f64; 2]>, within: Edges) -> String {
    let steps = spots.into_iter().enumerate();
    steps
        .map(|(at, spot)| step(if at == 0 { "moveTo" } else { "lnTo" }, &[spot], within))
        .collect()
}

/// The way through `spots` with no corner in it.
fn curved(spots: &[[f64; 2]], within: Edges) -> String {
    let mut steps = step("moveTo", &spots[..1], within);
    for at in 1..spots.len() {
        let near = [at.saturating_sub(2), at - 1, at, (at + 1).min(spots.len() - 1)];
        let [before, from, to, after] = near.map(|at| spots[at]);
        let one = [0, 1].map(|its| from[its] + (to[its] - before[its]) / 6.);
        let other = [0, 1].map(|its| to[its] - (after[its] - from[its]) / 6.);
        steps += &step("cubicBezTo", &[one, other, to], within);
    }
    steps
}

/// The way along a circle as wide as `far` on each side, from a turn on: 0 is the top, and 1 is there again.
fn arc(far: f64, from: f64, long: f64) -> String {
    let [far, from, long] = [
        far * EMU,
        (from - 0.25).rem_euclid(1.) * 21_600_000.,
        long * 21_600_000.,
    ];
    format!(r#"<a:arcTo wR="{far:.0}" hR="{far:.0}" stAng="{from:.0}" swAng="{long:.0}"/>"#)
}

/// The sides of `spots`, all of them within.
fn around(spots: impl IntoIterator<Item = [f64; 2]>) -> Edges {
    let none = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    spots.into_iter().fold(none, |[left, top, right, bottom], [x, y]| {
        [left.min(x), top.min(y), right.max(x), bottom.max(y)]
    })
}

/// What a chart is drawn on.
struct Canvas<'a> {
    shapes: String,
    last: &'a mut u32,
    /// What the slide calls the pictures of the chart.
    ids: HashMap<String, String>,
}

impl Canvas<'_> {
    fn copied(&self, node: Node) -> String {
        copied(node, &|id| self.ids.get(id).cloned().unwrap_or_default())
    }

    fn shape(&mut self, place: [f64; 4], turned: f64, geometry: &str, paint: &str, said: &str) {
        *self.last += 1;
        let [x, y, width, height] = place.map(emu);
        let [width, height] = [width, height].map(|side| side.max(0.));
        let turned = (turned.rem_euclid(360.) * 60_000.).round();
        let _ = write!(
            self.shapes,
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{}" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm rot="{turned}"><a:off x="{x}" y="{y}"/><a:ext cx="{width}" cy="{height}"/></a:xfrm>{geometry}{paint}</p:spPr>{said}</p:sp>"#,
            self.last
        );
    }

    fn path(&mut self, within: Edges, steps: &str, paint: &str) {
        // One with nothing but its end would be drawn as all of the place.
        if !steps.contains("<a:moveTo>") {
            return;
        }
        let [left, top, right, bottom] = within;
        let [width, height] = [right - left, bottom - top];
        let [across, down] = [width, height].map(emu);
        let geometry = format!(
            r#"<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l="0" t="0" r="r" b="b"/><a:pathLst><a:path w="{across}" h="{down}">{steps}</a:path></a:pathLst></a:custGeom>"#
        );
        self.shape([left, top, width, height], 0., &geometry, paint, "");
    }

    fn say(&mut self, said: &str, place: [f64; 4], look: &Look, placed: Placed) {
        let Placed {
            along,
            down,
            way,
            turned,
        } = placed;
        let (size, bold, italic) = (look.size * 100., u8::from(look.is_bold), u8::from(look.is_italic));
        let mut lines = String::new();
        for line in said.split('\n') {
            let _ = write!(
                lines,
                r#"<a:p><a:pPr algn="{along}"/><a:r><a:rPr sz="{size:.0}" b="{bold}" i="{italic}">{}{}</a:rPr><a:t>{}</a:t></a:r></a:p>"#,
                look.paint,
                look.fonts,
                escaped(line)
            );
        }
        let said = format!(
            r#"<p:txBody><a:bodyPr vert="{way}" wrap="square" lIns="0" tIns="0" rIns="0" bIns="0" anchor="{down}"/><a:lstStyle/>{lines}</p:txBody>"#
        );
        self.shape(place, turned, RECT, NOTHING, &said);
    }

    /// `look` after what `node` tells of the text in it.
    fn look(&self, look: &Look, node: Node) -> Look {
        let body = child(node, "txPr").or_else(|| at(node, &["tx", "rich"]));
        let told = [["p", "pPr", "defRPr"], ["p", "r", "rPr"]].map(|names| at(body?, &names));
        let mut look = look.clone();
        for its in told.into_iter().flatten() {
            look.size = number(its, "sz").map_or(look.size, |size| (size / 100.).max(1.));
            look.is_bold = its.attribute("b").map_or(look.is_bold, |its| is_on(Some(its)));
            look.is_italic = its.attribute("i").map_or(look.is_italic, |its| is_on(Some(its)));
            if let Some(fill) = fill_of(its) {
                look.paint = self.copied(fill);
            }
            let fonts = ["latin", "ea", "cs"].into_iter().filter_map(|name| child(its, name));
            let fonts: String = fonts.map(|font| self.copied(font)).collect();
            if !fonts.is_empty() {
                look.fonts = fonts;
            }
        }
        look
    }

    /// The fill and the line that the first of `looks` to have one has, or else `fill` and none.
    fn painted(&self, looks: [Option<Node>; 2], fill: &str) -> String {
        let its_fill = looks.into_iter().flatten().find_map(fill_of);
        let line = looks.into_iter().flatten().find_map(|its| child(its, "ln"));
        let fill = its_fill.map_or_else(|| fill.to_owned(), |its| self.copied(its));
        fill + &line.map(|its| self.copied(its)).unwrap_or_default()
    }

    /// How the point `at` of `series` is filled, or all of them that are not told on their own.
    fn filled(&self, plot: &Plot, series: &Series, at: Option<usize>) -> String {
        let point = at.and_then(|at| {
            let is_it = |its: &Node| val(*its, "idx").and_then(as_number) == Some(at as f64);
            children(series.node, "dPt").find(is_it)
        });
        let color = at.filter(|_| plot.varies()).unwrap_or(series.color);
        let looks = [point, Some(series.node)].map(|its| child(its?, "spPr"));
        self.painted(looks, &color_of(color))
    }

    /// The line through the points of `series`.
    fn lined(&self, series: &Series) -> String {
        let line = at(series.node, &["spPr", "ln"]);
        if let Some(line) = line.filter(|its| fill_of(*its).is_some()) {
            return self.copied(line);
        }
        let width = line.and_then(|its| number(its, "w")).unwrap_or(28_575.);
        format!(r#"<a:ln w="{width}">{}</a:ln>"#, color_of(series.color))
    }

    /// The line that `node` has: an axis, or the lines across from one.
    fn line_of(&self, node: Node) -> String {
        let line = at(node, &["spPr", "ln"]).filter(|its| fill_of(*its).is_some());
        line.map_or_else(|| FAINT.to_owned(), |its| self.copied(its))
    }

    /// What is at each point of `series`, if anything is.
    fn mark(&self, plot: &Plot, series: &Series) -> Option<Mark> {
        let its = child(series.node, "marker");
        let has_them = match plot.kind {
            Kind::Line => is_on(val(plot.node, "marker")),
            Kind::Radar => val(plot.node, "radarStyle") == Some("marker"),
            _ => plot.kind == Kind::Scatter,
        };
        let told = its.and_then(|its| val(its, "symbol"));
        if told == Some("none") || told.is_none() && !has_them {
            return None;
        }
        let shapes = ["square", "diamond", "triangle", "x", "star", "plus"];
        let shape = shapes.into_iter().find(|its| told == Some(*its)).unwrap_or("circle");
        let line = at(series.node, &["spPr", "ln"]).and_then(fill_of);
        let color = line.filter(|its| !is(*its, "noFill"));
        let color = color.map_or_else(|| color_of(series.color), |its| self.copied(its));
        let looks = its.and_then(|its| child(its, "spPr"));
        let mut paint = self.painted([looks, None], &color);
        if looks.and_then(|its| child(its, "ln")).is_none() {
            let _ = write!(paint, r#"<a:ln w="9525">{color}</a:ln>"#);
        }
        Some(Mark {
            size: its.and_then(|its| val(its, "size")).and_then(as_number).unwrap_or(5.),
            shape,
            paint,
        })
    }

    /// Puts `mark` at each of `spots`.
    fn put(&mut self, mark: &Mark, spots: impl Iterator<Item = [f64; 2]> + Clone) {
        let half = mark.size / 2.;
        let [left, top, right, bottom] = around(spots.clone());
        if left > right {
            return;
        }
        let within = [left - half, top - half, right + half, bottom + half];
        let mut steps = String::new();
        for [x, y] in spots {
            let by = |across: f64, down: f64| [x + across * half, y + down * half];
            let closed = |corners: &[[f64; 2]]| through(corners.iter().copied(), within) + "<a:close/>";
            let crossed = |one: [[f64; 2]; 2], other: [[f64; 2]; 2]| through(one, within) + &through(other, within);
            steps += &match mark.shape {
                "square" => closed(&[by(-1., -1.), by(1., -1.), by(1., 1.), by(-1., 1.)]),
                "diamond" => closed(&[by(0., -1.), by(1., 0.), by(0., 1.), by(-1., 0.)]),
                "triangle" => closed(&[by(0., -1.), by(1., 1.), by(-1., 1.)]),
                "x" | "star" => crossed([by(-1., -1.), by(1., 1.)], [by(-1., 1.), by(1., -1.)]),
                "plus" => crossed([by(-1., 0.), by(1., 0.)], [by(0., -1.), by(0., 1.)]),
                _ => through([by(0., -1.)], within) + &arc(half, 0., 1.) + "<a:close/>",
            };
        }
        self.path(within, &steps, &mark.paint);
    }

    /// Draws the chart that `space` is, or as much as there is before what is not drawn here.
    fn draw(&mut self, space: Node, [width, height]: [f64; 2]) -> Option<()> {
        let chart = child(space, "chart")?;
        let area = child(chart, "plotArea")?;
        let plots = area.children().filter(|its| its.tag_name().name().ends_with("Chart"));
        let plots: Vec<Plot> = plots.map(Plot::of).collect::<Option<_>>()?;
        let series: Vec<&Series> = plots.iter().flat_map(|plot| &plot.series).collect();
        if !series.iter().any(|its| its.values.iter().any(Option::is_some)) {
            return None;
        }

        if let Some(its) = child(space, "spPr") {
            let paint = self.painted([Some(its), None], "<a:noFill/>");
            self.shape([0., 0., width, height], 0., RECT, &paint, "");
        }
        let look = self.look(&Look::default(), space);
        let mut inside = [6., 6., width - 6., height - 6.];

        let title = child(chart, "title");
        let its = title.and_then(|its| child(its, "tx")).map(told);
        let of_series = || {
            let has_one = series.len() == 1 && !is_on(val(chart, "autoTitleDeleted"));
            has_one.then(|| series[0].name.clone())
        };
        if let Some(said) = its.or_else(of_series).filter(|its| !its.trim().is_empty()) {
            let larger = Look {
                size: look.size * 1.2,
                ..look.clone()
            };
            let look = title.map_or(larger.clone(), |its| self.look(&larger, its));
            let mut over = inside;
            let is_over = is_on(title.and_then(|its| val(its, "overlay")));
            let deep = look.high_in(&said, inside[RIGHT] - inside[LEFT], height * 0.4) + 4.;
            let place = cut(if is_over { &mut over } else { &mut inside }, TOP, deep);
            self.say(&said, place, &look, Placed::default());
        }

        if let Some(legend) = child(chart, "legend") {
            let keys = self.keys(&plots, legend);
            self.legend(legend, &keys, &look, &mut inside);
        }

        let round = plots.iter().find(|plot| matches!(plot.kind, Kind::Pie | Kind::Radar));
        match round {
            Some(plot) if plot.kind == Kind::Pie => self.pie(plot, inside, &look),
            Some(plot) => self.radar(plot, area, inside, &look),
            None => self.on_axes(&plots, area, inside, &look),
        }
        Some(())
    }

    /// What `legend` tells.
    fn keys(&self, plots: &[Plot], legend: Node) -> Vec<Key> {
        let mut keys = Vec::new();
        for plot in plots {
            let of_color = |name: &str, paint: String| Key {
                name: name.to_owned(),
                line: None,
                mark: Some(Mark {
                    size: 0.,
                    shape: "square",
                    paint,
                }),
            };
            if plot.varies()
                && let Some(series) = plot.series.first()
            {
                let names = plot.names(None);
                let names = names.iter().enumerate();
                keys.extend(names.map(|(at, name)| of_color(name, self.filled(plot, series, Some(at)))));
                continue;
            }
            let is_filled = match plot.kind {
                Kind::Line | Kind::Scatter => false,
                Kind::Radar => val(plot.node, "radarStyle") == Some("filled"),
                _ => true,
            };
            keys.extend(plot.series.iter().map(|series| {
                if is_filled {
                    return of_color(&series.name, self.filled(plot, series, None));
                }
                Key {
                    name: series.name.clone(),
                    line: Some(self.lined(series)),
                    mark: self.mark(plot, series),
                }
            }));
        }
        let left_out: Vec<f64> = children(legend, "legendEntry")
            .filter(|its| is_on(val(*its, "delete")))
            .filter_map(|its| val(its, "idx").and_then(as_number))
            .collect();
        let mut at = -1.;
        keys.retain(|_| {
            at += 1.;
            !left_out.contains(&at)
        });
        keys
    }

    fn legend(&mut self, legend: Node, keys: &[Key], look: &Look, inside: &mut Edges) {
        if keys.is_empty() {
            return;
        }
        let side = match val(legend, "legendPos") {
            Some("l") => LEFT,
            Some("t") => TOP,
            Some("b") => BOTTOM,
            _ => RIGHT,
        };
        let mut look = self.look(look, legend);
        let [across, down] = [inside[RIGHT] - inside[LEFT], inside[BOTTOM] - inside[TOP]];
        let is_across = matches!(side, TOP | BOTTOM);
        let room = if is_across { across } else { across * 0.45 };
        let widest = |look: &Look| keys.iter().map(|key| look.long(&key.name)).fold(0., f64::max) + look.size * 3.;
        // Names too long for their place, or too many of them, are smaller.
        let fits = room / widest(&look);
        let fits = if is_across {
            fits
        } else {
            fits.min(down / (keys.len() as f64 * look.size * 1.5))
        };
        look.size = (look.size * fits.clamp(0.4, 1.)).max(1.);

        let wide = |key: &Key| look.long(&key.name) + look.size * 3.;
        let mut rows: Vec<(f64, Vec<&Key>)> = Vec::new();
        for key in keys {
            match rows.last_mut().filter(|_| is_across) {
                Some((long, row)) if *long + wide(key) <= across => {
                    *long += wide(key);
                    row.push(key);
                }
                _ => rows.push((wide(key), vec![key])),
            }
        }
        let row = look.size * 1.5;
        let deep = if is_across {
            row * rows.len() as f64
        } else {
            widest(&look)
        };
        let mut over = *inside;
        let edges = if is_on(val(legend, "overlay")) {
            &mut over
        } else {
            inside
        };
        let [left, top, width, height] = cut(edges, side, deep + 4.);
        let is_at_top = val(legend, "legendPos") == Some("tr");
        let middle = top + (height - row * rows.len() as f64) / 2.;
        let mut y = if is_at_top { top } else { middle } + row / 2.;
        for (long, keys) in rows {
            let mut x = left + if is_across { (width - long) / 2. } else { 4. };
            for key in keys {
                let long = look.size * 1.8;
                if let Some(line) = &key.line {
                    let within = [x, y - 1., x + long, y + 1.];
                    self.path(within, &through([[x, y], [x + long, y]], within), line);
                }
                if let Some(mark) = &key.mark {
                    let size = if key.line.is_some() { mark.size } else { look.size * 0.6 };
                    let mark = Mark { size, ..mark.clone() };
                    self.put(&mark, [[x + long / 2., y]].into_iter());
                }
                let name = [
                    x + long + look.size * 0.3,
                    y - row / 2.,
                    look.long(&key.name) * 1.5,
                    row,
                ];
                let placed = Placed {
                    along: "l",
                    ..Placed::default()
                };
                self.say(&key.name, name, &look, placed);
                x += wide(key);
            }
            y += row;
        }
    }

    /// What is told by the point `at` of `series`, if anything is, how it looks and where it is to be. `share` is that of
    /// the point in all of them, for a pie.
    fn told_by<'a>(
        &self,
        plot: &Plot<'a, '_>,
        series: &Series<'a, '_>,
        (at, name): (usize, &str),
        share: Option<f64>,
        look: &Look,
    ) -> Option<(String, Look, Option<&'a str>)> {
        if at >= MOST_LABELS {
            return None;
        }
        let all = child(series.node, "dLbls").or_else(|| child(plot.node, "dLbls"))?;
        let is_it = |its: &Node| val(*its, "idx").and_then(as_number) == Some(at as f64);
        let own = children(all, "dLbl").find(is_it);
        let told = |what: &str| own.and_then(|its| val(its, what)).or_else(|| val(all, what));
        if is_on(told("delete")) {
            return None;
        }
        let mut look = self.look(look, all);
        if let Some(own) = own {
            look = self.look(&look, own);
        }
        let place = told("dLblPos");
        let format = [own, Some(all)]
            .into_iter()
            .flatten()
            .find_map(|its| child(its, "numFmt"));
        let format = format.filter(|its| !is_on(its.attribute("sourceLinked")));
        let format = format.and_then(|its| its.attribute("formatCode"));
        let value = || {
            let value = series.values.get(at).copied().flatten()?;
            // That of the shares, if both are told.
            let format = format.filter(|its| share.is_none() || !its.contains('%'));
            let format = format.or(series.formats.get(&at).copied());
            let up = plot.node.parent().and_then(|area| plot.axes(area)[1]);
            Some(written(value / plot.unit_on(up), format.unwrap_or(series.format)))
        };
        let share = || Some(written(share?, format.filter(|its| its.contains('%')).unwrap_or("0%")));
        if let Some(said) = own.and_then(|its| child(its, "tx")) {
            let field = |kind: &str| match kind {
                "SERIESNAME" => Some(series.name.clone()),
                "CATEGORYNAME" | "XVALUE" => Some(name.to_owned()),
                "VALUE" | "YVALUE" => value(),
                "PERCENTAGE" => share(),
                "CELLRANGE" => {
                    let range = series.node.descendants().find(|its| is(*its, "datalabelsRange"));
                    let (cells, _) = kept(range?)?;
                    Some(cells.get(at).copied().flatten().unwrap_or_default().to_owned())
                }
                _ => None,
            };
            return Some((told_with(said, &field), look, place));
        }
        let mut said = Vec::new();
        if is_on(told("showSerName")) {
            said.push(series.name.clone());
        }
        if is_on(told("showCatName")) {
            said.push(name.to_owned());
        }
        if is_on(told("showVal")) {
            said.push(value()?);
        }
        if is_on(told("showPercent")) {
            said.extend(share());
        }
        let between = child(all, "separator").and_then(|its| its.text()).unwrap_or(", ");
        (!said.is_empty()).then(|| (said.join(between), look, place))
    }

    fn label(&mut self, label: &Label) {
        let [x, y] = label.spot;
        let high = label.look.high(&label.said);
        // With room for letters wider than most.
        let wide = label.look.long(&label.said) * 1.5 + 4.;
        let gap = 3.;
        let (left, along) = match label.way[0] {
            way if way > 0. => (x + gap, "l"),
            way if way < 0. => (x - gap - wide, "r"),
            _ => (x - wide / 2., "ctr"),
        };
        let top = y - high / 2. + label.way[1] * (high / 2. + gap);
        let placed = Placed {
            along,
            ..Placed::default()
        };
        self.say(&label.said, [left, top, wide, high], &label.look, placed);
    }

    fn pie(&mut self, plot: &Plot, inside: Edges, look: &Look) {
        let is_ring = is(plot.node, "doughnutChart");
        let names = plot.names(None);
        // A pie is of the first series alone.
        let rings = if is_ring {
            plot.series.len()
        } else {
            plot.series.len().min(1)
        };
        let shares = |series: &Series| {
            let values: Vec<f64> = series.values.iter().map(|its| its.unwrap_or(0.).max(0.)).collect();
            let all = values.iter().sum::<f64>().max(f64::MIN_POSITIVE);
            values.into_iter().map(|its| its / all).collect::<Vec<_>>()
        };
        let mut slices = Vec::new();
        for (ring, series) in plot.series[..rings].iter().enumerate() {
            let mut turn = val(plot.node, "firstSliceAng").and_then(as_number).unwrap_or(0.) / 360.;
            for (at, share) in shares(series).into_iter().enumerate().filter(|its| its.1 > 0.) {
                let name = names.get(at).map_or("", String::as_str);
                let told = self.told_by(plot, series, (at, name), Some(share), look);
                slices.push((ring as f64, self.filled(plot, series, Some(at)), turn, share, told));
                turn += share;
            }
        }
        // By a slice too thin for what is told by it, or where the chart has them, that is outside.
        let is_outside = |place: Option<&str>, share: f64| {
            !is_ring && (place == Some("outEnd") || matches!(place, None | Some("bestFit")) && share < 0.08)
        };
        let any_outside = (slices.iter()).any(|its| its.4.as_ref().is_some_and(|told| is_outside(told.2, its.3)));

        let [left, top, right, bottom] = inside;
        let center = [(left + right) / 2., (top + bottom) / 2.];
        let radius = (right - left).min(bottom - top) / 2. * if any_outside { 0.8 } else { 0.95 };
        let radius = radius.max(5.);
        let within = around([[-radius; 2], [radius; 2]].map(|by| [center[0] + by[0], center[1] + by[1]]));
        let hole = val(plot.node, "holeSize").and_then(as_number).unwrap_or(50.);
        let hole = if is_ring { hole.clamp(1., 90.) / 100. } else { 0. };
        let deep = radius * (1. - hole) / rings as f64;
        let on = |turn: f64, far: f64| {
            let angle = (turn - 0.25) * TAU;
            [center[0] + angle.cos() * far, center[1] + angle.sin() * far]
        };
        let mut labels = Vec::new();
        for (ring, paint, turn, share, told) in slices {
            let near = radius * hole + deep * ring;
            let far = near + deep;
            // A whole circle would end where it begins.
            let long = share.min(0.9999);
            let mut steps = step("moveTo", &[on(turn, far)], within) + &arc(far, turn, long);
            if is_ring {
                steps += &step("lnTo", &[on(turn + long, near)], within);
                steps += &arc(near, turn + long, -long);
            } else {
                steps += &step("lnTo", &[center], within);
            }
            self.path(within, &(steps + "<a:close/>"), &paint);

            let Some((said, look, place)) = told else {
                continue;
            };
            let middle = turn + share / 2.;
            let (spot, way) = if is_ring {
                (on(middle, (near + far) / 2.), [0.; 2])
            } else if is_outside(place, share) {
                (on(middle, far), away(on(middle, far), center))
            } else {
                (
                    on(middle, far * if place == Some("inEnd") { 0.8 } else { 0.62 }),
                    [0.; 2],
                )
            };
            labels.push(Label { said, spot, way, look });
        }
        for label in &labels {
            self.label(label);
        }
    }

    fn radar<'a, 'i: 'a>(&mut self, plot: &Plot<'a, 'i>, area: Node<'a, 'i>, inside: Edges, look: &Look) {
        let names = plot.names(None);
        let [axis, up] = plot.axes(area);
        let of_names = axis.map_or(look.clone(), |its| self.look(look, its));
        let of_values = up.map_or(look.clone(), |its| self.look(look, its));
        let [left, top, right, bottom] = inside;
        let center = [(left + right) / 2., (top + bottom) / 2.];
        let radius = ((right - left).min(bottom - top) / 2. - of_names.size * 2.).max(5.);
        let within = around([[-radius; 2], [radius; 2]].map(|by| [center[0] + by[0], center[1] + by[1]]));
        let ends = ends(plot.reach());
        let scale = Scale::of(up, ends, (radius / of_values.size / 1.5).max(2.), false);
        let as_far = |at: usize, far: f64| {
            let angle = (at as f64 / names.len() as f64 - 0.25) * TAU;
            [center[0] + angle.cos() * far, center[1] + angle.sin() * far]
        };
        let on = |at: usize, value: f64| as_far(at, scale.at(value) * radius);
        let steps = scale.steps();
        if let Some(lines) = up.and_then(|its| child(its, "majorGridlines")) {
            let ring = |step: &f64| through((0..names.len()).map(|at| on(at, *step)), within) + "<a:close/>";
            let rings: String = steps.iter().map(ring).collect();
            let line = self.line_of(lines);
            self.path(within, &rings, &line);
        }

        let is_filled = val(plot.node, "radarStyle") == Some("filled");
        for (series, spans) in plot.series.iter().zip(plot.spans()) {
            let spots = spans
                .iter()
                .enumerate()
                .filter_map(|(at, its)| Some(on(at, (*its)?[1])));
            let steps = through(spots.clone(), within) + "<a:close/>";
            let paint = if is_filled {
                self.filled(plot, series, None)
            } else {
                self.lined(series)
            };
            self.path(within, &steps, &paint);
            if let Some(mark) = self.mark(plot, series) {
                self.put(&mark, spots);
            }
        }

        for (at, name) in names.iter().enumerate().take(MOST_LABELS) {
            let spot = as_far(at, radius);
            self.label(&Label {
                said: name.clone(),
                spot,
                way: away(spot, center),
                look: of_names.clone(),
            });
        }
        let has_values = up.is_some_and(|its| !is_on(val(its, "delete")) && val(its, "tickLblPos") != Some("none"));
        let format = format_of(up)
            .or(plot.series.first().map(|its| its.format))
            .unwrap_or("General");
        let unit = plot.unit_on(up);
        for step in steps.into_iter().filter(|_| has_values) {
            self.label(&Label {
                said: written(step / unit, format),
                spot: on(0, step),
                way: [-1., 0.],
                look: of_values.clone(),
            });
        }
    }

    fn on_axes<'a, 'i: 'a>(&mut self, plots: &[Plot<'a, 'i>], area: Node<'a, 'i>, mut inside: Edges, look: &Look) {
        let is_lying = plots.iter().any(Plot::is_lying);
        let axes: Vec<_> = plots.iter().map(|plot| plot.axes(area)).collect();
        let sized = |axis: Option<Node>| axis.map_or(look.clone(), |its| self.look(look, its));
        let how = |axis: Option<Node>, plot: &Plot, is_up: bool| {
            let of_table = if plot.is_of_shares() {
                "0%"
            } else {
                plot.series.first().map_or("General", |its| its.format)
            };
            format_of(axis)
                .unwrap_or(if is_up { of_table } else { "General" })
                .to_owned()
        };
        let scale = |axis: Option<Node>, plot: &Plot, is_up: bool, values: Vec<f64>| {
            let look = sized(axis);
            let ends = ends(values);
            let room = if is_up != is_lying {
                (inside[BOTTOM] - inside[TOP]) * 0.8 / look.size / 2.2
            } else {
                let unit = plot.unit_on(axis);
                let long = ends.map(|end| look.long(&written(end / unit, &how(axis, plot, is_up))));
                (inside[RIGHT] - inside[LEFT]) * 0.8 / (long[0].max(long[1]) + look.size * 2.)
            };
            Scale::of(axis, ends, room.max(2.), is_up && plot.is_of_shares())
        };
        let on_one = |its: Option<Node>| {
            let on_it = plots.iter().zip(&axes).filter(move |(_, axes)| axes[1] == its);
            on_it.flat_map(|(plot, _)| plot.reach()).collect::<Vec<f64>>()
        };
        let ups: Vec<Scale> = (plots.iter().zip(&axes))
            .map(|(plot, axes)| scale(axes[1], plot, true, on_one(axes[1])))
            .collect();

        let in_a_row = plots.iter().zip(&axes).filter(|(plot, _)| plot.kind != Kind::Scatter);
        let names = in_a_row.map(|(plot, axes)| plot.names(format_of(axes[0])));
        let names = names.rev().max_by_key(Vec::len).unwrap_or_default();
        let is_at_ends = |its: Option<Node>| its.and_then(|its| val(its, "crossBetween")) == Some("midCat");
        let is_between = plots.iter().any(|its| its.kind == Kind::Bar) || !axes.iter().any(|its| is_at_ends(its[1]));
        let alongs: Vec<Along> = (plots.iter().zip(&axes))
            .map(|(plot, axes)| {
                if plot.kind != Kind::Scatter {
                    return Along::of(axes[0], plot.days(axes[0]), names.len(), is_between);
                }
                let values = plot.series.iter().flat_map(|its| plot.along(its)).flatten();
                Along {
                    scale: Some(scale(axes[0], plot, false, values.collect())),
                    spots: Vec::new(),
                    each: 0.,
                }
            })
            .collect();

        let mut shown: Vec<Axis> = Vec::new();
        for (at, plot) in plots.iter().enumerate() {
            for is_up in [false, true] {
                let Some(node) = axes[at][usize::from(is_up)] else {
                    continue;
                };
                if is_on(val(node, "delete")) || shown.iter().any(|its| its.node == node) {
                    continue;
                }
                let (along, up) = (&alongs[at], &ups[at]);
                let place = val(node, "tickLblPos");
                let is_far = matches!(val(node, "axPos"), Some("r" | "t"));
                let side = match (is_up != is_lying, is_far != (place == Some("high"))) {
                    (true, false) => LEFT,
                    (true, true) => RIGHT,
                    (false, false) => BOTTOM,
                    (false, true) => TOP,
                };
                let line = if is_up {
                    let across = along
                        .scale
                        .as_ref()
                        .map_or(f64::from(is_far), |its| crossing(node, its));
                    [[across, 0.], [across, 1.]]
                } else {
                    let across = crossing(node, up);
                    [[0., across], [1., across]]
                };
                let (format, unit) = (how(Some(node), plot, is_up), plot.unit_on(Some(node)));
                let scale = if is_up { Some(up) } else { along.scale.as_ref() };
                let mut told: Vec<(f64, String)> = match scale {
                    Some(its) => its
                        .steps()
                        .into_iter()
                        .map(|step| (its.at(step), written(step / unit, &format)))
                        .collect(),
                    None => along.spots.iter().copied().zip(names.iter().cloned()).collect(),
                };
                let skipped = val(node, "tickLblSkip")
                    .and_then(|its| its.parse::<usize>().ok())
                    .unwrap_or(1)
                    .max(1);
                let mut at = 0..;
                told.retain(|_| place != Some("none") && at.next().is_some_and(|at: usize| at % skipped == 0));
                shown.push(Axis {
                    node,
                    side,
                    line,
                    look: sized(Some(node)),
                    names: told,
                    each: scale.map_or(along.each.abs(), Scale::each) * skipped as f64,
                    may_turn: scale.is_none(),
                });
            }
        }

        // Those at the left and the right are first: what is left between them is for those above and below.
        shown.sort_by_key(|its| matches!(its.side, TOP | BOTTOM));
        let mut titles = Vec::new();
        let mut told = Vec::new();
        for axis in &shown {
            let is_upright = matches!(axis.side, LEFT | RIGHT);
            let title = child(axis.node, "title").and_then(|its| Some((its, self::told(child(its, "tx")?))));
            let unit = at(axis.node, &["dispUnits", "dispUnitsLbl"]).zip(unit_of(Some(axis.node)));
            let unit = unit.map(|(its, (_, name))| (its, child(its, "tx").map_or(name, self::told)));
            for (title, said) in [title, unit].into_iter().flatten() {
                if said.trim().is_empty() {
                    continue;
                }
                let look = self.look(&axis.look, title);
                let body = at(title, &["tx", "rich", "bodyPr"]).or_else(|| at(title, &["txPr", "bodyPr"]));
                let way = match body.and_then(|its| its.attribute("vert")) {
                    Some("eaVert" | "wordArtVertRtl") => "eaVert",
                    _ if !is_upright || body.and_then(|its| number(its, "rot")) == Some(0.) => "horz",
                    _ => "vert270",
                };
                let [across, down] = [inside[RIGHT] - inside[LEFT], inside[BOTTOM] - inside[TOP]];
                let deep = if is_upright && way == "horz" {
                    (look.long(&said) * 1.1).min(across * 0.3)
                } else if is_upright {
                    look.high_in(&said, down, across * 0.3)
                } else {
                    look.high_in(&said, across, down * 0.3)
                };
                titles.push((is_upright, cut(&mut inside, axis.side, deep + 4.), said, look, way));
            }

            let look = &axis.look;
            let [across, down] = [inside[RIGHT] - inside[LEFT], inside[BOTTOM] - inside[TOP]];
            let widest = axis.names.iter().map(|its| look.long(&its.1)).fold(0., f64::max);
            if widest == 0. {
                continue;
            }
            let slot = (axis.each * if is_upright { down } else { across }).max(0.01);
            let rows = axis.names.iter().map(|its| look.rows(&its.1, slot * 0.9));
            let rows = rows.reduce(|most, its| Some(most?.max(its?))).flatten();
            let turned = at(axis.node, &["txPr", "bodyPr"]).and_then(|its| number(its, "rot"));
            // One larger than a right angle is for the program to choose.
            let is_told = turned.is_some_and(|its| its != 0. && its.abs() <= 5_400_000.);
            let is_slanted = !is_upright && axis.may_turn && (is_told || rows.is_none_or(|rows| rows > 3));
            let (each, deep) = if is_upright {
                (look.size * 1.2, (widest * 1.1).min(across * 0.35))
            } else if is_slanted {
                (look.size * 1.4, widest.min(down * 0.35) * 0.71 + look.size)
            } else if axis.may_turn {
                (0., rows.unwrap_or(1) as f64 * look.size * 1.3)
            } else {
                (widest * 1.1 + look.size, look.size * 1.3)
            };
            let every = (each / slot).ceil().max(1.) as usize;
            let place = cut(&mut inside, axis.side, deep + 5.);
            told.push((axis, place, every, slot * every as f64, is_slanted));
        }
        inside[RIGHT] = inside[RIGHT].max(inside[LEFT] + 1.);
        inside[BOTTOM] = inside[BOTTOM].max(inside[TOP] + 1.);
        let [left, top, right, bottom] = inside;
        let field = Field { inside, is_lying };

        if let Some(its) = child(area, "spPr") {
            let paint = self.painted([Some(its), None], "<a:noFill/>");
            self.shape([left, top, right - left, bottom - top], 0., RECT, &paint, "");
        }
        for (is_up, at) in (0..plots.len()).flat_map(|at| [(false, at), (true, at)]) {
            let axis = axes[at][usize::from(is_up)];
            let is_first = !axes[..at].iter().any(|its| its[usize::from(is_up)] == axis);
            let Some(lines) = axis.filter(|_| is_first).and_then(|its| child(its, "majorGridlines")) else {
                continue;
            };
            let along = &alongs[at];
            let scale = if is_up { Some(&ups[at]) } else { along.scale.as_ref() };
            let spots: Vec<f64> = match scale {
                Some(scale) => scale.steps().into_iter().map(|step| scale.at(step)).collect(),
                // Between the points, unless they are at the ends.
                None => {
                    let half = if is_between { along.each / 2. } else { 0. };
                    along.spots.iter().map(|spot| spot + half).collect()
                }
            };
            let across = |spot: f64| {
                let ends = [0., 1.].map(|end| {
                    if is_up {
                        field.spot(end, spot)
                    } else {
                        field.spot(spot, end)
                    }
                });
                through(ends, inside)
            };
            let steps: String = spots.into_iter().filter(|its| *its < 1.0001).map(across).collect();
            let line = self.line_of(lines);
            self.path(inside, &steps, &line);
        }

        let blanks = area.parent().and_then(|its| val(its, "dispBlanksAs")).unwrap_or("gap");
        let mut labels = Vec::new();
        for (at, plot) in plots.iter().enumerate() {
            let on = On {
                field: &field,
                along: &alongs[at],
                up: &ups[at],
                names: &names,
                look,
            };
            match plot.kind {
                Kind::Bar => self.bars(plot, &on, &mut labels),
                Kind::Area => self.areas(plot, &on, &mut labels),
                _ => self.lines(plot, &on, blanks, &mut labels),
            }
        }

        for axis in &shown {
            let line = self.line_of(axis.node);
            let steps = through(axis.line.map(|[along, up]| field.spot(along, up)), inside);
            self.path(inside, &steps, &line);
        }
        for (axis, place, every, wide, is_slanted) in told {
            for (spot, name) in axis.names.iter().step_by(every).filter(|its| !its.1.is_empty()) {
                let look = &axis.look;
                let [x, y, width, height] = place;
                let (place, placed) = match axis.side {
                    LEFT | RIGHT => {
                        let middle = bottom - spot * (bottom - top);
                        let (x, along) = if axis.side == LEFT { (x, "r") } else { (x + 5., "l") };
                        let placed = Placed {
                            along,
                            ..Placed::default()
                        };
                        ([x, middle - wide / 2., width - 5., wide], placed)
                    }
                    _ if is_slanted => {
                        let long = ((height - 5. - look.size) / 0.71).max(look.size);
                        let far = long * 0.355;
                        let middle = left + spot * (right - left);
                        let is_below = axis.side == BOTTOM;
                        let center = if is_below {
                            [middle - far, y + 5. + far]
                        } else {
                            [middle + far, y + height - 5. - far]
                        };
                        let high = look.size * 1.3;
                        let placed = Placed {
                            along: if is_below { "r" } else { "l" },
                            turned: -45.,
                            ..Placed::default()
                        };
                        ([center[0] - long / 2., center[1] - high / 2., long, high], placed)
                    }
                    side => {
                        let middle = left + spot * (right - left);
                        let (y, down) = if side == BOTTOM { (y + 5., "t") } else { (y, "b") };
                        let placed = Placed {
                            down,
                            ..Placed::default()
                        };
                        ([middle - wide / 2., y, wide, height - 5.], placed)
                    }
                };
                self.say(name, place, look, placed);
            }
        }
        for (is_upright, [x, y, width, height], said, look, way) in titles {
            // By the middle of what is left, and not of what there was.
            let place = if is_upright {
                [x, top, width, bottom - top]
            } else {
                [left, y, right - left, height]
            };
            let placed = Placed {
                way,
                ..Placed::default()
            };
            self.say(&said, place, &look, placed);
        }
        for label in &labels {
            self.label(label);
        }
    }

    fn bars(&mut self, plot: &Plot, on: &On, labels: &mut Vec<Label>) {
        let told = |name: &str, or: f64| val(plot.node, name).and_then(as_number).unwrap_or(or) / 100.;
        let over = told("overlap", if plot.is_stacked() { 100. } else { 0. }).clamp(-1., 1.);
        let gap = told("gapWidth", 150.).max(0.);
        let count = plot.series.len() as f64;
        let all = count - (count - 1.) * over;
        let wide = on.along.each / (all + gap);
        for (nth, (series, spans)) in plot.series.iter().zip(plot.spans()).enumerate() {
            // One way for all of them that look the same, but for a gradient, which each has the whole of.
            let mut paints: Vec<(String, Vec<Edges>)> = Vec::new();
            for (at, (span, middle)) in spans.iter().zip(&on.along.spots).enumerate() {
                let Some([from, to]) = *span else {
                    continue;
                };
                let start = middle + wide * (nth as f64 * (1. - over) - all / 2.);
                let bar = around([on.spot(start, from), on.spot(start + wide, to)]);
                let paint = self.filled(plot, series, Some(at));
                match paints
                    .last_mut()
                    .filter(|its| its.0 == paint && paint.starts_with("<a:solidFill"))
                {
                    _ if (bar[RIGHT] - bar[LEFT]).min(bar[BOTTOM] - bar[TOP]) < 0.01 => {}
                    Some((_, bars)) => bars.push(bar),
                    None => paints.push((paint, vec![bar])),
                }

                let name = on.names.get(at).map_or("", String::as_str);
                let Some((said, look, place)) = self.told_by(plot, series, (at, name), None, on.look) else {
                    continue;
                };
                let [root, tip] = [from, to].map(|its| on.spot(start + wide / 2., its));
                let side = if to < from { -1. } else { 1. } * if on.up.is_back { -1. } else { 1. };
                let way = if on.field.is_lying { [side, 0.] } else { [0., -side] };
                let (spot, way) = match place.unwrap_or(if plot.is_stacked() { "ctr" } else { "outEnd" }) {
                    "ctr" => ([0, 1].map(|its| (root[its] + tip[its]) / 2.), [0.; 2]),
                    "inEnd" => (tip, way.map(|its| -its)),
                    "inBase" => (root, way),
                    _ => (tip, way),
                };
                labels.push(Label { said, spot, way, look });
            }
            for (paint, bars) in paints {
                let within = around(
                    bars.iter()
                        .flat_map(|its| [[its[LEFT], its[TOP]], [its[RIGHT], its[BOTTOM]]]),
                );
                let bar = |[left, top, right, bottom]: Edges| {
                    let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
                    through(corners, within) + "<a:close/>"
                };
                let steps: String = bars.into_iter().map(bar).collect();
                self.path(within, &steps, &paint);
            }
        }
    }

    fn areas(&mut self, plot: &Plot, on: &On, labels: &mut Vec<Label>) {
        for (series, spans) in plot.series.iter().zip(plot.spans()) {
            let spot = |at: usize, end: usize| Some(on.spot(*on.along.spots.get(at)?, (*spans.get(at)?)?[end]));
            let over = (0..spans.len()).filter_map(|at| spot(at, 1));
            let under = (0..spans.len()).rev().filter_map(|at| spot(at, 0));
            let within = on.field.inside;
            let paint = self.filled(plot, series, None);
            self.path(within, &(through(over.chain(under), within) + "<a:close/>"), &paint);
            for at in 0..spans.len().min(MOST_LABELS) {
                let name = on.names.get(at).map_or("", String::as_str);
                let told = self.told_by(plot, series, (at, name), None, on.look);
                if let Some(((said, look, _), (over, under))) = told.zip(spot(at, 1).zip(spot(at, 0))) {
                    let spot = [0, 1].map(|its| (over[its] + under[its]) / 2.);
                    labels.push(Label {
                        said,
                        spot,
                        way: [0.; 2],
                        look,
                    });
                }
            }
        }
    }

    /// The lines of a chart of those, or of one of points by two numbers.
    fn lines(&mut self, plot: &Plot, on: &On, blanks: &str, labels: &mut Vec<Label>) {
        for (series, spans) in plot.series.iter().zip(plot.spans()) {
            let along = plot.along(series);
            let of_numbers = child(series.node, "xVal").and_then(kept).and_then(|its| its.1);
            // A point by two numbers is called by the first of them.
            let name = |at: usize| match (&on.along.scale, along.get(at)) {
                (Some(_), Some(Some(its))) => written(*its, of_numbers.unwrap_or("General")),
                _ => on.names.get(at).cloned().unwrap_or_default(),
            };
            let spot = |at: usize| {
                let along = match &on.along.scale {
                    Some(scale) => scale.at((*along.get(at)?)?),
                    None => *on.along.spots.get(at)?,
                };
                let value = spans[at].map(|its| its[1]).or((blanks == "zero").then_some(0.))?;
                Some(on.spot(along, value))
            };
            let spots: Vec<Option<[f64; 2]>> = (0..spans.len()).map(spot).collect();
            let within = on.field.inside;
            let is_smooth = is_on(val(series.node, "smooth"));
            let mut steps = String::new();
            let whole: Vec<_> = spots
                .iter()
                .filter(|its| its.is_some() || blanks != "span")
                .copied()
                .collect();
            for run in whole.split(Option::is_none).filter(|run| run.len() > 1) {
                let run: Vec<[f64; 2]> = run.iter().copied().flatten().collect();
                steps += &if is_smooth {
                    curved(&run, within)
                } else {
                    through(run, within)
                };
            }
            if !steps.is_empty() && val(plot.node, "scatterStyle") != Some("marker") {
                let line = self.lined(series);
                self.path(within, &steps, &line);
            }
            if let Some(mark) = self.mark(plot, series) {
                self.put(&mark, spots.iter().copied().flatten());
            }
            for (at, spot) in spots.iter().enumerate().take(MOST_LABELS) {
                let told = self.told_by(plot, series, (at, &name(at)), None, on.look);
                let Some(((said, look, place), spot)) = told.zip(*spot) else {
                    continue;
                };
                let way = match place {
                    Some("t") => [0., -1.],
                    Some("b") => [0., 1.],
                    Some("l") => [-1., 0.],
                    Some("ctr") => [0.; 2],
                    _ => [1., 0.],
                };
                labels.push(Label { said, spot, way, look });
            }
        }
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
            (1_234_567., "#,##0", "1,234,567"),
            (0.256, "0.0%", "25.6%"),
            (46_357., "yyyy/m/d", "2026/12/1"),
            (45_351., "m\"月\"d\"日\"(aaa)", "2月29日(木)"),
            (45_352., "[$-409]mmm\\-yy;@", "Mar-24"),
            (46_357., "[$-411]ggge\"年\"m\"月\"d\"日\"", "2026年12月1日"),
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
            (46_357., "e\"年\"", "2026年"),
            (-1.5, "[h]\"時間\"", "-36時間"),
            (0., "#,##0;-#,##0;\"-\"", "-"),
            (-0.1, "[>0]\"▲\"0.0%;\"▼\"0.0%", "▼10.0%"),
            (25., "General\"件\"", "25件"),
            (-3., "\\+General;[Red]\"▲\"General", "▲3"),
        ] {
            assert_eq!(written(value, format), its, "{value} {format}");
        }
    }

    #[test]
    fn an_axis_has_a_place_for_all_of_its_values() {
        for (ends, its, steps) in [
            ([3., 17.], [0., 20.], 5),
            ([97., 103.], [96., 104.], 5),
            ([-4., 8.], [-5., 10.], 4),
            ([0., 0.], [0., 1.2], 7),
            // Of a chart without a number in it.
            ([f64::INFINITY, f64::NEG_INFINITY], [0., 1.2], 7),
        ] {
            let scale = Scale::of(None, ends, 6., false);
            let is_near = |is: f64, its: f64| (is - its).abs() < 1e-6;
            assert!(
                is_near(scale.ends[0], its[0]) && is_near(scale.ends[1], its[1]),
                "{ends:?}: {:?}",
                scale.ends
            );
            assert_eq!(scale.steps().len(), steps, "{ends:?}: {:?}", scale.steps());
        }
    }
}

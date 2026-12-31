// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The charts on a slide, as the shapes that draw them. Those rpptx draws are not told apart from one another: each slice
//! of a pie is of one color, the titles are left out, the names of what is along an axis run into one another; and one
//! with a gradient in it is 「Unsupported chart」.

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::TAU;
use std::fmt::Write;
use std::iter::once;

use gasho_gpui::i18n;
use oxml_layout::font::WHOLE;
use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::colors::Colors;
use super::drawings;
use super::numbers::written;
use super::xml::{
    R, at, brought, called, child, children, copied, escaped, from_theme, in_place_of, is, is_on, is_set, number,
    one_of, scale_of, text, val,
};

/// How a point is told on a slide.
const EMU: f64 = 12_700.;
/// The most points of a series that are drawn.
const MOST_POINTS: usize = 20_000;
/// The most points with a text by each of them.
const MOST_LABELS: usize = 400;
/// The most steps that PowerPoint divides an axis into.
const MOST_STEPS: f64 = 10.;

/// What the values along an axis may be told in, how many of them that is, and the id of what it is called.
const UNITS: [(&str, f64, &str); 9] = [
    ("hundreds", 1e2, "viewer-chart-hundreds"),
    ("thousands", 1e3, "viewer-chart-thousands"),
    ("tenThousands", 1e4, "viewer-chart-ten-thousands"),
    ("hundredThousands", 1e5, "viewer-chart-hundred-thousands"),
    ("millions", 1e6, "viewer-chart-millions"),
    ("tenMillions", 1e7, "viewer-chart-ten-millions"),
    ("hundredMillions", 1e8, "viewer-chart-hundred-millions"),
    ("billions", 1e9, "viewer-chart-billions"),
    ("trillions", 1e12, "viewer-chart-trillions"),
];

const RECT: &str = r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#;
const NOTHING: &str = "<a:noFill/><a:ln><a:noFill/></a:ln>";
/// The color of the line of an axis, and of those across from it, where the chart does not tell.
const FAINT: &str =
    r#"<a:solidFill><a:schemeClr val="tx1"><a:lumMod val="50000"/><a:lumOff val="50000"/></a:schemeClr></a:solidFill>"#;

/// How far the box that a text is in goes out of that.
const AROUND: f64 = 3.;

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
    let scale = scale_of(frame);
    let size = [number(size, "cx")? * scale[0], number(size, "cy")? * scale[1]].map(|side| side / EMU);
    // rpptx draws none of one as small, and nothing can be read on it.
    if size.iter().any(|side| *side < 20.) {
        return None;
    }
    let ids = brought(package, &chart, part);
    let theme = from_theme(package, part).pop().and_then(|its| text(package, &its));
    let theme = theme.as_deref().and_then(|its| Document::parse(its).ok());
    let font = theme.as_ref().and_then(|its| {
        let names = ["themeElements", "fontScheme", "minorFont", "latin"];
        at(its.root_element(), &names)?.attribute("typeface")
    });
    let mut canvas = Canvas {
        shapes: String::new(),
        size,
        last,
        ids,
        style: style_of(document.root_element()),
        count: 0,
        letters: font.map_or(1., letters_of),
    };
    if canvas.draw(document.root_element()).is_none() {
        canvas.shapes.clear();
        let whole = [0., 0., size[0], size[1]];
        canvas.shape(
            whole,
            0.,
            RECT,
            &format!(r#"<a:noFill/><a:ln w="9525">{FAINT}</a:ln>"#),
            "",
        );
        canvas.say(
            &i18n::text("viewer-chart-not-shown"),
            whole,
            &Look::default(),
            Placed::default(),
        );
    } else if let Some(its) = child(document.root_element(), "userShapes")
        && let Some(drawing) = its.attribute((R, "id")).and_then(|id| called(package, &chart, id))
    {
        let over = drawings::shapes(package, part, &drawing, size.map(emu), canvas.last);
        canvas.shapes += &over.unwrap_or_default();
    }
    if let Some(colors) = Colors::of_chart(package, part, &chart, document.root_element()) {
        canvas.shapes = colors.told_in(&canvas.shapes);
    }
    in_place_of(frame, scale, &canvas.shapes)
}

/// What is along a chart at one place, and what is over that and those beside it: 「Q1」 of 「2026年」.
#[derive(Clone, Default)]
struct Name {
    its: String,
    of: String,
}

impl Name {
    fn whole(&self) -> String {
        joined(&self.of, &self.its)
    }
}

/// `over` and `its` after it, or the one that there is.
fn joined(over: &str, its: &str) -> String {
    let between = if over.is_empty() || its.is_empty() { "" } else { " " };
    format!("{over}{between}{its}")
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
    /// How many days its table counts dates from after those of others: those from the first one of 1904 on, as the first
    /// tables on a Mac did.
    later: f64,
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
        let mut all: Vec<_> = children(node, "ser").collect();
        all.sort_by_key(|its| val(*its, "order").and_then(|its| its.parse::<u32>().ok()));
        let series = all.into_iter().enumerate().filter_map(|(at, node)| {
            let values = child(node, if kind == Kind::Scatter { "yVal" } else { "val" });
            // Nothing is kept of one that is hidden in the table.
            if values.is_some_and(|its| child(its, "numRef").is_some() && kept(its).is_none()) {
                return None;
            }
            let formats = values.map(formats_in).unwrap_or_default();
            let (values, format) = values.and_then(kept).unwrap_or_default();
            let name = child(node, "tx").map(told).filter(|name| !name.is_empty());
            let color = val(node, "idx").and_then(|its| its.parse::<u32>().ok());
            Some(Series {
                node,
                name: name.unwrap_or_else(|| i18n::text_with("viewer-chart-series", [("number", i18n::plain(at + 1))])),
                color: color.map_or(at, |its| its as usize),
                values: values.iter().map(|its| its.and_then(as_number)).collect(),
                format: format.unwrap_or("General"),
                formats,
            })
        });
        Some(Self {
            node,
            kind,
            series: series.collect(),
            later: if is_set(node.document().root_element(), "date1904") {
                1462.
            } else {
                0.
            },
        })
    }

    /// Whether it tells what its points are called.
    fn has_names(&self) -> bool {
        let mut nodes = self.series.iter().filter_map(|its| child(its.node, "cat"));
        nodes.find_map(kept).is_some_and(|its| !its.0.is_empty())
    }

    /// The names of what is along it.
    fn names(&self) -> Vec<String> {
        self.names_in(None).iter().map(Name::whole).collect()
    }

    /// The names of what is along it, those that are numbers as `format` has them if there is one.
    fn names_in(&self, format: Option<&str>) -> Vec<Name> {
        let mut nodes = self.series.iter().filter_map(|its| child(its.node, "cat"));
        let node = nodes.find(|its| kept(*its).is_some());
        let (names, own) = node.and_then(kept).unwrap_or_default();
        let formats = node.map(formats_in).unwrap_or_default();
        let count = self
            .series
            .iter()
            .map(|its| its.values.len())
            .fold(names.len(), usize::max);
        let name = |at: usize| match (names.get(at).copied().flatten(), own) {
            (Some(name), Some(own)) => as_number(name).map_or(name.to_owned(), |its| {
                let format = format.or(formats.get(&at).copied()).unwrap_or(own);
                written(its, self.later, format)
            }),
            (Some(name), None) => name.to_owned(),
            (None, _) if names.is_empty() => (at + 1).to_string(),
            (None, _) => String::new(),
        };
        let names = (0..count).map(|at| Name {
            its: name(at),
            of: String::new(),
        });
        let mut names: Vec<Name> = names.collect();

        // What is over them is told at the first of those that it is over.
        let levels = node.into_iter().flat_map(|its| its.descendants());
        for level in levels.filter(|its| is(*its, "lvl")).skip(1) {
            let mut told = vec![None; names.len()];
            for point in children(level, "pt") {
                if let Some(told) = number(point, "idx").and_then(|at| told.get_mut(at as usize)) {
                    *told = child(point, "v").and_then(|its| its.text());
                }
            }
            let mut over = "";
            for (name, told) in names.iter_mut().zip(told) {
                over = told.unwrap_or(over);
                name.of = joined(over, &name.of);
            }
        }
        names
    }

    /// The days that its points are of, if the axis that they are along is one of those: whatever time of them it is.
    /// There is none of a row of the table with nothing in it.
    fn days(&self, axis: Option<Node>) -> Option<Vec<Option<f64>>> {
        axis.filter(|its| is(*its, "dateAx"))?;
        let kept = self.series.iter().find_map(|its| kept(child(its.node, "cat")?));
        let (days, _) = kept.filter(|its| its.1.is_some())?;
        let days = days.into_iter().map(|its| its.and_then(as_number).map(f64::floor));
        let days: Vec<Option<f64>> = days.collect();
        let has_value = |at: usize| {
            self.series
                .iter()
                .any(|its| its.values.get(at).is_some_and(Option::is_some))
        };
        let is_whole = days.iter().enumerate().all(|(at, day)| day.is_some() || !has_value(at));
        (is_whole && days.iter().any(Option::is_some)).then_some(days)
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

    /// `value`, one of `axis`, as that tells it in `format`.
    fn told_on(&self, axis: Option<Node>, value: f64, format: &str) -> String {
        let unit = unit_of(axis.filter(|_| !self.is_of_shares())).map_or(1., |its| its.0);
        written(value / unit, self.later, format)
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

    /// How far its axis of values goes, if it `is_up`, or that of what those are of.
    fn extent(&self, is_up: bool) -> Extent {
        match self.kind {
            _ if is_up && self.is_of_shares() => Extent::Shares,
            Kind::Scatter => Extent::Points,
            Kind::Radar => Extent::Whole,
            _ if self.node.tag_name().name().ends_with("3DChart") => Extent::Whole,
            _ => Extent::Usual,
        }
    }

    /// What is drawn where there is no value: nothing (「gap」), one of 0 (「zero」), or a line over it (「span」).
    fn blanks(&self) -> &str {
        let its = self.node.ancestors().find_map(|its| child(its, "dispBlanksAs"));
        its.map_or("gap", |its| its.attribute("val").unwrap_or("zero"))
    }

    /// Whether each point is of a color of its own, and not each series.
    fn varies(&self) -> bool {
        match self.kind {
            Kind::Pie => !matches!(val(self.node, "varyColors"), Some("0" | "false")),
            _ => self.series.len() == 1 && is_set(self.node, "varyColors"),
        }
    }

    /// The values that an axis is to have a place for: those of its points, which are at `spots` if that is known.
    fn reach(&self, spots: &[Option<f64>]) -> Vec<f64> {
        let from = usize::from(!self.is_stacked());
        let is_somewhere = |at: usize| !matches!(spots.get(at), Some(None));
        let spans = self.spans().into_iter();
        let spans = spans.flat_map(|its| its.into_iter().enumerate());
        let spans = spans.filter(|(at, _)| is_somewhere(*at)).filter_map(|its| its.1);
        spans.flat_map(|its| its[from..].to_vec()).collect()
    }

    /// From where to where the value of each point goes, by the series.
    fn spans(&self) -> Vec<Vec<Option<[f64; 2]>>> {
        let count = self.series.iter().map(|its| its.values.len()).max().unwrap_or(0);
        let is_zero = self.kind != Kind::Bar && self.blanks() == "zero";
        let value = |series: &Series, at: usize| series.values.get(at)?.or(is_zero.then_some(0.));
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

/// The points of `series` that are told on their own and have what `names` lead to, by the place of each.
fn own_points<'a, 'i: 'a>(series: &Series<'a, 'i>, names: &[&str]) -> BTreeMap<usize, Node<'a, 'i>> {
    let points = children(series.node, "dPt").filter(|its| at(*its, names).is_some());
    points
        .filter_map(|its| Some((as_number(val(its, "idx")?)? as usize, its)))
        .collect()
}

fn as_number(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|its: &f64| its.abs() < 1e100)
}

/// The text of `node`, a `tx`: written in the chart, or in the table it is of.
fn told(node: Node) -> String {
    told_with(node, &|_| None)
}

/// The same, with what `field` gives in place of what is looked up.
fn told_with(node: Node, field: &dyn Fn(Node) -> Option<String>) -> String {
    let Some(rich) = child(node, "rich") else {
        if let Some(said) = child(node, "v").and_then(|its| its.text()) {
            return said.to_owned();
        }
        let its = kept(node).map(|(its, _)| its).unwrap_or_default();
        return its.into_iter().flatten().collect::<Vec<_>>().join(" ");
    };
    let run = |its: Node| {
        if is(its, "br") {
            return "\n".to_owned();
        }
        let looked_up = its.parent().filter(|its| is(*its, "fld"));
        looked_up
            .and_then(field)
            .unwrap_or_else(|| its.text().unwrap_or_default().to_owned())
    };
    let is_told = |its: &Node| is(*its, "t") || is(*its, "br");
    let paragraph = |its: Node| -> String { its.descendants().filter(is_told).map(run).collect() };
    children(rich, "p").map(paragraph).collect::<Vec<_>>().join("\n")
}

/// How wide the letters of the font that is called `name` are, by those of Arial.
fn letters_of(name: &str) -> f64 {
    match name {
        "Calibri" | "Calibri Light" => 0.9,
        "Verdana" | "Meiryo" | "\u{30E1}\u{30A4}\u{30EA}\u{30AA}" => 1.1,
        _ => 1.,
    }
}

/// How a text looks.
#[derive(Clone)]
struct Look {
    size: f64,
    is_bold: bool,
    is_italic: bool,
    paint: String,
    fonts: String,
    /// As [`letters_of`] has it.
    letters: f64,
    /// The fill and the line of the box that it is in, if that is drawn.
    behind: Option<String>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            size: 10.,
            is_bold: false,
            is_italic: false,
            paint: r#"<a:solidFill><a:schemeClr val="tx1"/></a:solidFill>"#.into(),
            fonts: String::new(),
            letters: 1.,
            behind: None,
        }
    }
}

impl Look {
    /// About how long `text` is in it.
    fn long(&self, text: &str) -> f64 {
        let wider = self.letters * if self.is_bold { 1.06 } else { 1. };
        // About as those of Arial are.
        let letter = |character: char| match character {
            'i' | 'j' | 'l' | '\'' | '|' => 0.25,
            ' ' | '.' | ',' | ':' | ';' | '!' | '/' | '\\' | '[' | ']' | 'f' | 't' | 'I' => 0.3,
            '(' | ')' | '{' | '}' | '-' | 'r' | '"' | '*' | '`' => 0.38,
            'm' | 'M' | '%' => 0.9,
            'W' | '@' => 1.,
            _ if character == 'w' || character.is_uppercase() => 0.7,
            _ => 0.55,
        };
        let long = |character: char| match character {
            '\u{FF61}'..='\u{FFDC}' => 0.5,
            // 「①」 and 「→」 are as wide as those of Japanese, whose fonts have them.
            '\u{2100}'..'\u{2C00}' | '\u{2E80}'.. => 1.,
            _ => letter(character) * wider,
        };
        let lines = text.split('\n').map(|line| line.chars().map(long).sum::<f64>());
        lines.fold(0., f64::max) * self.size
    }

    /// Whether no word of `text` is longer than `wide`.
    fn is_whole_in(&self, text: &str, wide: f64) -> bool {
        let mut words = text.split(|character: char| character.is_whitespace() || character >= '\u{2E80}');
        words.all(|word| self.long(word) <= wide)
    }

    /// In how many rows `text` is in a place as `wide`, if no word of it is longer than that.
    fn rows(&self, text: &str, wide: f64) -> Option<usize> {
        let fits = self.is_whole_in(text, wide) && wide >= self.size;
        let row = |line: &str| match self.long(line) {
            long if long <= wide * 0.95 => 1,
            // Each ends before what does not fit in it.
            long => (long / (wide * 0.9)).ceil() as usize,
        };
        fits.then(|| text.split('\n').map(row).sum())
    }

    /// `text` in one row, and as much of it as is no longer than `wide`.
    fn in_a_row(&self, text: &str, wide: f64) -> String {
        let text = text.replace('\n', " ");
        if self.long(&text) <= wide {
            return text;
        }
        let mut long = self.long("…");
        let fits = |character: &char| {
            long += self.long(character.encode_utf8(&mut [0; 4]));
            long <= wide
        };
        let its: String = text.chars().take_while(fits).collect();
        its.trim_end().to_owned() + "…"
    }

    /// `text` in rows no longer than `wide`, but for a word that is longer.
    fn in_rows(&self, text: &str, wide: f64) -> String {
        let is_end = |character: char| character.is_whitespace() || character >= '\u{2E80}';
        let mut rows = Vec::new();
        for line in text.split('\n') {
            let (mut row, mut long) = (String::new(), 0.);
            for word in line.split_inclusive(is_end) {
                if long > 0. && long + self.long(word.trim_end()) > wide {
                    rows.push(std::mem::take(&mut row));
                    long = 0.;
                }
                row += word;
                long += self.long(word);
            }
            rows.push(row);
        }
        let rows: Vec<&str> = rows.iter().map(|its| its.trim_end()).collect();
        rows.join("\n")
    }

    /// How `names` look that are beside one another under a chart, each in a place as wide as `slot`, and how high the
    /// highest of them is, if they have a place in one as high as `room`. They may be smaller for that, but no smaller than
    /// `least` of what they are.
    fn below(&self, names: &[String], slot: f64, room: f64, least: f64) -> Option<(Self, f64)> {
        let mut sizes = [1., 0.9, 0.8, 0.7].into_iter().filter(|size| *size >= least);
        sizes.find_map(|size| {
            let look = Self {
                size: (self.size * size).max(1.),
                ..self.clone()
            };
            let rows = names.iter().map(|its| look.rows(its, slot));
            let rows = rows.reduce(|most, its| Some(most?.max(its?))).flatten()?;
            let high = rows as f64 * look.size * 1.3;
            (rows <= 3 || high <= room).then_some((look, high))
        })
    }

    /// About how high `text` is in it.
    fn high(&self, text: &str) -> f64 {
        text.split('\n').count() as f64 * self.size * 1.3
    }

    /// In about how many rows it is in a place as `wide`.
    fn rows_in(&self, text: &str, wide: f64) -> f64 {
        // A row ends before what does not fit in it.
        let row = |line: &str| (self.long(line) / (wide * 0.95)).ceil().max(1.);
        text.split('\n').map(row).sum()
    }

    /// About how high it is in a place as `wide`, and no higher than `most`.
    fn high_in(&self, text: &str, wide: f64, most: f64) -> f64 {
        (self.rows_in(text, wide) * self.size * 1.3)
            .min(most)
            .max(self.high(text))
    }

    /// How `names` look that are one over the other beside a chart, each in a place as high as `slot`, how wide they are,
    /// and how high the highest of them is. They are as wide as the first of `room` at most. Where they would lie over one
    /// another they are as wide as the other, and then smaller.
    fn beside(&self, names: &[String], room: [f64; 2], slot: f64) -> (Self, f64, f64) {
        let mut made = (self.clone(), 0., 0.);
        let [first, then] = room;
        for (most, size) in [
            (first, 1.),
            (then, 1.),
            (then, 0.9),
            (then, 0.8),
            (then, 0.7),
            (then, 0.6),
        ] {
            let look = Self {
                size: (self.size * size).max(1.),
                ..self.clone()
            };
            let widest = names.iter().map(|its| look.long(its)).fold(0., f64::max);
            let wide = (widest * 1.1).min(most).max(0.01);
            let rows = names.iter().map(|its| look.rows_in(its, wide)).fold(1., f64::max);
            let high = rows * look.size * 1.2;
            let is_whole = names.iter().all(|its| look.is_whole_in(its, wide * 0.95));
            made = (look, wide, high);
            if is_whole && (rows <= 1. || high <= slot) {
                break;
            }
        }
        made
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

/// How far the axes of a chart go beyond its values.
#[derive(Clone, Copy, PartialEq)]
enum Extent {
    /// Those of shares of a whole, as far as those go.
    Shares,
    /// Those of points by two numbers, which are not from below the least of them.
    Points,
    /// Those of one that is solid, or round: the greatest may be at the end.
    Whole,
    Usual,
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
    /// It ends where Excel has it end, by Microsoft's article 214075.
    fn of(axis: Option<Node>, ends: [f64; 2], room: f64, extent: Extent) -> Self {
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
        } else if extent != Extent::Shares {
            let is_whole = extent == Extent::Whole;
            let [is_over, is_under] = [low >= 0., high <= 0.];
            // From zero, unless all of them are far from there.
            if low > 0. && low < high * 5. / 6. {
                low = 0.;
            } else if high < 0. && high > low * 5. / 6. {
                high = 0.;
            }
            let apart = high - low;
            let near = if extent == Extent::Points { 0. } else { apart / 2. };
            let far = |is_at_end: bool| if is_at_end { 0. } else { apart * 0.05 };
            low -= if low > 0. {
                near
            } else {
                far(low == 0. || (is_whole && is_under))
            };
            high += if high < 0. {
                near
            } else {
                far(high == 0. || (is_whole && is_over))
            };
        }
        let step = axis.and_then(|its| val(its, "majorUnit")).and_then(as_number);
        let step = step.filter(|step| *step > 0. && base.is_none());
        // Of an axis that is told where to end, the values may go on far beyond that, or not nearly to there.
        let [from, to] = [told("min").map_or(low, on), told("max").map_or(high, on)];
        let across = if to > from { to - from } else { high - low };
        let step = step.unwrap_or_else(|| if base.is_some() { 1. } else { round(across / room) });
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
    /// Where each is if not, from 0 to 1. A row of the table with nothing in it is at none.
    spots: Vec<Option<f64>>,
    /// How much of it each has: less than nothing if they go back.
    each: f64,
}

impl Along {
    /// For as many as `count` points, which are of `days` if there are any.
    fn of(axis: Option<Node>, days: Option<Vec<Option<f64>>>, count: usize, is_between: bool) -> Self {
        let days = days.unwrap_or_else(|| (0..count).map(|at| Some(at as f64)).collect());
        let mut in_order: Vec<f64> = days.iter().copied().flatten().collect();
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
        let is_back = is_back(axis);
        let spot = |day: f64| {
            let spot = ((day - first) / step + before) / all;
            if is_back { 1. - spot } else { spot }
        };
        Self {
            scale: None,
            spots: days.into_iter().map(|day| day.map(spot)).collect(),
            each: if is_back { -1. } else { 1. } / all,
        }
    }

    /// Which of the first `count` points are along it, as a line goes through them: by their days, whichever of them the
    /// table has first.
    fn in_order(&self, count: usize) -> Vec<usize> {
        let far = |at: &usize| {
            let spot = self.spots.get(*at).copied().flatten();
            spot.map_or(f64::INFINITY, |its| its * self.each.signum())
        };
        let is_along = |at: &usize| self.spots.get(*at).is_none_or(Option::is_some);
        let mut all: Vec<usize> = (0..count).filter(is_along).collect();
        all.sort_by(|one, other| far(one).total_cmp(&far(other)));
        all
    }
}

/// What a plot is drawn by.
struct On<'a> {
    field: &'a Field,
    along: &'a Along,
    up: &'a Scale,
    names: &'a [Name],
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
    names: Vec<(f64, Name)>,
    /// How much of it each of them has.
    each: f64,
    /// Whether they may be in more than one row, or slanted.
    may_turn: bool,
}

/// How the names along an axis go that are not level.
struct Slant {
    turned: f64,
    /// Which way they are from the axis.
    way: [f64; 2],
    /// Whether they begin by it, or else they end there.
    is_from_axis: bool,
    /// How long the longest of them may be.
    long: f64,
}

impl Slant {
    /// Of names as long as `widest`, in a place as high as `room`.
    fn of(turned: f64, is_below: bool, widest: f64, room: f64) -> Self {
        let (down, across) = turned.to_radians().sin_cos();
        let is_from_axis = (down > 0.) == is_below;
        Self {
            turned,
            way: if is_from_axis { [across, down] } else { [-across, -down] },
            is_from_axis,
            long: widest.min(room / down.abs()),
        }
    }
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
        return Some((its.1, i18n::text(its.2).into_owned()));
    }
    let unit = val(units, "custUnit").and_then(as_number).filter(|unit| *unit > 0.)?;
    Some((unit, format!("×{}", written(unit, 0., "General"))))
}

/// What tells the unit of the values along `axis`, and what that says.
fn unit_told<'a, 'i: 'a>(axis: Node<'a, 'i>) -> Option<(Node<'a, 'i>, String)> {
    let its = at(axis, &["dispUnits", "dispUnitsLbl"])?;
    let (_, name) = unit_of(Some(axis))?;
    Some((its, child(its, "tx").map_or(name, told)))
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

/// One of a pie, or of a ring of it.
struct Slice<'a> {
    ring: f64,
    paint: String,
    /// Where it begins, and how much of a turn it is.
    turn: f64,
    share: f64,
    /// How far it is from the middle of the pie, by how far that goes from there.
    apart: f64,
    told: Option<(String, Look, Option<&'a str>, [f64; 2])>,
}

impl Slice<'_> {
    /// Whether what is told by it may be in it as well as outside.
    fn is_told_anywhere(&self) -> bool {
        let told = self.told.as_ref();
        told.is_some_and(|its| matches!(its.2, None | Some("bestFit")))
    }

    /// The turn that is as far from where it begins as from where it ends.
    fn middle(&self) -> f64 {
        self.turn + self.share / 2.
    }
}

impl Label {
    /// Where its text is.
    fn place(&self) -> Edges {
        let [x, y] = self.spot;
        let [wide, high] = [self.look.long(&self.said), self.look.high(&self.said)];
        let gap = 3. + if self.look.behind.is_some() { AROUND } else { 0. };
        let left = match self.way[0] {
            way if way > 0. => x + gap,
            way if way < 0. => x - gap - wide,
            _ => x - wide / 2.,
        };
        let top = y - high / 2. + self.way[1] * (high / 2. + gap);
        [left, top, left + wide, top + high]
    }
}

struct Key {
    name: String,
    line: Option<String>,
    mark: Option<Mark>,
}

/// The names in a legend that are beside one another, how long all of them are, and how high the highest is.
struct Row<'a> {
    names: Vec<(String, &'a Key)>,
    long: f64,
    high: f64,
}

/// What is at the points of a series.
#[derive(Clone)]
struct Mark {
    size: f64,
    shape: &'static str,
    paint: String,
}

/// Whether what is along `axis` is so from its end on.
fn is_back(axis: Option<Node>) -> bool {
    let scaling = axis.and_then(|its| child(its, "scaling"));
    scaling.and_then(|its| val(its, "orientation")) == Some("maxMin")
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

/// Which of the styles of PowerPoint 2007 the chart that `space` is has, counted from 0.
fn style_of(space: Node) -> usize {
    let mut told = space.descendants().filter(|its| is(*its, "style"));
    let style = told
        .find_map(|its| its.attribute("val")?.parse::<usize>().ok())
        .unwrap_or(2);
    // Later ones write it larger by a hundred, and as it was after that.
    let style = if style > 100 { style - 100 } else { style };
    style.clamp(1, 48) - 1
}

/// The color that a chart in `style` has for the one `at` of `count`.
fn color_of(style: usize, at: usize, count: usize) -> String {
    // From darker than the color to lighter than it, as much as there is one before and after it.
    let from_it = |turn: usize, turns: usize| ((turn + 1) as f64 / (turns + 1) as f64 * 1.4 - 0.7).min(0.7);
    let (color, change, by) = match style % 8 {
        0 => {
            let tint = [88_500, 55_000, 78_000, 92_500, 70_000, 30_000][at % 6];
            let tint = format!(r#"<a:tint val="{tint}"/>"#);
            ("dk1".to_owned(), tint, from_it(at / 6, count.div_ceil(6)))
        }
        1 => {
            let change = match at / 6 {
                0 => "",
                1 => r#"<a:lumMod val="60000"/>"#,
                2 => r#"<a:lumMod val="80000"/><a:lumOff val="20000"/>"#,
                _ => r#"<a:lumMod val="80000"/>"#,
            };
            (format!("accent{}", at % 6 + 1), change.to_owned(), 0.)
        }
        its => (format!("accent{}", its - 1), String::new(), from_it(at, count)),
    };
    let by = if by < -1e-9 {
        format!(r#"<a:shade val="{:.0}"/>"#, (1. + by) * 100_000.)
    } else if by > 1e-9 {
        format!(r#"<a:tint val="{:.0}"/>"#, (1. - by) * 100_000.)
    } else {
        String::new()
    };
    format!(r#"<a:solidFill><a:schemeClr val="{color}">{change}{by}</a:schemeClr></a:solidFill>"#)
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

/// The way to each of `spots` but the first from the one before it, with no corner in all of them if it `is_smooth`.
fn ways(spots: &[[f64; 2]], is_smooth: bool, within: Edges) -> Vec<String> {
    let way = |at: usize| {
        if !is_smooth {
            return step("lnTo", &spots[at..=at], within);
        }
        let near = [at.saturating_sub(2), at - 1, at, (at + 1).min(spots.len() - 1)];
        let [before, from, to, after] = near.map(|at| spots[at]);
        let one = [0, 1].map(|its| from[its] + (to[its] - before[its]) / 6.);
        let other = [0, 1].map(|its| to[its] - (after[its] - from[its]) / 6.);
        step("cubicBezTo", &[one, other, to], within)
    };
    (1..spots.len()).map(way).collect()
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

/// The spot that is as `far` as that from another one, at a turn around it: 0 is the top, and 1 is there again.
fn toward([x, y]: [f64; 2], turn: f64, far: f64) -> [f64; 2] {
    let angle = (turn - 0.25) * TAU;
    [x + angle.cos() * far, y + angle.sin() * far]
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
    size: [f64; 2],
    last: &'a mut u32,
    /// What the slide calls the pictures of the chart.
    ids: HashMap<String, String>,
    /// As [`style_of`] has it.
    style: usize,
    /// How many colors its series have, if each is of one.
    count: usize,
    /// As [`letters_of`] has it, for the font that its texts are in if they tell none.
    letters: f64,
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
        self.paths(within, &[steps], paint);
    }

    /// Draws what goes each way of `parts`, one over the other.
    fn paths(&mut self, within: Edges, parts: &[impl AsRef<str>], paint: &str) {
        let [left, top, right, bottom] = within;
        let [width, height] = [right - left, bottom - top];
        let [across, down] = [width, height].map(emu);
        let mut paths = String::new();
        // One with nothing but its end would be drawn as all of the place.
        for steps in parts.iter().map(AsRef::as_ref).filter(|its| its.contains("<a:moveTo>")) {
            let _ = write!(paths, r#"<a:path w="{across}" h="{down}">{steps}</a:path>"#);
        }
        if paths.is_empty() {
            return;
        }
        let geometry = format!(
            r#"<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l="0" t="0" r="r" b="b"/><a:pathLst>{paths}</a:pathLst></a:custGeom>"#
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
        if let Some(behind) = &look.behind {
            let [left, top, width, height] = place;
            let is_across = way == "horz";
            let [most, room] = if is_across { [width, height] } else { [height, width] };
            let its = [(look.long(said) * 1.1).min(most), look.high_in(said, most, room)];
            let [across, deep] = if is_across { its } else { [its[1], its[0]] };
            let from = match along {
                "l" => left,
                "r" => left + width - across,
                _ => left + (width - across) / 2.,
            };
            let place = [
                from - AROUND,
                top + (height - deep) / 2. - AROUND,
                across + AROUND * 2.,
                deep + AROUND * 2.,
            ];
            self.shape(place, turned, RECT, behind, "");
        }
        let (size, bold, italic) = (look.size * 100., u8::from(look.is_bold), u8::from(look.is_italic));
        let mut lines = String::new();
        for line in said.split('\n') {
            let _ = write!(
                lines,
                r#"<a:p><a:pPr algn="{along}"/><a:r><a:rPr lang="und{WHOLE}" sz="{size:.0}" b="{bold}" i="{italic}">{}{}</a:rPr><a:t>{}</a:t></a:r></a:p>"#,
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
        let first = body.and_then(|its| child(its, "p"));
        let run = first.and_then(|its| one_of(its, &["r", "fld"]));
        let told = [
            first.and_then(|its| at(its, &["pPr", "defRPr"])),
            run.and_then(|its| child(its, "rPr")),
        ];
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
            if let Some(font) = child(its, "latin").and_then(|its| its.attribute("typeface")) {
                // 「+mn-lt」 is that of the theme.
                look.letters = if font.starts_with('+') {
                    self.letters
                } else {
                    letters_of(font)
                };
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

    /// The fill and the line of the box that `node` has for its text, if any of that is seen.
    fn behind(&self, node: Node) -> Option<String> {
        let looks = child(node, "spPr")?;
        let is_seen = |its: Node| fill_of(its).is_some_and(|its| !is(its, "noFill"));
        let is_drawn = is_seen(looks) || child(looks, "ln").is_some_and(is_seen);
        is_drawn.then(|| self.painted([Some(looks), None], "<a:noFill/>"))
    }

    /// How the point `at` of `series` is filled, or all of them that are not told on their own.
    fn filled(&self, plot: &Plot, series: &Series, at: Option<usize>) -> String {
        let point = at.and_then(|at| {
            let is_it = |its: &Node| val(*its, "idx").and_then(as_number) == Some(at as f64);
            children(series.node, "dPt").find(is_it)
        });
        let color = match at.filter(|_| plot.varies()) {
            Some(at) => color_of(self.style, at, series.values.len()),
            None => self.color(series),
        };
        let looks = [point, Some(series.node)].map(|its| child(its?, "spPr"));
        let value = at.and_then(|at| series.values.get(at).copied().flatten());
        let is_other = plot.kind == Kind::Bar
            && value.is_some_and(|its| its < 0.)
            && is_set(series.node, "invertIfNegative")
            && looks[0].and_then(fill_of).is_none()
            && looks[1].and_then(fill_of).is_none_or(|its| is(its, "solidFill"));
        if !is_other {
            return self.painted(looks, &color);
        }
        let more = child(series.node, "extLst")
            .into_iter()
            .flat_map(|its| children(its, "ext"));
        let own = more
            .filter_map(|its| child(its, "invertSolidFillFmt"))
            .find_map(|its| fill_of(child(its, "spPr")?));
        let white = r#"<a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill>"#;
        let fill = own.map_or_else(|| white.to_owned(), |its| self.copied(its));
        let line = looks.into_iter().flatten().find_map(|its| child(its, "ln"));
        fill + &line.map(|its| self.copied(its)).unwrap_or_default()
    }

    /// The color of `series`, if it tells none.
    fn color(&self, series: &Series) -> String {
        color_of(self.style, series.color, self.count)
    }

    /// How wide the line of a series is, if it does not tell.
    fn wide(&self) -> f64 {
        match self.style / 8 {
            0 => 28_575.,
            3 => 66_675.,
            _ => 47_625.,
        }
    }

    /// The line that the first of `nodes` has. What it does not tell of that is as the other has it, or else as wide as `width`
    /// and with `fill`: python-pptx writes the color of a line alone, or its dashes.
    fn line(&self, nodes: [Option<Node>; 2], width: f64, fill: &str) -> String {
        let lines = nodes.map(|its| at(its?, &["spPr", "ln"]));
        let told = || lines.into_iter().flatten();
        let width = told().find_map(|its| number(its, "w")).unwrap_or(width);
        let cap = told().find_map(|its| its.attribute("cap"));
        let cap = cap.map(|its| format!(r#" cap="{}""#, escaped(its))).unwrap_or_default();
        let fill = told()
            .find_map(fill_of)
            .map_or_else(|| fill.to_owned(), |its| self.copied(its));
        let [dashes, corners] = [&["prstDash", "custDash"][..], &["round", "bevel", "miter"]]
            .map(|names| told().find_map(|its| one_of(its, names)));
        // The other goes on from it, and does not end there.
        let ends = ["headEnd", "tailEnd"].map(|name| child(lines[0]?, name));
        let rest = [dashes, corners].into_iter().chain(ends).flatten();
        let rest: String = rest.map(|its| self.copied(its)).collect();
        format!(
            r#"<a:ln w="{:.0}"{cap}>{fill}{rest}</a:ln>"#,
            width.clamp(0., 20_116_800.)
        )
    }

    /// The line through the points of `series`, or what comes to the one that is `own`.
    fn lined<'a, 'i: 'a>(&self, series: &Series<'a, 'i>, own: Option<Node<'a, 'i>>) -> String {
        let of_all = Some(series.node);
        let color = self.color(series);
        // One in 3D is a band, and what it tells of its line is of that around it.
        if series.node.parent().is_some_and(|its| is(its, "line3DChart")) {
            let mut nodes = [own, of_all].into_iter().flatten();
            let fill = nodes.find_map(|its| fill_of(child(its, "spPr")?));
            let fill = fill.map_or(color, |its| self.copied(its));
            return format!(r#"<a:ln w="{:.0}">{fill}</a:ln>"#, self.wide());
        }
        self.line([own.or(of_all), own.and(of_all)], self.wide(), &color)
    }

    /// The line that `node` has: an axis, or the lines across from one.
    fn line_of(&self, node: Node) -> String {
        self.line([Some(node), None], 9_525., FAINT)
    }

    /// What is at each point of `series`, or at the one that `own` is of, if anything is.
    fn mark<'a, 'i: 'a>(&self, plot: &Plot, series: &Series<'a, 'i>, own: Option<Node<'a, 'i>>) -> Option<Mark> {
        let nodes = || [own, Some(series.node)].into_iter().flatten();
        let its = || nodes().filter_map(|its| child(its, "marker"));
        let has_them = match plot.kind {
            // PowerPoint takes one that does not say as on.
            Kind::Line => is(plot.node, "lineChart") && !matches!(val(plot.node, "marker"), Some("0" | "false")),
            Kind::Radar => val(plot.node, "radarStyle") == Some("marker"),
            _ => plot.kind == Kind::Scatter,
        };
        let told = its().find_map(|its| val(its, "symbol"));
        if told == Some("none") || told.is_none() && !has_them {
            return None;
        }
        let shapes = ["diamond", "square", "triangle", "x", "star", "circle", "plus"];
        let shape = match told.filter(|its| *its != "auto") {
            Some(told) => shapes.into_iter().find(|its| told == *its).unwrap_or("circle"),
            None => shapes[series.color % shapes.len()],
        };
        let line = nodes().find_map(|its| fill_of(at(its, &["spPr", "ln"])?));
        let color = line.filter(|its| !is(*its, "noFill"));
        let color = color.map_or_else(|| self.color(series), |its| self.copied(its));
        let looks = its().find_map(|its| child(its, "spPr"));
        let mut paint = self.painted([looks, None], &color);
        if looks.and_then(|its| child(its, "ln")).is_none() {
            let _ = write!(paint, r#"<a:ln w="9525">{color}</a:ln>"#);
        }
        // The wider the line, the larger the ones that PowerPoint chooses.
        let of_line = || {
            let mut its = nodes().filter_map(|its| at(its, &["spPr", "ln"]));
            let wide = its.find_map(|its| number(its, "w")).unwrap_or(self.wide());
            (wide / EMU * 2. + 2.5).min(72.)
        };
        Some(Mark {
            size: its()
                .find_map(|its| as_number(val(its, "size")?))
                .unwrap_or_else(of_line),
            shape,
            paint,
        })
    }

    /// Puts what is at the points of `series` at `spots`, where those are. One may have another than the others have.
    fn marks(&mut self, plot: &Plot, series: &Series, spots: &[Option<[f64; 2]>]) {
        let own = own_points(series, &["marker"]);
        if let Some(mark) = self.mark(plot, series, None) {
            let others = spots.iter().enumerate().filter(|(at, _)| !own.contains_key(at));
            self.put(&mark, others.filter_map(|(_, spot)| *spot));
        }
        for (at, point) in own {
            let spot = spots.get(at).copied().flatten();
            if let Some((mark, spot)) = self.mark(plot, series, Some(point)).zip(spot) {
                self.put(&mark, once(spot));
            }
        }
    }

    /// Puts `mark` at each of `spots`.
    fn put(&mut self, mark: &Mark, spots: impl Iterator<Item = [f64; 2]> + Clone) {
        let half = mark.size / 2.;
        let [left, top, right, bottom] = around(spots.clone());
        if left > right {
            return;
        }
        let within = [left - half, top - half, right + half, bottom + half];
        let parts = spots.map(|[x, y]| {
            let by = |across: f64, down: f64| [x + across * half, y + down * half];
            let closed = |corners: &[[f64; 2]]| through(corners.iter().copied(), within) + "<a:close/>";
            let crossed = |one: [[f64; 2]; 2], other: [[f64; 2]; 2]| through(one, within) + &through(other, within);
            match mark.shape {
                "square" => closed(&[by(-1., -1.), by(1., -1.), by(1., 1.), by(-1., 1.)]),
                "diamond" => closed(&[by(0., -1.), by(1., 0.), by(0., 1.), by(-1., 0.)]),
                "triangle" => closed(&[by(0., -1.), by(1., 1.), by(-1., 1.)]),
                "x" | "star" => crossed([by(-1., -1.), by(1., 1.)], [by(-1., 1.), by(1., -1.)]),
                "plus" => crossed([by(-1., 0.), by(1., 0.)], [by(0., -1.), by(0., 1.)]),
                _ => through([by(0., -1.)], within) + &arc(half, 0., 1.) + "<a:close/>",
            }
        });
        // Each is whole, whatever is under it.
        self.paths(within, &parts.collect::<Vec<_>>(), &mark.paint);
    }

    /// Where `node` was put by hand, and how large it was made, if it was.
    fn by_hand(&self, node: Option<Node>) -> Option<([f64; 2], Option<[f64; 2]>)> {
        let layout = at(node?, &["layout", "manualLayout"])?;
        if ["xMode", "yMode"].iter().any(|mode| val(layout, mode) != Some("edge")) {
            return None;
        }
        let told = |name: &str| val(layout, name).and_then(as_number);
        let from = [told("x")?, told("y")?].map(|its| its.clamp(0., 1.));
        let side = |its: usize, name: &str, mode: &str| {
            let before = if val(layout, mode) == Some("edge") {
                from[its]
            } else {
                0.
            };
            Some((told(name)? - before).clamp(0., 1. - from[its]) * self.size[its])
        };
        let sides = side(0, "w", "wMode").zip(side(1, "h", "hMode"));
        let sides = sides.filter(|(across, down)| across.min(*down) >= 5.);
        let spot = [from[0] * self.size[0], from[1] * self.size[1]];
        Some((spot, sides.map(|(across, down)| [across, down])))
    }

    /// Draws the chart that `space` is, or as much as there is before what is not drawn here.
    fn draw(&mut self, space: Node) -> Option<()> {
        let [width, height] = self.size;
        let chart = child(space, "chart")?;
        let area = child(chart, "plotArea")?;
        let plots = area.children().filter(|its| its.tag_name().name().ends_with("Chart"));
        let plots: Vec<Plot> = plots.map(Plot::of).collect::<Option<_>>()?;
        let series: Vec<&Series> = plots.iter().flat_map(|plot| &plot.series).collect();
        if series.is_empty() && area.descendants().any(|its| is(its, "ser")) {
            return None;
        }
        self.count = series.iter().map(|its| its.color + 1).max().unwrap_or(0);

        if let Some(its) = child(space, "spPr") {
            let paint = self.painted([Some(its), None], "<a:noFill/>");
            self.shape([0., 0., width, height], 0., RECT, &paint, "");
        }
        // Of one without a series PowerPoint draws no more than this.
        if series.is_empty() {
            return Some(());
        }
        // What may lie over the values is drawn after them.
        let back = std::mem::take(&mut self.shapes);
        let look = Look {
            letters: self.letters,
            ..Look::default()
        };
        let look = self.look(&look, space);
        let mut inside = [6., 6., width - 6., height - 6.];

        let title = child(chart, "title");
        let has_one = title.is_some() || !is_set(chart, "autoTitleDeleted");
        let of_series = || match series[..] {
            [one] if has_one => child(one.node, "tx").map(told),
            _ => None,
        };
        let said = title.and_then(|its| child(its, "tx")).map(told).or_else(of_series);
        let said = said.or_else(|| title.map(|_| i18n::text("viewer-chart-title").into_owned()));
        if let Some(said) = said.filter(|its| !its.trim().is_empty()) {
            let larger = Look {
                size: look.size * 1.2,
                ..look.clone()
            };
            let mut look = title.map_or(larger.clone(), |its| self.look(&larger, its));
            look.behind = title.and_then(|its| self.behind(its));
            let mut over = inside;
            // PowerPoint takes one that does not say as off, unlike the others.
            let is_over = is_on(title.and_then(|its| val(its, "overlay")));
            let deep = look.high_in(&said, inside[RIGHT] - inside[LEFT], height * 0.4) + 4.;
            let mut place = cut(if is_over { &mut over } else { &mut inside }, TOP, deep);
            let mut along = "ctr";
            if let Some(([x, y], _)) = self.by_hand(title) {
                let long = look.long(&said);
                let wide = (long * 1.1).min(width - x).max(look.size * 4.);
                place = [x, y, wide, look.high_in(&said, wide, height * 0.4)];
                // How long it is, is not known as well as where it begins.
                if long <= wide && !said.contains('\n') {
                    along = "l";
                }
            }
            let placed = Placed {
                along,
                ..Placed::default()
            };
            self.say(&said, place, &look, placed);
        }

        if let Some(legend) = child(chart, "legend") {
            let keys = self.keys(&plots, legend);
            self.legend(legend, &keys, &look, &mut inside);
        }
        let over = std::mem::replace(&mut self.shapes, back);

        let place = self.by_hand(Some(area)).and_then(|([left, top], sides)| {
            let [across, down] = sides?;
            Some([left, top, left + across, top + down])
        });
        // One is of the values alone, or else of what is told by the axes too.
        let layout = at(area, &["layout", "manualLayout"]);
        let is_inner = layout.and_then(|its| val(its, "layoutTarget")) == Some("inner");
        let (inside, inner) = if is_inner {
            (inside, place)
        } else {
            (place.unwrap_or(inside), None)
        };
        let round = plots.iter().find(|plot| matches!(plot.kind, Kind::Pie | Kind::Radar));
        match round {
            Some(plot) if plot.kind == Kind::Pie => self.pie(plot, inside, inner, &look),
            Some(plot) => self.radar(plot, area, inside, inner, &look),
            None => self.on_axes(&plots, area, inside, inner, &look, None),
        }
        self.shapes += &over;
        Some(())
    }

    /// What `legend` tells.
    fn keys(&self, plots: &[Plot], legend: Node) -> Vec<Key> {
        let left_out: Vec<f64> = children(legend, "legendEntry")
            .filter(|its| is_set(*its, "delete"))
            .filter_map(|its| val(its, "idx").and_then(as_number))
            .collect();
        let is_tall = !matches!(val(legend, "legendPos"), Some("t" | "b"));
        let is_piled = plots.first().is_some_and(|its| its.is_stacked() && !its.is_lying());
        let mut keys = Vec::new();
        let mut at = -1.;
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
            let is_filled = match plot.kind {
                Kind::Line | Kind::Scatter => false,
                Kind::Radar => val(plot.node, "radarStyle") == Some("filled"),
                _ => true,
            };
            let of_points = plot.series.first().filter(|_| plot.varies() || plot.kind == Kind::Pie);
            let mut its: Vec<Key> = match of_points {
                Some(series) => {
                    let names = plot.names();
                    let names = names.iter().enumerate();
                    names
                        .map(|(at, name)| of_color(name, self.filled(plot, series, Some(at))))
                        .collect()
                }
                None => {
                    let its = plot.series.iter().map(|series| {
                        if is_filled {
                            return of_color(&series.name, self.filled(plot, series, None));
                        }
                        let line = self.lined(series, None);
                        let is_hidden = line.contains("<a:noFill") || val(plot.node, "scatterStyle") == Some("marker");
                        Key {
                            name: series.name.clone(),
                            line: (!is_hidden).then_some(line),
                            mark: self.mark(plot, series, None),
                        }
                    });
                    its.collect()
                }
            };
            its.retain(|_| {
                at += 1.;
                !left_out.contains(&at)
            });
            // PowerPoint has them as they are seen from above: of bars that lie the last is over the others.
            let is_from_last = if plot.is_lying() {
                let axis = plot.node.parent().and_then(|area| plot.axes(area)[0]);
                !plot.is_stacked() && !is_back(axis)
            } else {
                is_tall && is_piled
            };
            if of_points.is_none() && is_from_last {
                its.reverse();
            }
            keys.append(&mut its);
        }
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
        let whole = self.look(look, legend);
        // How long a mark or a line is, all that is before a name, and how far it is from the one before it.
        let mark = if keys.iter().any(|its| its.line.is_some()) {
            1.8
        } else {
            0.6
        };
        let (before, apart) = (mark + 0.3, 0.9);
        let laid = |is_across: bool, [room, most]: [f64; 2]| {
            let of_size = |size: f64| {
                let look = Look {
                    size: (whole.size * size).max(1.),
                    ..whole.clone()
                };
                let (beside, apart) = (look.size * before, look.size * apart);
                let mut rows: Vec<Row> = Vec::new();
                for key in keys {
                    let name = look.in_rows(&key.name, (room - beside).max(look.size));
                    let (long, high) = (look.long(&name) + beside, look.high(&name) + look.size * 0.2);
                    match rows.last_mut().filter(|_| is_across) {
                        Some(row) if row.long + apart + long <= room => {
                            row.long += apart + long;
                            row.high = row.high.max(high);
                            row.names.push((name, key));
                        }
                        _ => rows.push(Row {
                            names: vec![(name, key)],
                            long,
                            high,
                        }),
                    }
                }
                let long = rows.iter().map(|its| its.long).fold(0., f64::max);
                let high = rows.iter().map(|its| its.high).sum::<f64>();
                (look, rows, [long, high])
            };
            // Names too long for their place, or too many of them, are smaller.
            let sizes = [1., 0.9, 0.8, 0.7, 0.6, 0.5].into_iter();
            let fitting = sizes
                .map(of_size)
                .find(|(_, _, [long, high])| *long <= room && *high <= most);
            fitting.unwrap_or_else(|| of_size(0.4))
        };
        let sides = [inside[RIGHT] - inside[LEFT], inside[BOTTOM] - inside[TOP]];
        let mut is_across = matches!(side, TOP | BOTTOM);
        let room = if is_across {
            [sides[0], sides[1] * 0.5]
        } else {
            [sides[0] * 0.45, sides[1]]
        };
        let mut its = laid(is_across, room);
        // PowerPoint leaves as much room for one that was moved as if it had not been.
        let [longest, tall] = its.2;
        let deep = if is_across { tall } else { longest } + 10.;
        let by_hand = self.by_hand(Some(legend));
        let given = by_hand.and_then(|its| its.1);
        if let Some(sides) = given {
            // How long and how high the names are is not known as well as PowerPoint knew it.
            let [across, down] = [sides[0] * 1.05, sides[1] * 1.25];
            let widest = keys.iter().map(|key| whole.long(&key.name)).fold(0., f64::max) + whole.size * before;
            let is_too_high = keys.len() as f64 * whole.size * 1.3 > down;
            is_across = widest <= across && (is_across || is_too_high && widest * 2. < across);
            its = laid(is_across, [across, down]);
        }
        let (look, rows, [longest, tall]) = its;

        let mut over = *inside;
        let edges = if is_on(val(legend, "overlay")) {
            &mut over
        } else {
            inside
        };
        let place = cut(edges, side, deep);
        let [left, top, width, height] = match by_hand {
            Some(([x, y], Some([wide, high]))) => [x, y, wide, high],
            Some(([x, y], None)) => {
                let [x, y] = [x.min(self.size[0] - longest), y.min(self.size[1] - tall)];
                [x.max(0.), y.max(0.), longest, tall]
            }
            None => place,
        };
        // The rows have all of a place that was made for them.
        let more = if given.is_some() {
            (height - tall).max(0.) / rows.len() as f64
        } else {
            0.
        };
        let is_at_top = given.is_none() && val(legend, "legendPos") == Some("tr");
        let middle = top + (height - tall - more * rows.len() as f64) / 2.;
        let mut first = if is_at_top { top } else { middle };
        if let Some(behind) = self.behind(legend) {
            let long = if is_across { longest.min(width) } else { width };
            let around = [left + (width - long) / 2., first, long, tall];
            let place = if given.is_some() {
                [left, top, width, height]
            } else {
                around
            };
            self.shape(place, 0., RECT, &behind, "");
        }
        for row in rows {
            let from = if by_hand.is_some() { 4. } else { 8. };
            let mut x = left + if is_across { (width - row.long) / 2. } else { from };
            let high = row.high + more;
            let y = first + high / 2.;
            for (said, key) in row.names {
                let long = look.size * mark;
                if let Some(line) = &key.line {
                    let within = [x, y - 1., x + long, y + 1.];
                    self.path(within, &through([[x, y], [x + long, y]], within), line);
                }
                if let Some(its) = &key.mark {
                    let size = match key.line {
                        Some(_) => its.size,
                        None if its.size > 0. => its.size.min(look.size),
                        None => look.size * 0.6,
                    };
                    let its = Mark { size, ..its.clone() };
                    self.put(&its, [[x + long / 2., y]].into_iter());
                }
                let wide = look.long(&said);
                let name = [x + look.size * before, first, wide * 1.5, high];
                let placed = Placed {
                    along: "l",
                    ..Placed::default()
                };
                self.say(&said, name, &look, placed);
                x += wide + look.size * (before + apart);
            }
            first += high;
        }
    }

    /// What is told by the point `at` of `series`, if anything is, how it looks, where it is to be and how far it was moved
    /// from there. `share` is that of the point in all of them, for a pie.
    fn told_by<'a>(
        &self,
        plot: &Plot<'a, '_>,
        series: &Series<'a, '_>,
        (at, name): (usize, &str),
        share: Option<f64>,
        look: &Look,
    ) -> Option<(String, Look, Option<&'a str>, [f64; 2])> {
        if at >= MOST_LABELS {
            return None;
        }
        let all = child(series.node, "dLbls").or_else(|| child(plot.node, "dLbls"))?;
        let is_it = |its: &Node| val(*its, "idx").and_then(as_number) == Some(at as f64);
        let own = children(all, "dLbl").find(is_it);
        let told = |what: &str| own.and_then(|its| val(its, what)).or_else(|| val(all, what));
        let is_told = |what: &str| is_set(own.filter(|its| child(*its, what).is_some()).unwrap_or(all), what);
        if is_told("delete") {
            return None;
        }
        let mut look = self.look(look, all);
        look.behind = self.behind(all);
        if let Some(own) = own {
            let behind = if child(own, "spPr").is_some() {
                self.behind(own)
            } else {
                look.behind.take()
            };
            look = self.look(&look, own);
            look.behind = behind;
        }
        let place = told("dLblPos");
        let by_hand = own.and_then(|its| child(child(its, "layout")?, "manualLayout"));
        let by = |[way, mode]: [&str; 2], side: f64| {
            let layout = by_hand.filter(|its| val(*its, mode) != Some("edge"));
            layout.and_then(|its| val(its, way)).and_then(as_number).unwrap_or(0.) * side
        };
        let moved = [by(["x", "xMode"], self.size[0]), by(["y", "yMode"], self.size[1])];
        let format = [own, Some(all)]
            .into_iter()
            .flatten()
            .find_map(|its| child(its, "numFmt"));
        let format = format.filter(|its| !is_on(its.attribute("sourceLinked")));
        let format = format.and_then(|its| its.attribute("formatCode"));
        let value = || {
            let value = series.values.get(at).copied().flatten()?;
            // That of the shares, if both are told.
            let format = format.filter(|its| !is_told("showPercent") || !its.contains('%'));
            let format = format.or(series.formats.get(&at).copied());
            let up = plot.node.parent().and_then(|area| plot.axes(area)[1]);
            Some(plot.told_on(up, value, format.unwrap_or(series.format)))
        };
        let share = || {
            let format = format.filter(|its| its.contains('%')).unwrap_or("0%");
            Some(written(share?, 0., format))
        };
        if let Some(said) = own.and_then(|its| child(its, "tx")) {
            let field = |its: Node| match its.attribute("type")? {
                "SERIESNAME" => Some(series.name.clone()),
                "CATEGORYNAME" | "XVALUE" => Some(name.to_owned()),
                "VALUE" | "YVALUE" => value(),
                "PERCENTAGE" => share(),
                "CELLRANGE" => {
                    let range = series.node.descendants().find(|its| is(*its, "datalabelsRange"));
                    let (cells, _) = kept(range?)?;
                    Some(cells.get(at).copied().flatten().unwrap_or_default().to_owned())
                }
                "CELLREF" => {
                    let id = its.attribute("id")?;
                    let mut cells = own?.descendants().filter(|its| is(*its, "dlblFTEntry"));
                    let cell = cells.find(|its| child(*its, "txfldGUID").and_then(|its| its.text()) == Some(id))?;
                    let kept = child(cell, "dlblFieldTableCache")?;
                    let value = kept.descendants().find(|its| is(*its, "v"))?;
                    Some(value.text().unwrap_or_default().to_owned())
                }
                _ => None,
            };
            return Some((told_with(said, &field), look, place, moved));
        }
        let mut said = Vec::new();
        if is_told("showSerName") {
            said.push(series.name.clone());
        }
        if is_told("showCatName") {
            said.push(name.to_owned());
        }
        if is_told("showVal") {
            said.push(value()?);
        }
        if is_told("showPercent") {
            said.extend(share());
        }
        let between = own
            .into_iter()
            .chain([all])
            .find_map(|its| child(its, "separator")?.text());
        let is_in_rows = is_told("showPercent") && !is_told("showVal");
        let between = between.unwrap_or(if is_in_rows { "\n" } else { ", " });
        (!said.is_empty()).then(|| (said.join(between), look, place, moved))
    }

    /// Where `spot` is after it was moved as far as `by`, which is not out of the chart.
    fn moved(&self, spot: [f64; 2], by: [f64; 2]) -> [f64; 2] {
        if by == [0.; 2] {
            return spot;
        }
        [0, 1].map(|its| (spot[its] + by[its]).max(0.).min(self.size[its]))
    }

    fn label(&mut self, label: &Label) {
        let [left, top, right, bottom] = label.place();
        let wide = right - left;
        // With room for letters wider than most.
        let more = wide * 0.5 + 4.;
        let (left, along) = match label.way[0] {
            way if way > 0. => (left, "l"),
            way if way < 0. => (left - more, "r"),
            _ => (left - more / 2., "ctr"),
        };
        let placed = Placed {
            along,
            ..Placed::default()
        };
        self.say(&label.said, [left, top, wide + more, bottom - top], &label.look, placed);
    }

    /// Moves those of `labels` that are at `outside` away from `middle`, up or down, until none of them is over another.
    fn move_apart(&self, labels: &mut [Label], mut outside: Vec<usize>, middle: f64) {
        let far = |its: &Label| (its.spot[1] - middle).abs();
        outside.sort_by(|one, other| far(&labels[*one]).total_cmp(&far(&labels[*other])));
        let mut placed: Vec<Edges> = Vec::new();
        for at in outside {
            let label = &mut labels[at];
            let first = label.spot[1];
            for _ in 0..placed.len() {
                let [left, top, right, bottom] = label.place();
                let is_over = |its: &&Edges| {
                    let is_beside = left >= its[RIGHT] || its[LEFT] >= right;
                    !is_beside && top < its[BOTTOM] - 0.01 && its[TOP] + 0.01 < bottom
                };
                let Some(other) = placed.iter().find(is_over) else {
                    break;
                };
                label.spot[1] += if first < middle {
                    other[TOP] - bottom
                } else {
                    other[BOTTOM] - top
                };
            }
            let place = label.place();
            if place[TOP] < 0. || place[BOTTOM] > self.size[1] {
                label.spot[1] = first;
            }
            placed.push(label.place());
        }
    }

    fn pie(&mut self, plot: &Plot, inside: Edges, inner: Option<Edges>, look: &Look) {
        let is_ring = is(plot.node, "doughnutChart");
        let names = plot.names();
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
            let own = own_points(series, &["explosion"]);
            let apart = |at: usize| {
                let its = own.get(&at).copied().unwrap_or(series.node);
                let its = val(its, "explosion").and_then(as_number).unwrap_or(0.);
                its.clamp(0., 400.) / 100.
            };
            for (at, share) in shares(series).into_iter().enumerate().filter(|its| its.1 > 0.) {
                let name = names.get(at).map_or("", String::as_str);
                let told = self.told_by(plot, series, (at, name), Some(share), look);
                let told = told.map(|(said, look, place, by)| {
                    let most = (self.size[0] * 0.25).max(look.size * 4.);
                    (look.in_rows(&said, most), look, place, by)
                });
                // Of rings, the one around the others alone is in parts.
                let is_apart = ring + 1 == rings && share < 1.;
                slices.push(Slice {
                    ring: ring as f64,
                    paint: self.filled(plot, series, Some(at)),
                    turn,
                    share,
                    apart: if is_apart { apart(at) } else { 0. },
                    told,
                });
                turn += share;
            }
        }
        let labels = plot.series.first().and_then(|its| child(its.node, "dLbls"));
        let labels = labels.or_else(|| child(plot.node, "dLbls"));
        let line = labels.filter(|its| is_set(*its, "showLeaderLines"));
        let line = line.map(|its| self.line([child(its, "leaderLines"), None], 9_525., FAINT));

        let [left, top, right, bottom] = inner.unwrap_or(inside);
        let center = [(left + right) / 2., (top + bottom) / 2.];
        let hole = val(plot.node, "holeSize").and_then(as_number).unwrap_or(50.);
        let hole = if is_ring { hole.clamp(1., 90.) / 100. } else { 0. };
        // How far the two edges of a slice are from its middle, where that is, and where what is told in it is.
        let edges = |its: &Slice, radius: f64| {
            let deep = radius * (1. - hole) / rings as f64;
            let near = radius * hole + deep * its.ring;
            [near, near + deep]
        };
        let start = |its: &Slice, radius: f64| toward(center, its.middle(), radius * its.apart);
        let in_it = |its: &Slice, place: Option<&str>, radius: f64| {
            let [near, far] = edges(its, radius);
            let far = match place {
                _ if is_ring => (near + far) / 2.,
                Some("inEnd") => far * 0.8,
                _ => far * 0.62,
            };
            toward(start(its, radius), its.middle(), far)
        };

        // By a slice too thin for what is told by it, or where the chart has them, that is outside.
        let is_told_outside = |its: &Slice| {
            let is_there = its.told.as_ref().is_some_and(|its| its.2 == Some("outEnd"));
            !is_ring && (is_there || its.is_told_anywhere() && its.share < 0.08)
        };
        let mut is_outside: Vec<bool> = slices.iter().map(is_told_outside).collect();
        let most = slices.iter().map(|its| its.apart).fold(0., f64::max);
        let radius = loop {
            let share = match inner {
                Some(_) => 1.,
                None if is_outside.contains(&true) => 0.8,
                None => 0.95,
            };
            let radius = ((right - left).min(bottom - top) / 2. * share).max(5.) / (1. + most);
            // So is what would be over what is told in another one, by the thinner of the two.
            let mut placed: Vec<(usize, Edges)> = Vec::new();
            let mut over = Vec::new();
            for (at, slice) in slices.iter().enumerate().filter(|(at, _)| !is_outside[*at]) {
                let Some((said, look, place, _)) = slice.told.as_ref().filter(|its| its.3 == [0.; 2]) else {
                    continue;
                };
                let [x, y] = in_it(slice, *place, radius);
                let gap = if look.behind.is_some() { AROUND } else { 0. };
                let [across, down] = [look.long(said) / 2. + gap, look.high(said) / 2. + gap];
                let sides = [x - across, y - down, x + across, y + down];
                for (before, its) in &placed {
                    let is_beside = sides[LEFT] >= its[RIGHT] || its[LEFT] >= sides[RIGHT];
                    if is_beside || sides[TOP] >= its[BOTTOM] || its[TOP] >= sides[BOTTOM] {
                        continue;
                    }
                    let mut both = [(at, slice), (*before, &slices[*before])];
                    both.sort_by(|(_, one), (_, other)| one.share.total_cmp(&other.share));
                    let thinner = both.iter().find(|(_, its)| !is_ring && its.is_told_anywhere());
                    over.extend(thinner.map(|(at, _)| *at));
                }
                placed.push((at, sides));
            }
            if over.is_empty() {
                break radius;
            }
            for at in over {
                is_outside[at] = true;
            }
        };

        let whole = radius * (1. + most);
        let within = around([[-whole; 2], [whole; 2]].map(|by| [center[0] + by[0], center[1] + by[1]]));
        let mut labels = Vec::new();
        let mut outside = Vec::new();
        for (slice, is_outside) in slices.into_iter().zip(is_outside) {
            let ([near, far], start) = (edges(&slice, radius), start(&slice, radius));
            // A whole circle would end where it begins.
            let long = slice.share.min(0.9999);
            let [first, last] = [slice.turn, slice.turn + long];
            let mut steps = step("moveTo", &[toward(start, first, far)], within) + &arc(far, first, long);
            if is_ring {
                steps += &step("lnTo", &[toward(start, last, near)], within);
                steps += &arc(near, last, -long);
            } else {
                steps += &step("lnTo", &[start], within);
            }
            self.path(within, &(steps + "<a:close/>"), &slice.paint);

            let is_told_anywhere = !is_ring && slice.is_told_anywhere();
            let place = slice.told.as_ref().and_then(|its| its.2);
            let (inside, middle) = (in_it(&slice, place, radius), slice.middle());
            let Some((said, look, _, by)) = slice.told else {
                continue;
            };
            // PowerPoint counts how far one was moved from there.
            let is_from_edge = by != [0.; 2] && is_told_anywhere;
            let (spot, way) = if is_outside || is_from_edge {
                let edge = toward(start, middle, far);
                let end = self.moved(edge, by);
                let is_away = (end[0] - start[0]).hypot(end[1] - start[1]) > far * 1.1;
                if let Some(line) = line.as_ref().filter(|_| is_away && by[0].hypot(by[1]) > look.size) {
                    let within = around([edge, end]);
                    self.path(within, &through([edge, end], within), line);
                }
                (edge, away(edge, start))
            } else {
                (inside, [0.; 2])
            };
            if way != [0.; 2] && by == [0.; 2] {
                outside.push(labels.len());
            }
            labels.push(Label {
                said,
                spot: self.moved(spot, by),
                way,
                look,
            });
        }
        self.move_apart(&mut labels, outside, center[1]);
        for label in &labels {
            self.label(label);
        }
    }

    fn radar<'a, 'i: 'a>(
        &mut self,
        plot: &Plot<'a, 'i>,
        area: Node<'a, 'i>,
        inside: Edges,
        inner: Option<Edges>,
        look: &Look,
    ) {
        let names = plot.names();
        let [axis, up] = plot.axes(area);
        let of_names = axis.map_or(look.clone(), |its| self.look(look, its));
        let of_values = up.map_or(look.clone(), |its| self.look(look, its));
        let [left, top, right, bottom] = inner.unwrap_or(inside);
        let center = [(left + right) / 2., (top + bottom) / 2.];
        let around_it = if inner.is_some() { 0. } else { of_names.size * 2. };
        let radius = ((right - left).min(bottom - top) / 2. - around_it).max(5.);
        let within = around([[-radius; 2], [radius; 2]].map(|by| [center[0] + by[0], center[1] + by[1]]));
        let ends = ends(plot.reach(&[]));
        let room = (radius / of_values.size / 1.5).clamp(2., MOST_STEPS);
        let scale = Scale::of(up, ends, room, plot.extent(true));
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
            let spots = spans.iter().enumerate();
            let spots: Vec<_> = spots.map(|(at, its)| its.map(|its| on(at, its[1]))).collect();
            let gap = spots.iter().position(Option::is_none);
            let steps: String = match gap.filter(|_| !is_filled && plot.blanks() != "span") {
                // From after one that is missing, around to that.
                Some(gap) => {
                    let ring = [&spots[gap..], &spots[..gap]].concat();
                    let runs = ring.split(Option::is_none).filter(|run| run.len() > 1);
                    runs.map(|run| through(run.iter().copied().flatten(), within)).collect()
                }
                None => through(spots.iter().copied().flatten(), within) + "<a:close/>",
            };
            let paint = if is_filled {
                self.filled(plot, series, None)
            } else {
                self.lined(series, None)
            };
            self.path(within, &steps, &paint);
            self.marks(plot, series, &spots);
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
        let has_values = up.is_some_and(|its| !is_set(its, "delete") && val(its, "tickLblPos") != Some("none"));
        let format = format_of(up)
            .or(plot.series.first().map(|its| its.format))
            .unwrap_or("General");
        if let Some((unit, said)) = up.filter(|_| has_values).and_then(unit_told) {
            let look = self.look(&of_values, unit);
            // Where nothing else is: what is around the middle leaves the corners.
            let place = [left, top, look.long(&said) * 1.1 + 4., look.high(&said)];
            let placed = Placed {
                along: "l",
                ..Placed::default()
            };
            self.say(&said, place, &look, placed);
        }
        for step in steps.into_iter().filter(|_| has_values) {
            self.label(&Label {
                said: plot.told_on(up, step, format),
                spot: on(0, step),
                way: [-1., 0.],
                look: of_values.clone(),
            });
        }
    }

    /// Draws `plots` with their axes: `inside` a place that has room for what is told along them too, or in `inner`.
    /// Without that, what is left for the values is of `size`, if that is known already.
    fn on_axes<'a, 'i: 'a>(
        &mut self,
        plots: &[Plot<'a, 'i>],
        area: Node<'a, 'i>,
        mut inside: Edges,
        inner: Option<Edges>,
        look: &Look,
        size: Option<[f64; 2]>,
    ) {
        let sides = |inside: Edges| {
            let [left, top, right, bottom] = inner.unwrap_or(inside);
            [right - left, bottom - top]
        };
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
            let (ends, extent) = (ends(values), plot.extent(is_up));
            // Of what is told along them it is not known at first how large that is.
            let left = if inner.is_some() { 1. } else { 0.8 };
            let [across, down] = size.unwrap_or(sides(inside).map(|side| side * left));
            // PowerPoint has about as many.
            let room = if is_up != is_lying {
                down / look.size / 1.3
            } else {
                let format = how(axis, plot, is_up);
                let steps = Scale::of(axis, ends, MOST_STEPS, extent).steps().into_iter();
                let long = steps.map(|step| look.long(&plot.told_on(axis, step, &format)));
                across / (long.fold(0., f64::max) + look.size * 3.)
            };
            Scale::of(axis, ends, room.clamp(1., MOST_STEPS), extent)
        };
        let in_a_row = plots.iter().zip(&axes).filter(|(plot, _)| plot.kind != Kind::Scatter);
        let names = in_a_row.map(|(plot, axes)| (plot.has_names(), plot.names_in(format_of(axes[0]))));
        let names: Vec<_> = names.collect();
        let count = names.iter().map(|its| its.1.len()).max().unwrap_or(0);
        // One of them may leave to another what its points are called.
        let names = names.into_iter().rev().max_by_key(|(has, its)| (*has, its.len()));
        let mut names = names.map(|its| its.1).unwrap_or_default();
        names.resize_with(count, Name::default);
        let is_at_ends = |its: Option<Node>| its.and_then(|its| val(its, "crossBetween")) == Some("midCat");
        let is_between = plots.iter().any(|its| its.kind == Kind::Bar) || !axes.iter().any(|its| is_at_ends(its[1]));
        // One of them may leave to another on the same axis what days they are of.
        let days = |axis: Option<Node>| {
            let on_it = plots.iter().zip(&axes).filter(|(_, axes)| axes[0] == axis);
            on_it
                .filter_map(|(plot, _)| plot.days(axis))
                .find(|its| its.len() == names.len())
        };
        let numbers = |axis: Option<Node>| {
            let on_it = plots.iter().zip(&axes).filter(|(_, axes)| axes[0] == axis);
            let on_it = on_it.filter(|(plot, _)| plot.kind == Kind::Scatter);
            let all = on_it.flat_map(|(plot, _)| plot.series.iter().flat_map(move |its| plot.along(its)));
            all.flatten().collect::<Vec<f64>>()
        };
        let alongs: Vec<Along> = (plots.iter().zip(&axes))
            .map(|(plot, axes)| {
                if plot.kind != Kind::Scatter {
                    return Along::of(axes[0], days(axes[0]), names.len(), is_between);
                }
                Along {
                    scale: Some(scale(axes[0], plot, false, numbers(axes[0]))),
                    spots: Vec::new(),
                    each: 0.,
                }
            })
            .collect();
        let on_one = |its: Option<Node>| {
            let on_it = plots.iter().zip(&axes).zip(&alongs);
            let on_it = on_it.filter(|((_, axes), _)| axes[1] == its);
            on_it
                .flat_map(|((plot, _), along)| plot.reach(&along.spots))
                .collect::<Vec<f64>>()
        };
        let ups: Vec<Scale> = (plots.iter().zip(&axes))
            .map(|(plot, axes)| scale(axes[1], plot, true, on_one(axes[1])))
            .collect();

        let mut shown: Vec<Axis> = Vec::new();
        for (at, plot) in plots.iter().enumerate() {
            for is_up in [false, true] {
                let Some(node) = axes[at][usize::from(is_up)] else {
                    continue;
                };
                if is_set(node, "delete") || shown.iter().any(|its| its.node == node) {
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
                let format = how(Some(node), plot, is_up);
                let scale = if is_up { Some(up) } else { along.scale.as_ref() };
                let mut told: Vec<(f64, Name)> = match scale {
                    Some(its) => its
                        .steps()
                        .into_iter()
                        .map(|step| {
                            let name = Name {
                                its: plot.told_on(Some(node), step, &format),
                                ..Name::default()
                            };
                            (its.at(step), name)
                        })
                        .collect(),
                    None => {
                        let in_order = along.in_order(names.len()).into_iter();
                        in_order
                            .filter_map(|at| Some(((*along.spots.get(at)?)?, names[at].clone())))
                            .collect()
                    }
                };
                let skipped = val(node, "tickLblSkip")
                    .and_then(|its| its.parse::<usize>().ok())
                    .unwrap_or(1)
                    .max(1);
                let mut at = 0..;
                told.retain(|_| place != Some("none") && at.next().is_some_and(|at: usize| at.is_multiple_of(skipped)));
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
        // How far each side of the chart is from where it was when what is told there was placed.
        let mut moved = [0.; 4];
        // What is told at the end of an axis is in all that there is here, as half of it is beyond that end.
        let whole = inside;
        let mut half_at = [0_f64; 4];
        if self.by_hand(Some(area)).is_none() && !shown.iter().any(|its| its.side == RIGHT) {
            cut(&mut inside, RIGHT, 6.);
        }
        for axis in &shown {
            let is_upright = matches!(axis.side, LEFT | RIGHT);
            let title = child(axis.node, "title").map(|its| {
                let said = child(its, "tx").map(self::told);
                (
                    its,
                    said.unwrap_or_else(|| i18n::text("viewer-chart-axis-title").into_owned()),
                )
            });
            for (title, said) in [title, unit_told(axis.node)].into_iter().flatten() {
                if said.trim().is_empty() {
                    continue;
                }
                let mut look = self.look(&axis.look, title);
                look.behind = self.behind(title);
                let body = at(title, &["tx", "rich", "bodyPr"]).or_else(|| at(title, &["txPr", "bodyPr"]));
                let way = match body.and_then(|its| its.attribute("vert")) {
                    Some("eaVert" | "wordArtVertRtl") => "eaVert",
                    _ if !is_upright || body.and_then(|its| number(its, "rot")) == Some(0.) => "horz",
                    _ => "vert270",
                };
                let [across, down] = sides(inside);
                let deep = if is_upright && way == "horz" {
                    (look.long(&said) * 1.1).min(across * 0.3)
                } else if is_upright {
                    look.high_in(&said, down, across * 0.3)
                } else {
                    look.high_in(&said, across, down * 0.3)
                };
                let place = cut(&mut inside, axis.side, deep + 4.);
                let (side, place) = match self.by_hand(Some(title)) {
                    Some(([x, y], _)) => {
                        let (long, high) = (look.long(&said) * 1.1, look.high(&said));
                        let [wide, high] = if way == "horz" { [long, high] } else { [high, long] };
                        (None, [x, y, wide, high])
                    }
                    None => (Some(axis.side), place),
                };
                titles.push((side, place, said, look, way));
            }

            let mut look = axis.look.clone();
            let [across, down] = sides(inside);
            // How much there is beside the values, if they have a place of their own.
            let way = if matches!(axis.side, LEFT | TOP) { 1. } else { -1. };
            let free = inner.map(|its| (its[axis.side] - inside[axis.side]) * way - 5.);
            let names: Vec<String> = axis.names.iter().map(|its| its.1.whole()).collect();
            let widest = names.iter().map(|its| look.long(its)).fold(0., f64::max);
            if widest == 0. {
                continue;
            }
            let tall = size.map_or(down, |its| its[1]);
            let mut slot = (axis.each * if is_upright { tall } else { across }).max(0.01);
            // How much narrower the chart is for that, with names that are level.
            let mut narrower = [0_f64; 2];
            if !is_upright && inner.is_none() {
                let [before, after] = [inside[LEFT] - whole[LEFT], whole[RIGHT] - inside[RIGHT]];
                for (&(spot, _), name) in axis.names.iter().zip(&names) {
                    let long = look.long(name);
                    let half = if axis.may_turn { long.min(slot) } else { long } / 2.;
                    let left = (half - before - spot * across) / (1. - spot).max(0.01);
                    let right = (half - after - (1. - spot) * across) / spot.max(0.01);
                    narrower = [narrower[0].max(left), narrower[1].max(right)];
                }
            }
            let narrower = narrower.map(|its| its.min(across * 0.2));
            let slot_then = (axis.each * (across - narrower[0] - narrower[1])).max(0.01);
            let mut slant = None;
            let (each, deep) = if is_upright {
                let room = match free.filter(|_| axis.may_turn) {
                    Some(free) => [free.max(look.size * 4.); 2],
                    None => [across * 0.35, across * 0.5],
                };
                let (smaller, wide, high) = look.beside(&names, room, slot);
                look = smaller;
                let half = look.size * 0.6;
                for (&(spot, _), _) in axis.names.iter().zip(&names).filter(|its| !its.1.is_empty()) {
                    half_at[TOP] = half_at[TOP].max(half - (1. - spot) * down);
                    half_at[BOTTOM] = half_at[BOTTOM].max(half - spot * down);
                }
                // There is nothing of a number below its row.
                (if axis.may_turn { high } else { look.size * 1.1 }, wide)
            } else if !axis.may_turn {
                slot = slot_then;
                (widest * 1.1 + look.size, look.size * 1.3)
            } else {
                let turned = at(axis.node, &["txPr", "bodyPr"]).and_then(|its| number(its, "rot"));
                // One larger than a right angle is for the program to choose.
                let turned = turned.filter(|its| *its != 0. && its.abs() <= 5_400_000.);
                // Those that are nearly level would be over one another.
                let turn = turned.map_or(-45., |its| (its.abs() / 60_000.).max(15.).copysign(its));
                let long = |name: &String| look.long(&name.replace('\n', " "));
                let widest = names.iter().map(long).fold(0., f64::max);
                let room = free.map_or((down * 0.5).max(look.size), |free| free.max(look.size * 3.));
                let its = Slant::of(turn, axis.side == BOTTOM, widest, room);
                let least = if widest > its.long { 0.7 } else { 1. };
                let level = look.below(&names, slot_then, room, least);
                if let Some((smaller, high)) = level.filter(|_| turned.is_none()) {
                    look = smaller;
                    slot = slot_then;
                    (0., high)
                } else {
                    // The first of them, or the last, may go on beside the chart, which is narrower then.
                    let [across_it, down_it] = its.way.map(f64::abs);
                    let is_left = its.way[0] < 0.;
                    let beyond = axis.names.iter().zip(&names).map(|(&(spot, _), name)| {
                        let long = long(name).min(its.long) * across_it;
                        let from = inside[LEFT] + spot * across;
                        if is_left {
                            (long - from) / (1. - spot).max(0.01)
                        } else {
                            (from + long - self.size[0]) / spot.max(0.01)
                        }
                    });
                    let beyond = beyond.fold(0., f64::max).min(across * 0.2);
                    let is_narrower = across_it > 0.01 && inner.is_none();
                    let beyond = if is_narrower { beyond } else { 0. };
                    let side = if is_left { LEFT } else { RIGHT };
                    cut(&mut inside, side, beyond);
                    moved[side] += if is_left { beyond } else { -beyond };
                    slot = (axis.each * (across - beyond)).max(0.01);
                    let high = its.long * down_it + look.size * across_it;
                    slant = Some(its);
                    ((look.size / down_it).min(widest), high)
                }
            };
            if slant.is_none() {
                let [left, right] = narrower;
                cut(&mut inside, LEFT, left);
                cut(&mut inside, RIGHT, right);
                moved[LEFT] += left;
                moved[RIGHT] -= right;
            }
            let every = (each / slot).ceil().max(1.);
            let place = cut(&mut inside, axis.side, deep + 5.);
            told.push((axis, look, place, axis.each * every, slot * every, slant));
        }
        if let Some(inner) = inner {
            for side in [LEFT, TOP, RIGHT, BOTTOM] {
                moved[side] += inner[side] - inside[side];
            }
            inside = inner;
        } else {
            let lower = (whole[TOP] + half_at[TOP] - inside[TOP]).max(0.);
            let higher = (inside[BOTTOM] + half_at[BOTTOM] - whole[BOTTOM]).max(0.);
            cut(&mut inside, TOP, lower);
            cut(&mut inside, BOTTOM, higher);
            moved[TOP] += lower;
            moved[BOTTOM] -= higher;
        }
        inside[RIGHT] = inside[RIGHT].max(inside[LEFT] + 1.);
        inside[BOTTOM] = inside[BOTTOM].max(inside[TOP] + 1.);
        let [left, top, right, bottom] = inside;
        if size.is_none() && inner.is_none() {
            // Now it is known how many of the values may be told along that.
            let size = Some([right - left, bottom - top]);
            return self.on_axes(plots, area, whole, None, look, size);
        }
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
                    along.spots.iter().flatten().map(|spot| spot + half).collect()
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
                _ => self.lines(plot, &on, &mut labels),
            }
        }

        for axis in &shown {
            let line = self.line_of(axis.node);
            let steps = through(axis.line.map(|[along, up]| field.spot(along, up)), inside);
            self.path(inside, &steps, &line);
        }
        for (axis, look, place, each, wide, slant) in told {
            let mut last = "";
            // Not all days are as far from the one before them.
            let mut before = f64::INFINITY;
            for (spot, name) in &axis.names {
                if (spot - before).abs() < each * 0.99 {
                    continue;
                }
                before = *spot;
                // What is over more than one is told with the first of those that are told.
                let mut said = if name.of == last {
                    name.its.clone()
                } else {
                    name.whole()
                };
                last = &name.of;
                if said.is_empty() {
                    continue;
                }
                let [mut x, mut y, width, height] = place;
                if matches!(axis.side, LEFT | RIGHT) {
                    x += moved[axis.side];
                } else {
                    y += moved[axis.side];
                }
                let (place, placed) = match (axis.side, &slant) {
                    (LEFT | RIGHT, _) => {
                        let middle = bottom - spot * (bottom - top);
                        let (x, along) = if axis.side == LEFT { (x, "r") } else { (x + 5., "l") };
                        let placed = Placed {
                            along,
                            ..Placed::default()
                        };
                        ([x, middle - wide / 2., width - 5., wide], placed)
                    }
                    (side, Some(slant)) => {
                        let middle = left + spot * (right - left);
                        let [across, down] = slant.way;
                        let room = if across < 0. { middle } else { self.size[0] - middle };
                        said = look.in_a_row(&said, slant.long.min(room / across.abs().max(0.01) + 0.01));
                        // It ends, or begins, by the axis.
                        let wide = slant.long * 1.5 + 4.;
                        let from = 5. + look.size * across.abs() / 2.;
                        let from = if side == BOTTOM { y + from } else { y + height - from };
                        let center = [middle + across * wide / 2., from + down * wide / 2.];
                        let high = look.size * 1.3;
                        let placed = Placed {
                            along: if slant.is_from_axis { "l" } else { "r" },
                            turned: slant.turned,
                            ..Placed::default()
                        };
                        ([center[0] - wide / 2., center[1] - high / 2., wide, high], placed)
                    }
                    (side, None) => {
                        let middle = left + spot * (right - left);
                        let (y, down) = if side == BOTTOM { (y + 5., "t") } else { (y, "b") };
                        let placed = Placed {
                            down,
                            ..Placed::default()
                        };
                        // Two of them do not touch.
                        let wide = wide * 0.95;
                        ([middle - wide / 2., y, wide, height - 5.], placed)
                    }
                };
                self.say(&said, place, &look, placed);
            }
        }
        for (side, [x, y, width, height], said, look, way) in titles {
            // By the middle of what is left, and not of what there was.
            let place = match side {
                Some(side @ (LEFT | RIGHT)) => {
                    let most = (self.size[0] - width).max(0.);
                    [(x + moved[side]).clamp(0., most), top, width, bottom - top]
                }
                Some(side) => {
                    let most = (self.size[1] - height).max(0.);
                    [left, (y + moved[side]).clamp(0., most), right - left, height]
                }
                None => [x, y, width, height],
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
                let Some(([from, to], middle)) = span.zip(*middle) else {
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

                let name = on.names.get(at).map(Name::whole).unwrap_or_default();
                let Some((said, look, place, by)) = self.told_by(plot, series, (at, &name), None, on.look) else {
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
                let spot = self.moved(spot, by);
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
                // Each is whole, as two of one day are over one another.
                let steps: Vec<String> = bars.into_iter().map(bar).collect();
                self.paths(within, &steps, &paint);
            }
        }
    }

    fn areas(&mut self, plot: &Plot, on: &On, labels: &mut Vec<Label>) {
        for (series, spans) in plot.series.iter().zip(plot.spans()) {
            let spot = |at: usize, end: usize| Some(on.spot((*on.along.spots.get(at)?)?, (*spans.get(at)?)?[end]));
            let in_order = on.along.in_order(spans.len());
            let over = in_order.iter().filter_map(|at| spot(*at, 1));
            let under = in_order.iter().rev().filter_map(|at| spot(*at, 0));
            let within = on.field.inside;
            let paint = self.filled(plot, series, None);
            self.path(within, &(through(over.chain(under), within) + "<a:close/>"), &paint);
            for at in 0..spans.len().min(MOST_LABELS) {
                let name = on.names.get(at).map(Name::whole).unwrap_or_default();
                let told = self.told_by(plot, series, (at, &name), None, on.look);
                if let Some(((said, look, _, by), (over, under))) = told.zip(spot(at, 1).zip(spot(at, 0))) {
                    let spot = [0, 1].map(|its| (over[its] + under[its]) / 2.);
                    labels.push(Label {
                        said,
                        spot: self.moved(spot, by),
                        way: [0.; 2],
                        look,
                    });
                }
            }
        }
    }

    /// The lines of a chart of those, or of one of points by two numbers.
    fn lines(&mut self, plot: &Plot, on: &On, labels: &mut Vec<Label>) {
        for (series, spans) in plot.series.iter().zip(plot.spans()) {
            let along = plot.along(series);
            let of_numbers = child(series.node, "xVal").and_then(kept).and_then(|its| its.1);
            // A point by two numbers is called by the first of them.
            let name = |at: usize| match (&on.along.scale, along.get(at)) {
                (Some(_), Some(Some(its))) => written(*its, plot.later, of_numbers.unwrap_or("General")),
                _ => on.names.get(at).map(Name::whole).unwrap_or_default(),
            };
            let spot = |at: usize| {
                let along = match &on.along.scale {
                    Some(scale) => scale.at((*along.get(at)?)?),
                    None => (*on.along.spots.get(at)?)?,
                };
                Some(on.spot(along, spans[at]?[1]))
            };
            let spots: Vec<Option<[f64; 2]>> = (0..spans.len()).map(spot).collect();
            let within = on.field.inside;
            let is_smooth = is_set(series.node, "smooth");
            let line = self.lined(series, None);
            // What is to come may have another line than what was.
            let own = own_points(series, &["spPr", "ln"]).into_iter();
            let own = own.map(|(at, its)| (at, self.lined(series, Some(its))));
            let own: BTreeMap<usize, String> = own.filter(|(_, its)| *its != line).collect();
            let mut parts: Vec<(Option<&String>, String)> = Vec::new();
            let whole = on.along.in_order(spots.len()).into_iter().map(|at| (at, spots[at]));
            let whole = whole.filter(|(_, its)| its.is_some() || plot.blanks() != "span");
            let whole: Vec<_> = whole.map(|(at, its)| its.map(|its| (at, its))).collect();
            for run in whole.split(Option::is_none).filter(|run| run.len() > 1) {
                let (places, run): (Vec<usize>, Vec<[f64; 2]>) = run.iter().copied().flatten().unzip();
                let from = parts.len();
                for (to, way) in (1..).zip(ways(&run, is_smooth, within)) {
                    let line = own.get(&places[to]);
                    match parts[from..].last_mut().filter(|its| its.0 == line) {
                        Some((_, steps)) => *steps += &way,
                        None => parts.push((line, step("moveTo", &run[to - 1..to], within) + &way)),
                    }
                }
            }
            if val(plot.node, "scatterStyle") != Some("marker") {
                let of_all = parts.iter().filter(|its| its.0.is_none());
                let steps: String = of_all.map(|its| its.1.as_str()).collect();
                self.path(within, &steps, &line);
                for (line, steps) in &parts {
                    if let Some(line) = line {
                        self.path(within, steps, line);
                    }
                }
            }
            self.marks(plot, series, &spots);
            let own = own_points(series, &["marker"]);
            for (at, spot) in spots.iter().enumerate().take(MOST_LABELS) {
                let told = self.told_by(plot, series, (at, &name(at)), None, on.look);
                let Some(((said, look, place, by), spot)) = told.zip(*spot) else {
                    continue;
                };
                let way = match place {
                    Some("t") => [0., -1.],
                    Some("b") => [0., 1.],
                    Some("l") => [-1., 0.],
                    Some("ctr") => [0.; 2],
                    _ => [1., 0.],
                };
                let mark = self.mark(plot, series, own.get(&at).copied());
                let half = mark.map_or(0., |its| its.size / 2.);
                let edge = [0, 1].map(|side| spot[side] + way[side] * half);
                let spot = self.moved(edge, by);
                labels.push(Label { said, spot, way, look });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_axis_has_a_place_for_all_of_its_values() {
        for (ends, its, steps) in [
            ([3., 17.], [0., 20.], 5),
            ([97., 103.], [94., 104.], 6),
            ([-4., 8.], [-5., 10.], 4),
            ([0., 0.], [0., 1.2], 7),
            // Of a chart without a number in it.
            ([f64::INFINITY, f64::NEG_INFINITY], [0., 1.2], 7),
        ] {
            let scale = Scale::of(None, ends, 6., Extent::Usual);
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

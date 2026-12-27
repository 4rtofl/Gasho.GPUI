// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Mermaid's text read into the picture it says, in the process that reads a file (`reader.rs`): `merman` lays it out
//! and writes it as an SVG, whose letters are then made shapes, for the window to paint it with no font.
//!
//! The letters are Gen Interface JP's, shipped in the app: measured in it, they are drawn in it, and stay within the
//! frames laid out around them. The colors are the app's dark ones, on a ground of their own ([`GROUND`]).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use merman::svg::{CssOverridePostprocessor, SvgOutputProfile, SvgPipeline, TextStyle};
use merman::theme::{Appearance, Color, ThemeCompiler, ThemeSelection, parse_css_color};
use merman::{MermaidConfig, ParseOptions, RenderError, Renderer};
use resvg::usvg;
use resvg::usvg::fontdb;
use serde::{Deserialize, Serialize};
use serde_json::json;
use ttf_parser::Face;

use super::super::fonts::{GEN_INTERFACE_JP, GEN_INTERFACE_JP_FILES};
use super::formats::{self, Contents};

/// The [`Format`](formats::Format) of a Mermaid.
pub(super) const FORMAT: &str = "mermaid";

/// What a diagram is painted on, as its theme below has it.
pub(super) const GROUND: u32 = 0x121212;

/// [`GROUND`], to paint over.
const UNDER: Color = {
    let [_, red, green, blue] = GROUND.to_be_bytes();
    Color::rgb(red, green, blue)
};

/// What its letters are written in, as its theme below has it.
const INK: Color = Color::rgb(0xfa, 0xfa, 0xfa);
/// What those of its notes are.
const NOTE_INK: Color = Color::rgb(0xfd, 0xe6, 0x8a);
/// What they are written in over a light ground, as `merman` has it.
const DARK_INK: Color = Color::rgb(0x0f, 0x17, 0x2a);

/// The app's dark colors. A diagram's own `theme` gives way to them, being often made for a light ground, and the colors
/// it gives its parts do not.
const THEME: &str = r##"{
    "schema_version": 2,
    "extends": "studio",
    "typography": {
        "sans": ["Gen Interface JP", "sans-serif"],
        "serif": ["Gen Interface JP", "serif"],
        "mono": ["Gen Interface JP", "monospace"]
    },
    "form": {"elevation": "flat"},
    "appearances": {"dark": {
        "seed": {
            "canvas": "#121212", "surface": "#1F1F1F", "ink": "#FAFAFA", "accent": "#60A5FA", "callout": "#332B19"
        },
        "roles": {
            "surface.container": "#181818",
            "stroke.border": "#6B6B6B",
            "stroke.connector": "#A1A1A1",
            "text.muted": "#A1A1A1",
            "text.callout": "#FDE68A"
        }
    }}
}"##;

/// How long a diagram is made before its text alone is answered, within what the app waits (`reader::WITHIN`).
const WITHIN: Duration = Duration::from_secs(20);
/// The stack it is made on, and painted on: one group in another goes deep.
pub(super) const STACK: usize = 64 * 1024 * 1024;
/// The longest SVG answered, within the answer taken from this process (`reader.rs`).
const MAX_SVG: usize = 48 * 1024 * 1024;
/// How many of its groups are one in another at most.
const MAX_DEPTH: usize = 64;
/// The most pixels the pictures in it have together: a small file says a picture of any size, and the window holds all
/// of it to paint it.
const MAX_PIXELS: f32 = 16e6;

const NO_KIND: &str = "先頭に図の種類（flowchart など）が無いので、図にできません。テキストで表示しています。";
const NOT_YET: &str = "まだ対応していない書き方があるので、図にできません。テキストで表示しています。";
const TOO_LARGE: &str = "大きすぎるので、図にできません。テキストで表示しています。";
pub(super) const TOO_LONG: &str = "図にするのに時間がかかりすぎるので、止めました。テキストで表示しています。";
pub(super) const FAILED: &str = "図にできませんでした。テキストで表示しています。";

/// A diagram, as large as it is laid out, and the text it was written as.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Diagram {
    pub(super) text: String,
    pub(super) svg: String,
    pub(super) width: f32,
    pub(super) height: f32,
}

pub(super) fn read(bytes: Vec<u8>) -> Contents {
    let text = match formats::text(bytes) {
        Contents::Text(text) if !without_mark(&text).trim().is_empty() => text,
        read => return read,
    };
    let (made, making) = mpsc::channel();
    let source = without_mark(&text).to_owned();
    let started = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || made.send(draw(&source)));
    let drawn = match started.map(|_| making.recv_timeout(WITHIN)) {
        Ok(Ok(drawn)) => drawn,
        Ok(Err(RecvTimeoutError::Timeout)) => Err(TOO_LONG.into()),
        // It panicked, or there is no thread to make it on.
        Ok(Err(RecvTimeoutError::Disconnected)) | Err(_) => Err(FAILED.into()),
    };
    match drawn {
        Ok((svg, size)) => Contents::Mermaid(Diagram {
            text,
            svg,
            width: size.width(),
            height: size.height(),
        }),
        Err(why) => Contents::OnlyText { text, why },
    }
}

/// `text` with no byte order mark, which some editors on Windows begin a file with and `merman` takes for a mistake.
fn without_mark(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// The SVG `text` says and its size, or why there is none.
fn draw(text: &str) -> Result<(String, usvg::Size), String> {
    let renderer = renderer().ok_or(FAILED)?;
    let svg = renderer.render_svg(text).map_err(|error| why(text, &error))?;
    let svg = named(&readable(svg.svg()));
    let mut tree = shaped(&svg).ok_or(FAILED)?;
    let over_light = over_light(&tree);
    if !over_light.is_empty() {
        tree = shaped(&darkened(&svg, &over_light)).ok_or(FAILED)?;
    }
    let svg = tree.to_string(&usvg::WriteOptions {
        // Enough for 32 times as large, the most it is magnified.
        coordinates_precision: 3,
        transforms_precision: 6,
        // A double quote is two bytes in the answer's JSON.
        use_single_quote: true,
        indent: usvg::Indent::None,
        attributes_indent: usvg::Indent::None,
        ..usvg::WriteOptions::default()
    });
    if svg.len() > MAX_SVG || depth(tree.root()) > MAX_DEPTH || pixels(tree.root()) > MAX_PIXELS {
        return Err(TOO_LARGE.into());
    }
    Ok((svg, tree.size()))
}

fn depth(group: &usvg::Group) -> usize {
    let inside = group.children().iter().map(|node| match node {
        usvg::Node::Group(group) => depth(group),
        usvg::Node::Text(text) => depth(text.flattened()),
        _ => 0,
    });
    1 + inside.max().unwrap_or(0)
}

/// How many pixels the pictures in it have, written in the text themselves (`data:`).
fn pixels(group: &usvg::Group) -> f32 {
    let inside = group.children().iter().map(|node| match node {
        usvg::Node::Group(group) => pixels(group),
        usvg::Node::Image(image) => image.size().width() * image.size().height(),
        _ => 0.,
    });
    inside.sum()
}

fn renderer() -> Option<Renderer> {
    let theme = ThemeCompiler::new()
        .compile_json(THEME.as_bytes(), Some(Appearance::Dark))
        .ok()?;
    let renderer = Renderer::builder()
        .with_output_profile(SvgOutputProfile::MermaidV12Parity)
        .prefer_shoal_layout()
        .with_native_theme(ThemeSelection::compiled(theme))
        // As its `theme`, how a diagram asks to be laid out and drawn gives way: it is a picture all the same.
        .with_site_config(MermaidConfig::from_value(json!({"secure": ["layout", "look"]})))
        .with_svg_pipeline(
            SvgPipeline::resvg_safe().with_postprocessor(CssOverridePostprocessor::strip_existing_important()),
        )
        .with_line_width_measurer(|text, style| Some(width(text, style)))
        .build()
        .ok()?;
    Some(renderer.with_parse_options(ParseOptions::strict()))
}

/// Why `text` is no picture, for the person who reads it.
fn why(text: &str, error: &RenderError) -> String {
    use merman::svg::RenderError as Drawing;
    let not_drawn = || {
        let kind = kind(text);
        format!("図にできるのは、フローチャートとシーケンス図です。この図（{kind}）は、テキストで表示しています。")
    };
    match error {
        RenderError::NoDiagram => NO_KIND.into(),
        RenderError::ResourceLimitExceeded(_) => TOO_LARGE.into(),
        RenderError::Parse(diagnostic) if diagnostic.is_resource_limit() => TOO_LARGE.into(),
        // It has a code of its own for no such limit: this one is a mistake as any other.
        RenderError::Parse(diagnostic) if diagnostic.terminal_safe_message().contains("edge limit exceeded") => {
            TOO_LARGE.into()
        }
        RenderError::Parse(diagnostic) => {
            let details = diagnostic.terminal_diagnostic_details();
            match details.code.as_str() {
                "merman.parse.no_diagram_detected" => NO_KIND.into(),
                "merman.parse.unsupported_diagram" => not_drawn(),
                "merman.parse.unsupported_capability" => NOT_YET.into(),
                "merman.internal.failure" => FAILED.into(),
                _ => {
                    // Of a group never closed, where it is opened, rather than the end of the text.
                    let at = details.related.first().map(|related| related.span).or(details.span);
                    let line = at.map_or_else(String::new, |at| format!("（{} 行目）", line_of(text, at.start)));
                    format!("Mermaid の文法が間違っています{line}。テキストで表示しています。")
                }
            }
        }
        RenderError::Svg(Drawing::UnsupportedDiagram { .. }) => not_drawn(),
        RenderError::Svg(
            Drawing::MissingCapability { .. }
            | Drawing::UnsupportedLayoutBackend { .. }
            | Drawing::UnsupportedLayoutConstruct { .. },
        ) => NOT_YET.into(),
        _ => FAILED.into(),
    }
}

/// The kind of diagram `text` says it is, in its own words: after its settings and what it says to who reads it.
fn kind(text: &str) -> &str {
    let mut text = text.trim_start();
    if let Some((_, rest)) = text.strip_prefix("---").and_then(|text| text.split_once("\n---")) {
        text = rest.trim_start();
    }
    while text.starts_with("%%") {
        let end = if text.starts_with("%%{") { "}%%" } else { "\n" };
        text = text.split_once(end).map_or("", |(_, rest)| rest.trim_start());
    }
    text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_')))
        .next()
        .unwrap_or_default()
}

/// The line of `text` its byte `at` is on, from 1: the last one written, for what is missing at its end.
fn line_of(text: &str, at: usize) -> usize {
    let at = at.min(text.trim_end().len());
    text.bytes().take(at).filter(|&byte| byte == b'\n').count() + 1
}

/// Gen Interface JP in 400, 500 and 600.
static FACES: LazyLock<Vec<Face<'static>>> = LazyLock::new(|| {
    GEN_INTERFACE_JP_FILES
        .iter()
        .filter_map(|&file| Face::parse(file, 0).ok())
        .collect()
});

/// How wide `text`, a line, is drawn in `style`, whatever family it names ([`shaped`]). Kerned, it is no wider.
pub(super) fn width(text: &str, style: &TextStyle) -> f64 {
    let text = &plain(text);
    let weight: u16 = match style.font_weight.as_deref() {
        Some("bold" | "bolder") => 700,
        Some(weight) => weight.parse().unwrap_or(400),
        None => 400,
    };
    let face = &FACES[match weight {
        0..=400 => 0,
        401..=500 => 1,
        _ => 2,
    }];
    let em = f64::from(face.units_per_em());
    let units: f64 = text
        .chars()
        .map(
            |c| match face.glyph_index(c).and_then(|glyph| face.glyph_hor_advance(glyph)) {
                Some(advance) => f64::from(advance),
                None if takes_no_room(c) => 0.,
                // Another font's, an emoji mostly.
                None => em * 1.25,
            },
        )
        .sum();
    units / em * style.font_size
}

/// `text` with an emoji made of several as the first of them, a flag as its letters and a number in a keycap as the
/// number, and none as how it looks: the font each is of makes one shape of all of it, and Gen Interface JP one of every
/// part, which `usvg` cannot put together ([`apart`]).
fn plain(text: &str) -> Cow<'_, str> {
    const FIRST_LETTER: u32 = 0x1f1e6;
    let is_part = |c: char| matches!(c, '\u{200d}' | '\u{20e3}' | '\u{fe0e}' | '\u{fe0f}' | '\u{1f1e6}'..='\u{1f1ff}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}');
    if !text.contains(is_part) {
        return text.into();
    }
    let is_emoji = |c: char| matches!(c, '\u{2190}'..='\u{2bff}' | '\u{1f000}'..='\u{1faff}');
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Joined to the one before it, with how it looks.
            '\u{200d}' if chars.next_if(|&c| is_emoji(c)).is_some() => {}
            '\u{20e3}' | '\u{fe0e}' | '\u{fe0f}' => {}
            '\u{1f1e6}'..='\u{1f1ff}' => plain.extend(char::from_u32(u32::from(c) - FIRST_LETTER + u32::from('A'))),
            // The color of a skin.
            '\u{1f3fb}'..='\u{1f3ff}' if plain.ends_with(is_emoji) => {}
            '\u{e0020}'..='\u{e007f}' => {}
            c => plain.push(c),
        }
    }
    plain.into()
}

/// The SVG `svg` with a light ground a sequence diagram gives some of its messages (`rect`) or actors (`box`) as a tint
/// of the ground under it: what is written over it is light, whatever the ground.
fn readable(svg: &str) -> String {
    const TAG: &str = "<rect ";
    let mut parts = svg.split(TAG);
    let mut readable = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        readable.push_str(TAG);
        let tag = part.split_once('>').map_or(part, |(tag, _)| tag);
        let fill = tag.split_once(r#"fill=""#).and_then(|(_, fill)| fill.split_once('"'));
        if tag.contains(r#"class="rect""#) && fill.is_some_and(|(fill, _)| is_light(fill)) {
            readable.push_str(r#"fill-opacity="0.2" "#);
        }
        readable.push_str(part);
    }
    readable
}

/// Whether what is written over `fill` cannot be read, as WCAG has it.
fn is_light(fill: &str) -> bool {
    parse_css_color(fill).is_some_and(|fill| INK.contrast(fill.composite(UNDER, 1.)) < 4.5)
}

/// What the letters of an SVG are called by, before their name: of a `text`, its number ([`parts`]), and of a label,
/// which `merman` writes in the `defs` for one `use` to show it, what that calls it. `usvg` drops the names in the `defs`.
const LETTERS: &str = "gasho-letters-";

/// `svg` with each of its `text`s and `use`s called by its name.
fn named(svg: &str) -> String {
    let mut named = String::with_capacity(svg.len() + svg.len() / 8);
    for (part, text) in parts(svg) {
        let label = part
            .split_once(r##" href="#"##)
            .and_then(|(_, label)| label.split_once('"'));
        let _ = match (part.strip_prefix("<text "), part.strip_prefix("<use "), text, label) {
            _ if part.contains(r#" id=""#) => named.write_str(part),
            (Some(rest), _, Some(text), _) => write!(named, r#"<text id="{LETTERS}{text}" {rest}"#),
            (_, Some(rest), _, Some((label, _))) => write!(named, r#"<use id="{LETTERS}{label}" {rest}"#),
            _ => named.write_str(part),
        };
    }
    named
}

/// The names of the letters of `tree` written light over a light ground. `merman` writes them dark over a fill of their
/// own part, but not where that is seen through, nor where it has none and what it is in has a light one.
fn over_light(tree: &usvg::Tree) -> HashSet<String> {
    let mut painted = Painted::default();
    painted.add(tree.root(), 1., "");
    painted.over_light
}

/// What is painted so far.
#[derive(Default)]
struct Painted {
    grounds: Vec<(usvg::Rect, Color)>,
    some_light: bool,
    over_light: HashSet<String>,
}

impl Painted {
    /// `name` is what the letters in `group` are called, unless it is itself called otherwise.
    fn add(&mut self, group: &usvg::Group, opacity: f32, name: &str) {
        let opacity = opacity * group.opacity().get();
        let name = group.id().strip_prefix(LETTERS).unwrap_or(name);
        for node in group.children() {
            match node {
                usvg::Node::Group(group) => self.add(group, opacity, name),
                usvg::Node::Path(path) => {
                    if let Some((fill, color)) = path.fill().and_then(|fill| Some((fill, color_of(fill)?))) {
                        let [red, green, blue, _] = color.channels();
                        let alpha = (opacity * fill.opacity().get() * 255.).round() as u8;
                        let ground = Color::rgba(red, green, blue, alpha);
                        self.some_light |= takes_dark(color);
                        self.grounds.push((path.abs_bounding_box(), ground));
                    }
                }
                usvg::Node::Text(text) if self.some_light => {
                    let mut spans = text.chunks().iter().flat_map(|chunk| chunk.spans());
                    if spans.any(|span| span.fill().and_then(color_of).is_some_and(is_ink))
                        && takes_dark(self.under(text.abs_bounding_box()))
                    {
                        let name = text.id().strip_prefix(LETTERS).unwrap_or(name);
                        self.over_light.insert(name.to_owned());
                    }
                }
                usvg::Node::Text(_) | usvg::Node::Image(_) => {}
            }
        }
    }

    /// What a line at `place` is written over, of what is under all of it.
    fn under(&self, place: usvg::Rect) -> Color {
        let middle = (place.top() + place.bottom()) / 2.;
        let grounds = self.grounds.iter().filter(|(ground, _)| {
            ground.left() <= place.left()
                && place.right() <= ground.right()
                && ground.top() <= middle
                && middle <= ground.bottom()
        });
        grounds.fold(UNDER, |under, (_, ground)| ground.composite(under, 1.))
    }
}

/// The color of `fill`, where it is one.
fn color_of(fill: &usvg::Fill) -> Option<Color> {
    match fill.paint() {
        usvg::Paint::Color(color) => Some(Color::rgb(color.red, color.green, color.blue)),
        _ => None,
    }
}

/// Whether `color` is one [`THEME`] writes in, rather than the diagram's own.
fn is_ink(color: Color) -> bool {
    [INK, NOTE_INK].contains(&color)
}

/// Whether dark letters are easier to read over `ground` than light ones.
fn takes_dark(ground: Color) -> bool {
    DARK_INK.contrast(ground) > INK.contrast(ground)
}

/// `svg` with those of its `letters` that are light written dark.
fn darkened(svg: &str, letters: &HashSet<String>) -> String {
    let mut darkened = String::with_capacity(svg.len());
    let mut is_dark_label = false;
    for (part, text) in parts(svg) {
        if let Some((label, _)) = part.strip_prefix(r#"<g id=""#).and_then(|id| id.split_once('"')) {
            is_dark_label = letters.contains(label);
        }
        is_dark_label &= !part.starts_with("</defs");
        let is_dark = is_dark_label || text.is_some_and(|text| letters.contains(&text.to_string()));
        let is_to_change = match declared_fill(part) {
            Some(fill) => parse_css_color(fill).is_some_and(is_ink),
            // It is that of what it is in, or of the style sheet.
            None => part.starts_with("<text "),
        };
        let tag = ["<text ", "<tspan "].into_iter().find(|tag| part.starts_with(tag));
        let Some(tag) = tag.filter(|_| is_dark && is_to_change) else {
            darkened.push_str(part);
            continue;
        };
        // The first that is important is the one taken.
        let ink = format!("fill:{DARK_INK} !important;");
        let _ = match part.split_once(r#" style=""#) {
            Some((before, after)) => write!(darkened, r#"{before} style="{ink}{after}"#),
            None => write!(darkened, r#"{tag}style="{ink}" {}"#, &part[tag.len()..]),
        };
    }
    darkened
}

/// The `fill` the `style` of `tag` has.
fn declared_fill(tag: &str) -> Option<&str> {
    let (style, _) = tag.split_once(r#" style=""#)?.1.split_once('"')?;
    style.split(';').find_map(|declaration| {
        let (property, value) = declaration.split_once(':')?;
        let value = value.trim();
        (property.trim() == "fill").then(|| value.strip_suffix("!important").unwrap_or(value).trim_end())
    })
}

/// What joins others, picks how they look or which way they are written.
fn takes_no_room(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
        || matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Whether Gen Interface JP has no shape of `c`, and one is to be seen.
fn lacks(c: char) -> bool {
    FACES[0].glyph_index(c).is_none() && !takes_no_room(c)
}

/// What is drawn on the letter before it, as one with it.
fn is_drawn_on(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{200d}')
        || matches!(c, '\u{20d0}'..='\u{20ff}' | '\u{302a}'..='\u{302f}' | '\u{3099}' | '\u{309a}')
        || matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}' | '\u{ff9e}' | '\u{ff9f}')
        || matches!(c, '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Whether any font has one shape of `c`, whatever is beside it, as of a symbol, an emoji, or a letter of Chinese or
/// Korean.
fn is_one_shape(c: char) -> bool {
    !is_drawn_on(c)
        && (matches!(c, '\u{2010}'..='\u{2bff}' | '\u{2e80}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
            || matches!(c, '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe4f}' | '\u{ff00}'..='\u{ffef}')
            // Those of a font's own, as the marks for a terminal are, and what stands for one that could not be read.
            || matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{10ffff}' | '\u{fffc}' | '\u{fffd}')
            || matches!(c, '\u{1d400}'..='\u{1d7ff}' | '\u{1f000}'..='\u{1faff}' | '\u{20000}'..='\u{3ffff}'))
}

/// What an SVG is read with: a picture it names is not looked for on this device.
pub(super) fn options() -> usvg::Options<'static> {
    usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: usvg::ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    }
}

/// The tags of `svg` and what is between them, each with the number of the `text` it is in, or none.
fn parts(svg: &str) -> Vec<(&str, Option<usize>)> {
    let (mut parts, mut rest) = (Vec::new(), svg);
    let (mut texts, mut inside) = (0, false);
    while !rest.is_empty() {
        let is_tag = rest.starts_with('<');
        let end = if is_tag {
            let mut quote: Option<char> = None;
            rest.find(|c: char| {
                match quote {
                    None if matches!(c, '"' | '\'') => quote = Some(c),
                    Some(open) if open == c => quote = None,
                    _ => {}
                }
                quote.is_none() && c == '>'
            })
            .map_or(rest.len(), |at| at + 1)
        } else {
            rest.find('<').unwrap_or(rest.len())
        };
        let (part, after) = rest.split_at(end);
        rest = after;
        let is = |tag: &str| {
            let after = part.strip_prefix(tag);
            // Not a `textPath`.
            after.is_some_and(|after| !after.starts_with(char::is_alphabetic))
        };
        if is("<text") && !part.ends_with("/>") {
            texts += 1;
            inside = true;
        }
        parts.push((part, inside.then_some(texts)));
        inside &= !is("</text");
    }
    parts
}

/// What the family of a letter's font is called in a diagram, before its number: the OS's that has a letter Gen
/// Interface JP lacks.
const OTHER: &str = "gasho-other-";

/// What the family of a line left to `usvg` is called there: Gen Interface JP, by another name.
const WHOLE: &str = "gasho-whole";

/// `svg` with the letters Gen Interface JP lacks in spans of their own, each in the first of the others of `fonts` that
/// has it, by its number in those returned. `usvg` looks for one font for a line as a whole: it draws all of the line in
/// the one that has all of its letters, wider than it was measured, and boxes where the two make another number of
/// shapes of it, as Gen Interface JP makes one of `->`.
///
/// A line with a letter that is drawn as one with others, as Thai's and Hindi's are, is left to it ([`WHOLE`]).
fn apart(svg: &str, first: &[fontdb::ID], fonts: &mut Arc<fontdb::Database>) -> (String, Vec<fontdb::ID>) {
    let parts = parts(svg);
    let mut lacked = HashMap::<usize, HashSet<char>>::new();
    for (part, text) in &parts {
        if let Some(text) = text.filter(|_| !part.starts_with('<')) {
            let lacked = lacked.entry(text).or_default();
            lacked.extend(part.chars().filter(|&c| lacks(c)));
        }
    }
    let (lacked, whole): (HashMap<_, _>, HashMap<_, _>) =
        (lacked.into_iter()).partition(|(_, text)| text.iter().all(|&c| is_one_shape(c)));
    let find = usvg::FontResolver::default_fallback_selector();
    let mut others: Vec<fontdb::ID> = Vec::new();
    let mut other_of = HashMap::new();
    for c in lacked.into_values().flatten().collect::<HashSet<_>>() {
        if let Some(font) = find(c, first, fonts) {
            let known = others.iter().position(|other| *other == font);
            other_of.insert(
                c,
                known.unwrap_or_else(|| {
                    others.push(font);
                    others.len() - 1
                }),
            );
        }
    }

    let mut spans = String::with_capacity(svg.len() * 2);
    let mut baseline = baseline_of("");
    for (part, text) in parts {
        let Some(text) = text.filter(|_| !part.starts_with('<')) else {
            if part.starts_with("<text ") {
                baseline = baseline_of(part);
            }
            spans.push_str(part);
            continue;
        };
        if whole.contains_key(&text) {
            let _ = write!(spans, r#"<tspan style="font-family:{WHOLE}" {baseline}>{part}</tspan>"#);
            continue;
        }
        let mut open = None;
        let mut chars = part.chars().peekable();
        let mut at_first = true;
        while let Some(c) = chars.next() {
            let drawn_on = chars.peek().is_some_and(|&next| is_drawn_on(next));
            let other = other_of.get(&c).filter(|_| !drawn_on);
            if other != open {
                if open.is_some() {
                    spans.push_str("</tspan>");
                }
                if let Some(other) = other {
                    // The shapes of a line are those of its first font, among which the others' are put.
                    if at_first {
                        spans.push('\u{200b}');
                    }
                    let _ = write!(spans, r#"<tspan style="font-family:{OTHER}{other}" {baseline}>"#);
                }
                open = other;
            }
            spans.push(c);
            at_first = false;
        }
        if open.is_some() {
            spans.push_str("</tspan>");
        }
    }
    (spans, others)
}

/// What has a span of another font in the `text` whose tag is `tag` stand on the line of the letters beside it. How far
/// that is from the middle of them, by which the `text` may be placed, is up to the font.
fn baseline_of(tag: &str) -> String {
    let face = &FACES[0];
    let (ascent, descent) = (f32::from(face.ascender()), f32::from(face.descender()));
    let above = if tag.contains(r#"dominant-baseline="central""#) {
        (ascent + descent) / 2.
    } else if tag.contains(r#"dominant-baseline="middle""#) {
        face.x_height().map_or(0., f32::from) / 2.
    } else {
        return r#"dominant-baseline="no-change""#.into();
    };
    let above = above / f32::from(face.units_per_em()) * 100.;
    format!(r#"dominant-baseline="auto" alignment-baseline="auto" baseline-shift="-{above}%""#)
}

/// The SVG `svg` with its letters laid out in Gen Interface JP, and in the OS's fonts where it lacks one.
pub(super) fn shaped(svg: &str) -> Option<usvg::Tree> {
    shaped_in(svg, fontdb::Database::load_system_fonts)
}

/// [`shaped`], the OS's fonts being what `load` brings.
pub(super) fn shaped_in(svg: &str, load: impl FnOnce(&mut fontdb::Database)) -> Option<usvg::Tree> {
    let svg = &plain(svg);
    let mut fonts = fontdb::Database::new();
    let first: Vec<_> = GEN_INTERFACE_JP_FILES
        .into_iter()
        .flat_map(|file| fonts.load_font_source(fontdb::Source::Binary(Arc::new(file))))
        .collect();
    // The same by the other name: the font a line is looked at in first tells whether others are looked for.
    let mut whole = Vec::new();
    for &id in &first {
        if let Some(mut face) = fonts.face(id).cloned() {
            face.families = vec![(WHOLE.into(), fontdb::Language::English_UnitedStates)];
            whole.push(fonts.push_face_info(face));
        }
    }
    let some_lacked = svg.chars().any(lacks);
    if some_lacked {
        load(&mut fonts);
    }
    let mut fonts = Arc::new(fonts);
    let (svg, others) = if some_lacked {
        apart(svg, &first, &mut fonts)
    } else {
        (svg.to_string(), Vec::new())
    };
    let find = usvg::FontResolver::default_fallback_selector();
    let options = usvg::Options {
        font_resolver: usvg::FontResolver {
            // Whatever family a diagram names, one not measured is not drawn.
            select_font: Box::new(move |font, fonts| {
                let named = match font.families().first() {
                    Some(usvg::FontFamily::Named(name)) => name.as_str(),
                    _ => "",
                };
                let number = named
                    .strip_prefix(OTHER)
                    .and_then(|number| number.parse::<usize>().ok());
                if let Some(other) = number.and_then(|number| others.get(number)) {
                    return Some(*other);
                }
                let family = if named == WHOLE { WHOLE } else { GEN_INTERFACE_JP };
                fonts.query(&fontdb::Query {
                    families: &[fontdb::Family::Name(family)],
                    weight: fontdb::Weight(font.weight()),
                    ..fontdb::Query::default()
                })
            }),
            select_fallback: Box::new(move |c, used, fonts| {
                if !whole.contains(&used[0]) {
                    return None;
                }
                find(c, used, fonts)
            }),
        },
        fontdb: fonts,
        ..options()
    };
    usvg::Tree::from_str(&svg, &options).ok()
}

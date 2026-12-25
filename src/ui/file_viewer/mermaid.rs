// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Mermaid's text read into the picture it says, in the process that reads a file (`reader.rs`): `merman` lays it out
//! and writes it as an SVG, whose letters are then made shapes, for the window to paint it with no font.
//!
//! The letters are Gen Interface JP's, shipped in the app: measured in it, they are drawn in it, and stay within the
//! frames laid out around them. The colors are the app's dark ones, on a ground of their own ([`GROUND`]).

use std::borrow::Cow;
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

/// What its letters are written in, as its theme below has it.
const INK: Color = Color::rgb(0xfa, 0xfa, 0xfa);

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
    let tree = shaped(&readable(svg.svg())).ok_or(FAILED)?;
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
/// number. A font makes one shape of each, and Gen Interface JP one of every part: `usvg` then takes none of the shapes
/// of the other font for that line, and draws boxes in place of all its emoji.
fn plain(text: &str) -> Cow<'_, str> {
    const FIRST_LETTER: u32 = 0x1f1e6;
    let is_part = |c: char| matches!(c, '\u{200d}' | '\u{20e3}' | '\u{1f1e6}'..='\u{1f1ff}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}');
    if !text.contains(is_part) {
        return text.into();
    }
    let is_emoji = |c: char| matches!(c, '\u{2190}'..='\u{2bff}' | '\u{1f000}'..='\u{1faff}');
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // Joined to the one before it, with how it looks.
            '\u{200d}' if chars.next_if(|&c| is_emoji(c)).is_some() => {
                chars.next_if_eq(&'\u{fe0f}');
            }
            '\u{20e3}' => plain.truncate(plain.trim_end_matches('\u{fe0f}').len()),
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
    let [_, red, green, blue] = GROUND.to_be_bytes();
    parse_css_color(fill).is_some_and(|fill| INK.contrast(fill.composite(Color::rgb(red, green, blue), 1.)) < 4.5)
}

/// What joins others or picks how they look.
fn takes_no_room(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}')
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

/// The SVG `svg` with its letters laid out in Gen Interface JP, and in the OS's fonts where it lacks one.
pub(super) fn shaped(svg: &str) -> Option<usvg::Tree> {
    shaped_in(svg, fontdb::Database::load_system_fonts)
}

/// [`shaped`], the OS's fonts being what `load` brings.
pub(super) fn shaped_in(svg: &str, load: impl FnOnce(&mut fontdb::Database)) -> Option<usvg::Tree> {
    let svg = &plain(svg);
    let mut fonts = fontdb::Database::new();
    for file in GEN_INTERFACE_JP_FILES {
        fonts.load_font_source(fontdb::Source::Binary(Arc::new(file)));
    }
    let lacks = |c: char| FACES[0].glyph_index(c).is_none() && !takes_no_room(c);
    if svg.chars().any(lacks) {
        load(&mut fonts);
    }
    let options = usvg::Options {
        font_resolver: usvg::FontResolver {
            // Whatever family a diagram names, one not measured is not drawn.
            select_font: Box::new(|font, fonts| {
                fonts.query(&fontdb::Query {
                    families: &[fontdb::Family::Name(GEN_INTERFACE_JP)],
                    weight: fontdb::Weight(font.weight()),
                    ..fontdb::Query::default()
                })
            }),
            select_fallback: usvg::FontResolver::default_fallback_selector(),
        },
        fontdb: Arc::new(fonts),
        ..options()
    };
    usvg::Tree::from_str(svg, &options).ok()
}

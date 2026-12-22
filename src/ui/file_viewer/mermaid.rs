// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Mermaid's text read into the picture it says, in the process that reads a file (`reader.rs`): `merman` lays it out
//! and writes it as an SVG, whose letters are then made shapes, for the window to paint it with no font.
//!
//! The letters are Gen Interface JP's, shipped in the app: measured in it, they are drawn in it, and stay within the
//! frames laid out around them. The colors are the app's dark ones, on a ground of their own ([`GROUND`]).

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use merman::svg::{CssOverridePostprocessor, SvgOutputProfile, SvgPipeline, TextStyle};
use merman::theme::{Appearance, ThemeCompiler, ThemeSelection};
use merman::{ParseOptions, RenderError, Renderer};
use resvg::usvg;
use serde::{Deserialize, Serialize};
use ttf_parser::Face;

use super::super::fonts::{GEN_INTERFACE_JP, GEN_INTERFACE_JP_FILES};
use super::formats::{self, Contents};

/// The [`Format`](formats::Format) of a Mermaid.
pub(super) const FORMAT: &str = "mermaid";

/// What a diagram is painted on, as its theme below has it.
pub(super) const GROUND: u32 = 0x121212;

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
/// The stack it is made on: one group in another goes deep.
const STACK: usize = 64 * 1024 * 1024;
/// The longest SVG answered, within the answer taken from this process (`reader.rs`).
const MAX_SVG: usize = 48 * 1024 * 1024;
/// How many of its groups are one in another at most: the window paints it on a thread whose stack is not this one's.
const MAX_DEPTH: usize = 64;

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
        Contents::Text(text) if !text.trim().is_empty() => text,
        read => return read,
    };
    let (made, making) = mpsc::channel();
    let source = text.clone();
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

/// The SVG `text` says and its size, or why there is none.
fn draw(text: &str) -> Result<(String, usvg::Size), String> {
    let renderer = renderer().ok_or(FAILED)?;
    let svg = renderer.render_svg(text).map_err(|error| why(text, &error))?;
    let tree = shaped(svg.svg()).ok_or(FAILED)?;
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
    if svg.len() > MAX_SVG || depth(tree.root()) > MAX_DEPTH {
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

fn renderer() -> Option<Renderer> {
    let theme = ThemeCompiler::new()
        .compile_json(THEME.as_bytes(), Some(Appearance::Dark))
        .ok()?;
    let renderer = Renderer::builder()
        .with_output_profile(SvgOutputProfile::MermaidV12Parity)
        .prefer_shoal_layout()
        .with_native_theme(ThemeSelection::compiled(theme))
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
    let not_drawn = |kind: &str| {
        format!("図にできるのは、フローチャートとシーケンス図です。この図（{kind}）は、テキストで表示しています。")
    };
    match error {
        RenderError::NoDiagram => NO_KIND.into(),
        RenderError::ResourceLimitExceeded(_) => TOO_LARGE.into(),
        RenderError::Parse(diagnostic) if diagnostic.is_resource_limit() => TOO_LARGE.into(),
        RenderError::Parse(diagnostic) => {
            let details = diagnostic.terminal_diagnostic_details();
            match details.code.as_str() {
                "merman.parse.no_diagram_detected" => NO_KIND.into(),
                "merman.parse.unsupported_diagram" => not_drawn(details.diagram_type.as_deref().unwrap_or("不明")),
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
        RenderError::Svg(Drawing::UnsupportedDiagram { diagram_type }) => not_drawn(diagram_type),
        RenderError::Svg(
            Drawing::MissingCapability { .. }
            | Drawing::UnsupportedLayoutBackend { .. }
            | Drawing::UnsupportedLayoutConstruct { .. },
        ) => NOT_YET.into(),
        _ => FAILED.into(),
    }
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

/// What joins others or picks how they look.
fn takes_no_room(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}')
}

/// The SVG `svg` with its letters laid out in Gen Interface JP, and in the OS's fonts where it lacks one.
pub(super) fn shaped(svg: &str) -> Option<usvg::Tree> {
    let mut fonts = usvg::fontdb::Database::new();
    for file in GEN_INTERFACE_JP_FILES {
        fonts.load_font_source(usvg::fontdb::Source::Binary(Arc::new(file)));
    }
    let lacks = |c: char| FACES[0].glyph_index(c).is_none() && !takes_no_room(c);
    if svg.chars().any(lacks) {
        fonts.load_system_fonts();
    }
    // Whatever family a diagram names, one not measured is not drawn.
    fonts.set_sans_serif_family(GEN_INTERFACE_JP);
    fonts.set_serif_family(GEN_INTERFACE_JP);
    fonts.set_monospace_family(GEN_INTERFACE_JP);
    fonts.set_cursive_family(GEN_INTERFACE_JP);
    fonts.set_fantasy_family(GEN_INTERFACE_JP);
    let options = usvg::Options {
        font_family: GEN_INTERFACE_JP.into(),
        fontdb: Arc::new(fonts),
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(svg, &options).ok()
}

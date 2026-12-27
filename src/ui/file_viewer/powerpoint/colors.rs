// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the colors on a slide are, for what is made of them before rpptx has the slide (`powerpoint.rs`).

use std::collections::HashMap;

use oxml_drawing::color::{RgbColor, apply_color_transforms};
use roxmltree::{Document, Node};
use rpptx::{Angle, ColorTransform, OpcPackage, Percent1000};

use super::xml::{at, child, from_theme, number, text};

/// The colors a slide has names for.
#[derive(Default)]
pub(super) struct Colors {
    of_theme: HashMap<String, RgbColor>,
    /// Which of those the slide has for its text and for what is behind it.
    called: HashMap<String, String>,
}

impl Colors {
    /// Those of `part`: a slide, or what one is made after.
    pub(super) fn of(package: &OpcPackage, part: &str) -> Self {
        let mut colors = Self::default();
        for part in from_theme(package, part) {
            let Some(xml) = text(package, &part) else {
                continue;
            };
            let Ok(document) = Document::parse(&xml) else {
                continue;
            };
            let root = document.root_element();
            let called = at(root, &["clrMapOvr", "overrideClrMapping"]).or_else(|| child(root, "clrMap"));
            if let Some(called) = called.filter(|_| colors.called.is_empty()) {
                colors.called = names(called);
            }
            if let Some(scheme) = at(root, &["themeElements", "clrScheme"]) {
                colors.take(scheme);
            }
        }
        colors
    }

    /// Those of the chart that `space` is, the part `chart`, on the slide `part`, if it has a theme of its own.
    pub(super) fn of_chart(package: &OpcPackage, part: &str, chart: &str, space: Node) -> Option<Self> {
        let its = &package.get_part_rels(chart)?.items;
        let its = its.iter().find(|its| its.rel_type.ends_with("/themeOverride"))?;
        let theme = text(package, &OpcPackage::resolve_rel_target(chart, &its.target))?;
        let theme = Document::parse(&theme).ok()?;
        let mut colors = Self::of(package, part);
        colors.take(child(theme.root_element(), "clrScheme")?);
        if let Some(called) = child(space, "clrMapOvr") {
            colors.called = names(called);
        }
        Some(colors)
    }

    fn take(&mut self, scheme: Node) {
        for its in scheme.children() {
            if let Some(color) = its.first_element_child().and_then(|its| self.color(its, None)) {
                self.of_theme.insert(its.tag_name().name().to_owned(), color);
            }
        }
    }

    /// `shapes` with each color that has a name in it told by what it is.
    pub(super) fn told_in(&self, shapes: &str) -> String {
        let mut parts = shapes.split(r#"<a:schemeClr val=""#);
        let mut made = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let its = part.split_once('"');
            // No color is in another.
            match its.and_then(|(name, rest)| Some((self.named(name)?, rest))) {
                Some((color, rest)) => {
                    let rest = rest.replacen("</a:schemeClr>", "</a:srgbClr>", 1);
                    made += &format!(r#"<a:srgbClr val="{color}"{rest}"#);
                }
                None => {
                    made += r#"<a:schemeClr val=""#;
                    made += part;
                }
            }
        }
        made
    }

    /// The color that `node` tells, with `of_style` for that of what uses a style of the theme.
    pub(super) fn color(&self, node: Node, of_style: Option<RgbColor>) -> Option<RgbColor> {
        let value = node.attribute("val");
        let color = match (node.tag_name().name(), value?) {
            ("srgbClr", value) => RgbColor::parse(value).ok()?,
            ("sysClr", _) => RgbColor::parse(node.attribute("lastClr")?).ok()?,
            ("prstClr", "black") => RgbColor::new(0, 0, 0),
            ("prstClr", "white") => RgbColor::new(255, 255, 255),
            ("schemeClr", "phClr") => of_style?,
            ("schemeClr", name) => self.named(name)?,
            _ => return None,
        };
        let changes: Vec<_> = node.children().filter_map(change).collect();
        let [red, green, blue, _] = apply_color_transforms(color, &changes).rgba();
        Some(RgbColor::new(red, green, blue))
    }

    /// The color a slide calls `name`: 「tx1」, say.
    pub(super) fn named(&self, name: &str) -> Option<RgbColor> {
        let its = self.called.get(name).map_or(name, String::as_str);
        self.of_theme.get(its).copied()
    }
}

/// Which color of a theme `map` has for each name.
fn names(map: Node) -> HashMap<String, String> {
    let its = map.attributes();
    its.map(|its| (its.name().to_owned(), its.value().to_owned())).collect()
}

/// What `node`, in a color, does to it.
fn change(node: Node) -> Option<ColorTransform> {
    let of = |change: fn(Percent1000) -> ColorTransform| Some(change(Percent1000(number(node, "val")? as i32)));
    match node.tag_name().name() {
        "tint" => of(ColorTransform::Tint),
        "shade" => of(ColorTransform::Shade),
        "satMod" => of(ColorTransform::SaturationModulation),
        "satOff" => of(ColorTransform::SaturationOffset),
        "lumMod" => of(ColorTransform::LuminanceModulation),
        "lumOff" => of(ColorTransform::LuminanceOffset),
        "hueMod" => of(ColorTransform::HueModulation),
        "hueOff" => Some(ColorTransform::HueOffset(Angle(number(node, "val")? as i32))),
        "comp" => Some(ColorTransform::Complement),
        "inv" => Some(ColorTransform::Inverse),
        "gray" => Some(ColorTransform::Gray),
        _ => None,
    }
}

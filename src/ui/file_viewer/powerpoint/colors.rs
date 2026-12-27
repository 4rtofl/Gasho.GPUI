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
                let its = called.attributes();
                colors.called = its.map(|its| (its.name().to_owned(), its.value().to_owned())).collect();
            }
            let its = at(root, &["themeElements", "clrScheme"]);
            for its in its.into_iter().flat_map(|its| its.children()) {
                if let Some(color) = its.first_element_child().and_then(|its| colors.color(its, None)) {
                    colors.of_theme.insert(its.tag_name().name().to_owned(), color);
                }
            }
        }
        colors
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

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the colors on a slide are, for what is made of them before rpptx has the slide (`powerpoint.rs`).

use std::collections::HashMap;

use oxml_drawing::color::{RgbColor, apply_color_transforms};
use roxmltree::{Document, Node};
use rpptx::{Angle, ColorTransform, OpcPackage, Percent1000};

use super::xml::{Edits, at, child, children, from_theme, number, prefix, text};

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

    /// The color in the middle of the gradient `fill`, and how much of it there is, in thousandths of a hundredth.
    pub(super) fn middle(&self, fill: Node) -> Option<(RgbColor, f64)> {
        let stops = children(child(fill, "gsLst")?, "gs");
        let stops = stops.map(|its| {
            let color = its.first_element_child()?;
            let there = child(color, "alpha").and_then(|its| number(its, "val"));
            let [red, green, blue] = self.color(color, None)?.components().map(f64::from);
            Some((number(its, "pos")?, [red, green, blue, there.unwrap_or(100_000.)]))
        });
        let stops: Vec<(f64, [f64; 4])> = stops.collect::<Option<_>>()?;
        let before = stops.iter().filter(|(at, _)| *at <= 50_000.);
        let before = before.max_by(|(one, _), (other, _)| one.total_cmp(other));
        let after = stops.iter().filter(|(at, _)| *at >= 50_000.);
        let after = after.min_by(|(one, _), (other, _)| one.total_cmp(other));
        let (from, one) = *before.or(after)?;
        let (to, other) = *after.or(before)?;
        let share = if to > from { (50_000. - from) / (to - from) } else { 0. };
        let of = |at: usize| one[at] + (other[at] - one[at]) * share;
        let [red, green, blue] = [0, 1, 2].map(|at| of(at).round() as u8);
        Some((RgbColor::new(red, green, blue), of(3).clamp(0., 100_000.)))
    }

    /// The color a slide calls `name`: 「tx1」, say.
    pub(super) fn named(&self, name: &str) -> Option<RgbColor> {
        let its = self.called.get(name).map_or(name, String::as_str);
        self.of_theme.get(its).copied()
    }
}

/// What a color is called whose way of being told rpptx has nothing for, or not always.
pub(super) const OTHERS: [&str; 4] = ["prstClr", "sysClr", "hslClr", "scrgbClr"];

/// Writes the colors of `document`, the part of `xml`, that are told so by what they are. rpptx draws nothing of a shape with
/// one, nor its text.
pub(super) fn plain(xml: &str, document: &Document) -> Edits {
    let colors = document.descendants().filter_map(|node| Some((node, other(node)?)));
    colors
        .map(|(node, color)| {
            let prefix = prefix(xml, node);
            let changes = node.children().filter(Node::is_element);
            let changes: String = changes.map(|its| &xml[its.range()]).collect();
            let its = format!(r#"<{prefix}srgbClr val="{color}">{changes}</{prefix}srgbClr>"#);
            (node.range(), its)
        })
        .collect()
}

/// The color that `node` tells in one of the ways of [`OTHERS`], but for those that rpptx knows, before the changes to it.
fn other(node: Node) -> Option<RgbColor> {
    let share = |name: &str| Some((number(node, name)? / 100_000.).clamp(0., 1.));
    let color = |shares: [f64; 3]| {
        let [red, green, blue] = shares.map(|its| (its * 255.).round() as u8);
        RgbColor::new(red, green, blue)
    };
    match node.tag_name().name() {
        "prstClr" => {
            let name = node.attribute("val")?;
            (!["black", "white"].contains(&name)).then(|| of_name(name).unwrap_or(RgbColor::new(0, 0, 0)))
        }
        // One of the machine: a text is black, and what is behind it white.
        "sysClr" if !node.has_attribute("lastClr") => {
            let is_text = |its: &str| its.ends_with("Text") && its != "highlightText";
            let share = if node.attribute("val").is_some_and(is_text) {
                0.
            } else {
                1.
            };
            Some(color([share; 3]))
        }
        "hslClr" => {
            let (hue, light) = (number(node, "hue")? / (30. * 60_000.), share("lum")?);
            let most = share("sat")? * light.min(1. - light);
            let of = |from: f64| {
                let at = (from + hue).rem_euclid(12.);
                light - most * (at - 3.).min(9. - at).clamp(-1., 1.)
            };
            Some(color([of(0.), of(8.), of(4.)]))
        }
        // How much light there is of each, and not how bright that looks.
        "scrgbClr" => {
            let seen = |its: f64| {
                if its <= 0.003_130_8 {
                    12.92 * its
                } else {
                    1.055 * its.powf(1. / 2.4) - 0.055
                }
            };
            Some(color([share("r")?, share("g")?, share("b")?].map(seen)))
        }
        _ => None,
    }
}

/// The color called `name` in a file: as on the web, but that a part of it may be shorter, 「dkBlue」.
fn of_name(name: &str) -> Option<RgbColor> {
    let name = name.to_ascii_lowercase();
    let whole = [("dk", "dark"), ("lt", "light"), ("med", "medium")]
        .iter()
        .find_map(|(short, long)| {
            let rest = name.strip_prefix(*short).filter(|its| !its.starts_with("ium"))?;
            Some(format!("{long}{rest}"))
        });
    let name = whole.unwrap_or(name);
    let mut named = NAMED.split_whitespace();
    let color = named.find_map(|its| its.strip_prefix(name.as_str())?.strip_prefix('='))?;
    RgbColor::parse(color).ok()
}

static NAMED: &str = "\
    aliceblue=F0F8FF antiquewhite=FAEBD7 aqua=00FFFF aquamarine=7FFFD4 azure=F0FFFF beige=F5F5DC bisque=FFE4C4 \
    black=000000 blanchedalmond=FFEBCD blue=0000FF blueviolet=8A2BE2 brown=A52A2A burlywood=DEB887 \
    cadetblue=5F9EA0 chartreuse=7FFF00 chocolate=D2691E coral=FF7F50 cornflowerblue=6495ED cornsilk=FFF8DC \
    crimson=DC143C cyan=00FFFF darkblue=00008B darkcyan=008B8B darkgoldenrod=B8860B darkgray=A9A9A9 \
    darkgreen=006400 darkgrey=A9A9A9 darkkhaki=BDB76B darkmagenta=8B008B darkolivegreen=556B2F darkorange=FF8C00 \
    darkorchid=9932CC darkred=8B0000 darksalmon=E9967A darkseagreen=8FBC8F darkslateblue=483D8B \
    darkslategray=2F4F4F darkslategrey=2F4F4F darkturquoise=00CED1 darkviolet=9400D3 deeppink=FF1493 \
    deepskyblue=00BFFF dimgray=696969 dimgrey=696969 dodgerblue=1E90FF firebrick=B22222 floralwhite=FFFAF0 \
    forestgreen=228B22 fuchsia=FF00FF gainsboro=DCDCDC ghostwhite=F8F8FF gold=FFD700 goldenrod=DAA520 gray=808080 \
    green=008000 greenyellow=ADFF2F grey=808080 honeydew=F0FFF0 hotpink=FF69B4 indianred=CD5C5C indigo=4B0082 \
    ivory=FFFFF0 khaki=F0E68C lavender=E6E6FA lavenderblush=FFF0F5 lawngreen=7CFC00 lemonchiffon=FFFACD \
    lightblue=ADD8E6 lightcoral=F08080 lightcyan=E0FFFF lightgoldenrodyellow=FAFAD2 lightgray=D3D3D3 \
    lightgreen=90EE90 lightgrey=D3D3D3 lightpink=FFB6C1 lightsalmon=FFA07A lightseagreen=20B2AA \
    lightskyblue=87CEFA lightslategray=778899 lightslategrey=778899 lightsteelblue=B0C4DE lightyellow=FFFFE0 \
    lime=00FF00 limegreen=32CD32 linen=FAF0E6 magenta=FF00FF maroon=800000 mediumaquamarine=66CDAA \
    mediumblue=0000CD mediumorchid=BA55D3 mediumpurple=9370DB mediumseagreen=3CB371 mediumslateblue=7B68EE \
    mediumspringgreen=00FA9A mediumturquoise=48D1CC mediumvioletred=C71585 midnightblue=191970 mintcream=F5FFFA \
    mistyrose=FFE4E1 moccasin=FFE4B5 navajowhite=FFDEAD navy=000080 oldlace=FDF5E6 olive=808000 olivedrab=6B8E23 \
    orange=FFA500 orangered=FF4500 orchid=DA70D6 palegoldenrod=EEE8AA palegreen=98FB98 paleturquoise=AFEEEE \
    palevioletred=DB7093 papayawhip=FFEFD5 peachpuff=FFDAB9 peru=CD853F pink=FFC0CB plum=DDA0DD powderblue=B0E0E6 \
    purple=800080 red=FF0000 rosybrown=BC8F8F royalblue=4169E1 saddlebrown=8B4513 salmon=FA8072 sandybrown=F4A460 \
    seagreen=2E8B57 seashell=FFF5EE sienna=A0522D silver=C0C0C0 skyblue=87CEEB slateblue=6A5ACD slategray=708090 \
    slategrey=708090 snow=FFFAFA springgreen=00FF7F steelblue=4682B4 tan=D2B48C teal=008080 thistle=D8BFD8 \
    tomato=FF6347 turquoise=40E0D0 violet=EE82EE wheat=F5DEB3 white=FFFFFF whitesmoke=F5F5F5 yellow=FFFF00 \
    yellowgreen=9ACD32";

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

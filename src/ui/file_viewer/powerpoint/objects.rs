// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The objects of other apps that are on a slide, a table of Excel say, as the pictures that they are seen as. rpptx has a
//! black box for one that PowerPoint 2007 wrote: the picture is not with the object but in the VML of the slide.

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::xml::{IMAGE, NAMESPACES, at, called, child, copied, is, text};

/// What has nothing in it, for an object without a picture to be crossed out as one that cannot be read.
const NOTHING: &str = "/ppt/media/nothing.bin";

/// The picture that the object in `frame`, on the slide `part`, is seen as, in the place of it.
pub(super) fn picture(package: &mut OpcPackage, part: &str, frame: Node) -> Option<String> {
    let object = frame.descendants().find(|its| is(*its, "oleObj"))?;
    if frame.descendants().any(|its| is(its, "pic")) {
        return None;
    }
    let place = child(frame, "xfrm")?;
    let its_own = |id: &str| id.to_owned();
    let [name, from, size] = [
        at(frame, &["nvGraphicFramePr", "cNvPr"])?,
        child(place, "off")?,
        child(place, "ext")?,
    ]
    .map(|its| copied(its, &its_own));
    let its = object.attribute("spid").and_then(|shape| in_vml(package, part, shape));
    let its = its.unwrap_or_else(|| {
        package.set_part(NOTHING, Vec::new());
        NOTHING.to_owned()
    });
    let id = package.get_or_create_part_rels(part).add(IMAGE, &its);
    Some(format!(
        r#"<p:pic {NAMESPACES}><p:nvPicPr>{name}<p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="{id}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm>{from}{size}</a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#
    ))
}

/// The picture of what the VML of `part` calls `shape`.
fn in_vml(package: &OpcPackage, part: &str, shape: &str) -> Option<String> {
    let of_part = package.get_part_rels(part)?.items.iter();
    let mut drawings = of_part.filter(|its| its.rel_type.ends_with("/vmlDrawing"));
    drawings.find_map(|its| {
        let drawing = OpcPackage::resolve_rel_target(part, &its.target);
        let xml = text(package, &drawing)?;
        let document = Document::parse(&xml).ok()?;
        let is_it = |its: &Node| {
            let mut names = its.attributes().filter(|its| ["id", "spid"].contains(&its.name()));
            is(*its, "shape") && names.any(|its| its.value() == shape)
        };
        let its = document.descendants().find(is_it)?;
        let its = its.children().find(|its| is(*its, "imagedata"))?;
        let id = its.attributes().find(|its| its.name() == "relid")?;
        called(package, &drawing, id.value())
    })
}

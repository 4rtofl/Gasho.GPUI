// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A glb: glTF 2.0 in one file, a JSON that tells what is in the bytes after it. Its nodes are put where they stand, its
//! skins as they are bound, its colors and pictures on what they paint. It is measured in meters, with y up. What moves
//! it and what lights it are not read.

use std::array::from_fn;
use std::collections::HashMap;

use serde::Deserialize;

use super::{
    BROKEN, Hides, MOST, Model, PART, Paint, Picture, Pixels, Read, Shape, TOO_FINE, UNPAINTED, WHITE, Wrap, unit,
};

/// The most pixels its pictures have in all: more than the box shows of a model.
const MOST_PIXELS: usize = 4_000_000;

/// The extensions read, and those that change nothing of the shape and its colors. A file that needs another is refused.
const KNOWN: [&str; 5] = [
    "EXT_texture_webp",
    "KHR_lights_punctual",
    "KHR_mesh_quantization",
    "KHR_texture_basisu",
    "KHR_texture_transform",
];
const KNOWN_MATERIALS: &str = "KHR_materials_";

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Document {
    extensions_required: Vec<String>,
    scene: usize,
    scenes: Vec<Scene>,
    nodes: Vec<Node>,
    meshes: Vec<Mesh>,
    skins: Vec<Skin>,
    accessors: Vec<Accessor>,
    buffer_views: Vec<BufferView>,
    materials: Vec<Material>,
    textures: Vec<Texture>,
    samplers: Vec<Sampler>,
    images: Vec<Image>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Scene {
    nodes: Vec<usize>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Node {
    children: Vec<usize>,
    mesh: Option<usize>,
    skin: Option<usize>,
    matrix: Option<Matrix>,
    translation: Option<[f64; 3]>,
    rotation: Option<[f64; 4]>,
    scale: Option<[f64; 3]>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Mesh {
    primitives: Vec<Primitive>,
}

#[derive(Deserialize)]
struct Primitive {
    /// The accessor of each of what its corners have, by its name.
    attributes: HashMap<String, usize>,
    indices: Option<usize>,
    material: Option<usize>,
    mode: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Skin {
    joints: Vec<usize>,
    inverse_bind_matrices: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Accessor {
    buffer_view: Option<usize>,
    #[serde(default)]
    byte_offset: usize,
    component_type: u32,
    #[serde(default)]
    normalized: bool,
    count: usize,
    #[serde(rename = "type")]
    kind: String,
    sparse: Option<Sparse>,
}

/// Elements in place of those of an accessor: which, and what they are.
#[derive(Deserialize)]
struct Sparse {
    count: usize,
    indices: SparseIndices,
    values: SparseValues,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SparseIndices {
    buffer_view: usize,
    #[serde(default)]
    byte_offset: usize,
    component_type: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SparseValues {
    buffer_view: usize,
    #[serde(default)]
    byte_offset: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BufferView {
    buffer: usize,
    #[serde(default)]
    byte_offset: usize,
    byte_length: usize,
    byte_stride: Option<usize>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Material {
    pbr_metallic_roughness: Surface,
    alpha_mode: Option<String>,
    alpha_cutoff: Option<f32>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Surface {
    base_color_factor: Option<[f32; 4]>,
    base_color_texture: Option<TextureUse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TextureUse {
    index: usize,
    #[serde(default)]
    tex_coord: usize,
    #[serde(default)]
    extensions: TextureUseExtensions,
}

#[derive(Default, Deserialize)]
struct TextureUseExtensions {
    #[serde(rename = "KHR_texture_transform")]
    transform: Option<Transform>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Transform {
    offset: [f64; 2],
    rotation: f64,
    scale: Option<[f64; 2]>,
    tex_coord: Option<usize>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Texture {
    sampler: Option<usize>,
    source: Option<usize>,
    extensions: TextureExtensions,
}

#[derive(Default, Deserialize)]
struct TextureExtensions {
    #[serde(rename = "EXT_texture_webp")]
    webp: Option<WebpTexture>,
}

#[derive(Deserialize)]
struct WebpTexture {
    source: usize,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Sampler {
    wrap_s: Option<u32>,
    wrap_t: Option<u32>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Image {
    buffer_view: Option<usize>,
}

/// One column after another, as glTF writes it.
type Matrix = [f64; 16];

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    from_fn(|at| (0..4).map(|k| a[k * 4 + at % 4] * b[at / 4 * 4 + k]).sum())
}

fn moved(by: &Matrix, [x, y, z]: [f64; 3]) -> [f64; 3] {
    from_fn(|row| by[row] * x + by[4 + row] * y + by[8 + row] * z + by[12 + row])
}

/// Which way a surface that faces `normal` faces once moved, or the other way: the two are told apart as it is drawn.
fn moved_normal(by: &Matrix, normal: [f64; 3]) -> [f32; 3] {
    let column = |at: usize| [by[at * 4], by[at * 4 + 1], by[at * 4 + 2]];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        from_fn::<f64, 3, _>(|axis| {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            a[u] * b[v] - a[v] * b[u]
        })
    };
    let across = [
        cross(column(1), column(2)),
        cross(column(2), column(0)),
        cross(column(0), column(1)),
    ];
    let normal: [f64; 3] = from_fn(|row| (0..3).map(|axis| normal[axis] * across[axis][row]).sum());
    // Of a small model, too small to tell as f32.
    let most = normal.iter().fold(0f64, |most, side| most.max(side.abs()));
    unit(normal.map(|side| (side / most) as f32)).unwrap_or_default()
}

impl Node {
    /// Where it is in the node it is a child of.
    fn local(&self) -> Matrix {
        if let Some(matrix) = self.matrix {
            return matrix;
        }
        let [x, y, z, w] = self.rotation.unwrap_or([0., 0., 0., 1.]);
        let [across, up, near] = self.scale.unwrap_or([1.; 3]);
        let [right, high, front] = self.translation.unwrap_or_default();
        [
            (1. - 2. * (y * y + z * z)) * across,
            2. * (x * y + z * w) * across,
            2. * (x * z - y * w) * across,
            0.,
            2. * (x * y - z * w) * up,
            (1. - 2. * (x * x + z * z)) * up,
            2. * (y * z + x * w) * up,
            0.,
            2. * (x * z + y * w) * near,
            2. * (y * z - x * w) * near,
            (1. - 2. * (x * x + y * y)) * near,
            0.,
            right,
            high,
            front,
            1.,
        ]
    }
}

/// A kind of number in the bytes.
struct Component {
    size: usize,
    read: fn(&[u8]) -> f64,
    /// What a normalized one is 1 at.
    most: f64,
}

impl Component {
    fn of(kind: u32) -> Read<Self> {
        Ok(match kind {
            5120 => Self {
                size: 1,
                read: |bytes| f64::from(bytes[0] as i8),
                most: 127.,
            },
            5121 => Self {
                size: 1,
                read: |bytes| f64::from(bytes[0]),
                most: 255.,
            },
            5122 => Self {
                size: 2,
                read: |bytes| f64::from(i16::from_le_bytes([bytes[0], bytes[1]])),
                most: 32767.,
            },
            5123 => Self {
                size: 2,
                read: |bytes| f64::from(u16::from_le_bytes([bytes[0], bytes[1]])),
                most: 65535.,
            },
            5125 => Self {
                size: 4,
                read: |bytes| f64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
                most: f64::from(u32::MAX),
            },
            5126 => Self {
                size: 4,
                read: |bytes| f64::from(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
                most: 1.,
            },
            _ => return Err(BROKEN.into()),
        })
    }
}

/// The piece `at` of `bytes`, `size` long, each `stride` after the one before it.
fn piece(bytes: &[u8], at: usize, stride: usize, size: usize) -> Option<&[u8]> {
    let start = at.checked_mul(stride)?;
    bytes.get(start..start.checked_add(size)?)
}

fn get<T>(all: &[T], at: usize) -> Read<&T> {
    all.get(at).ok_or_else(|| BROKEN.into())
}

struct Glb<'a> {
    document: Document,
    /// What its accessors and its pictures are in.
    bytes: &'a [u8],
}

pub(super) fn read(bytes: &[u8]) -> Read<Model> {
    let glb = Glb::open(bytes)?;
    let mut shape = Shape::default();
    let mut images = Vec::new();
    let nodes = glb.nodes()?;
    for (node, place) in &nodes {
        let node = get(&glb.document.nodes, *node)?;
        let Some(mesh) = node.mesh else {
            continue;
        };
        let bones = match node.skin {
            Some(skin) => Some(glb.bones(skin, &nodes)?),
            None => None,
        };
        for primitive in &get(&glb.document.meshes, mesh)?.primitives {
            glb.add(primitive, place, bones.as_deref(), &mut shape, &mut images)?;
        }
    }
    let mut model = shape.finish(true)?;
    glb.paste(&images, &mut model);
    Ok(model)
}

impl<'a> Glb<'a> {
    fn open(bytes: &'a [u8]) -> Read<Self> {
        let number = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        if !bytes.starts_with(b"glTF") {
            return Err(BROKEN.into());
        }
        match number(4) {
            Some(2) => {}
            Some(version) => {
                return Err(format!(
                    "glTF {version} のファイルは表示できません（表示できるのは 2 です）。"
                ));
            }
            None => return Err(BROKEN.into()),
        }
        let end = number(8).ok_or(BROKEN)? as usize;
        let (mut json, mut binary) = (None, None);
        let mut at = 12;
        while at < end {
            let (length, kind) = number(at).zip(number(at + 4)).ok_or(BROKEN)?;
            let chunk = bytes.get(at + 8..at + 8 + length as usize).ok_or(BROKEN)?;
            match &kind.to_le_bytes() {
                b"JSON" => json = json.or(Some(chunk)),
                b"BIN\0" => binary = binary.or(Some(chunk)),
                _ => {}
            }
            at += 8 + length as usize;
        }
        let document: Document = serde_json::from_slice(json.ok_or(BROKEN)?).map_err(|_| BROKEN)?;
        let unknown = document
            .extensions_required
            .iter()
            .find(|name| !KNOWN.contains(&name.as_str()) && !name.starts_with(KNOWN_MATERIALS));
        if let Some(name) = unknown {
            return Err(format!("{name} を使うファイルには対応していないので、表示できません。"));
        }
        Ok(Self {
            document,
            bytes: binary.unwrap_or_default(),
        })
    }

    /// The nodes of its scene, and where each is.
    fn nodes(&self) -> Read<Vec<(usize, Matrix)>> {
        let roots = self.document.scenes.get(self.document.scene);
        let whole = from_fn(|at| if at.is_multiple_of(5) { 1. } else { 0. });
        let roots = roots.into_iter().flat_map(|scene| &scene.nodes);
        let mut left: Vec<(usize, Matrix)> = roots.map(|&root| (root, whole)).collect();
        let mut met = vec![false; self.document.nodes.len()];
        let mut nodes = Vec::new();
        while let Some((at, parent)) = left.pop() {
            let node = get(&self.document.nodes, at)?;
            // A node is the child of one other at most, or they would go around in a circle.
            if std::mem::replace(&mut met[at], true) {
                return Err(BROKEN.into());
            }
            let place = times(&parent, &node.local());
            left.extend(node.children.iter().map(|&child| (child, place)));
            nodes.push((at, place));
        }
        Ok(nodes)
    }

    /// Where each joint of a skin takes what is bound to it.
    fn bones(&self, skin: usize, nodes: &[(usize, Matrix)]) -> Read<Vec<Matrix>> {
        let skin = get(&self.document.skins, skin)?;
        let bound = match skin.inverse_bind_matrices {
            Some(accessor) => Some(self.numbers::<16>(accessor, &["MAT4"])?),
            None => None,
        };
        let places: HashMap<usize, &Matrix> = nodes.iter().map(|(node, place)| (*node, place)).collect();
        skin.joints
            .iter()
            .enumerate()
            .map(|(at, joint)| {
                let place = *places.get(joint).ok_or(BROKEN)?;
                Ok(match &bound {
                    Some(bound) => times(place, get(bound, at)?),
                    None => *place,
                })
            })
            .collect()
    }

    /// The bytes of a view, and how far apart what is in it is, when that is not how long it is.
    fn view(&self, view: usize) -> Read<(&'a [u8], Option<usize>)> {
        let view = get(&self.document.buffer_views, view)?;
        if view.buffer != 0 {
            return Err("中身の一部が別のファイルにあるので、表示できません。".into());
        }
        let bytes = piece(self.bytes, view.byte_offset, 1, view.byte_length).ok_or(BROKEN)?;
        Ok((bytes, view.byte_stride))
    }

    /// The elements of an accessor of one of `kinds`, as `N` numbers each: 1 for those it does not have, as the last of
    /// a color without one.
    fn numbers<const N: usize>(&self, accessor: usize, kinds: &[&str]) -> Read<Vec<[f64; N]>> {
        let accessor = get(&self.document.accessors, accessor)?;
        if accessor.count > MOST / 4 {
            return Err(TOO_FINE.into());
        }
        let wide = match accessor.kind.as_str() {
            kind if !kinds.contains(&kind) => return Err(BROKEN.into()),
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => 16,
        };
        let component = Component::of(accessor.component_type)?;
        let size = component.size * wide;
        let element = |bytes: &[u8]| -> [f64; N] {
            from_fn(|at| match bytes.get(at * component.size..) {
                Some(bytes) if at < wide => {
                    let number = (component.read)(bytes);
                    if accessor.normalized {
                        (number / component.most).max(-1.)
                    } else {
                        number
                    }
                }
                _ => 1.,
            })
        };
        let mut numbers = match accessor.buffer_view {
            Some(view) => {
                let (bytes, stride) = self.view(view)?;
                let bytes = bytes.get(accessor.byte_offset..).ok_or(BROKEN)?;
                let stride = stride.unwrap_or(size);
                (0..accessor.count)
                    .map(|at| piece(bytes, at, stride, size).map(element))
                    .collect::<Option<Vec<_>>>()
                    .ok_or(BROKEN)?
            }
            None => vec![[0.; N]; accessor.count],
        };
        if let Some(Sparse { count, indices, values }) = &accessor.sparse {
            let index = Component::of(indices.component_type)?;
            let which = self
                .view(indices.buffer_view)?
                .0
                .get(indices.byte_offset..)
                .ok_or(BROKEN)?;
            let what = self
                .view(values.buffer_view)?
                .0
                .get(values.byte_offset..)
                .ok_or(BROKEN)?;
            for at in 0..*count {
                let which = piece(which, at, index.size, index.size).ok_or(BROKEN)?;
                let what = piece(what, at, size, size).ok_or(BROKEN)?;
                *numbers.get_mut((index.read)(which) as usize).ok_or(BROKEN)? = element(what);
            }
        }
        Ok(numbers)
    }

    /// The numbers of what the corners of a primitive have by `name`, when they have it.
    fn attribute<const N: usize>(&self, of: &Primitive, name: &str, kinds: &[&str]) -> Read<Option<Vec<[f64; N]>>> {
        match of.attributes.get(name) {
            Some(&accessor) => self.numbers(accessor, kinds).map(Some),
            None => Ok(None),
        }
    }

    /// Adds the triangles of a primitive of a node that is at `place`, or whose skin has `bones`.
    fn add(
        &self,
        primitive: &Primitive,
        place: &Matrix,
        bones: Option<&[Matrix]>,
        shape: &mut Shape,
        images: &mut Vec<usize>,
    ) -> Read<()> {
        let mode = primitive.mode.unwrap_or(4);
        // The others are points and lines.
        if !(4..=6).contains(&mode) {
            return Ok(());
        }
        let Some(points) = self.attribute::<3>(primitive, "POSITION", &["VEC3"])? else {
            return Ok(());
        };
        let normals = self.attribute::<3>(primitive, "NORMAL", &["VEC3"])?;
        let colors = self.attribute::<4>(primitive, "COLOR_0", &["VEC3", "VEC4"])?;
        let joints = self.attribute::<4>(primitive, "JOINTS_0", &["VEC4"])?;
        let weights = self.attribute::<4>(primitive, "WEIGHTS_0", &["VEC4"])?;
        let bound = bones.zip(joints.as_ref()).zip(weights.as_ref());
        let material = match primitive.material {
            Some(material) => Some(get(&self.document.materials, material)?),
            None => None,
        };
        let texture = material.and_then(|material| material.pbr_metallic_roughness.base_color_texture.as_ref());
        let transform = texture.and_then(|texture| texture.extensions.transform.as_ref());
        let places = match texture {
            Some(texture) => {
                let set = transform.and_then(|t| t.tex_coord).unwrap_or(texture.tex_coord);
                self.attribute::<2>(primitive, &format!("TEXCOORD_{set}"), &["VEC2"])?
            }
            None => None,
        };

        let first = shape.points.len();
        for (at, point) in points.iter().enumerate() {
            let skinned = match bound {
                Some(((bones, joints), weights)) => {
                    let mut skinned: Matrix = [0.; 16];
                    for (joint, weight) in get(joints, at)?.iter().zip(get(weights, at)?) {
                        if *weight != 0. {
                            let bone = get(bones, *joint as usize)?;
                            skinned = from_fn(|at| skinned[at] + bone[at] * weight);
                        }
                    }
                    Some(skinned)
                }
                None => None,
            };
            let place = skinned.as_ref().unwrap_or(place);
            let mut look = UNPAINTED;
            if let Some(normals) = &normals {
                look.normal = moved_normal(place, *get(normals, at)?);
            }
            if let Some(colors) = &colors {
                let [red, green, blue, hides] = *get(colors, at)?;
                look.color = [on_screen(red), on_screen(green), on_screen(blue), hides]
                    .map(|channel| (channel * 255.).round() as u8);
            }
            if let Some(places) = &places {
                look.place = transformed(transform, *get(places, at)?);
            }
            shape.corner(moved(place, *point), look)?;
        }

        let corners: Vec<u32> = match primitive.indices {
            Some(accessor) => self
                .numbers::<1>(accessor, &["SCALAR"])?
                .into_iter()
                .map(|[corner]| corner as u32)
                .collect(),
            None => (0..points.len() as u32).collect(),
        };
        if corners.iter().any(|&corner| corner as usize >= points.len()) {
            return Err(BROKEN.into());
        }
        let count = match mode {
            4 => corners.len() / 3,
            _ => corners.len().saturating_sub(2),
        };
        for at in 0..count {
            let triangle = match mode {
                4 => [at * 3, at * 3 + 1, at * 3 + 2],
                5 => [at, at + 1, at + 2],
                _ => [0, at + 1, at + 2],
            };
            shape.triangle(triangle.map(|corner| first as u32 + corners[corner]))?;
        }
        if count > 0 {
            // Without the places of its corners, a picture is on none of them.
            let texture = texture.filter(|_| places.is_some());
            shape.paint(self.paint(material, texture, images)?);
        }
        Ok(())
    }

    /// The paint of a material, and which of the file's images is on it: added to `images`, unless it is there.
    fn paint(&self, material: Option<&Material>, texture: Option<&TextureUse>, images: &mut Vec<usize>) -> Read<Paint> {
        let surface = material.map(|material| &material.pbr_metallic_roughness);
        let [red, green, blue, hides] = surface
            .and_then(|surface| surface.base_color_factor)
            .unwrap_or([1.; 4])
            .map(f64::from);
        let mut paint = Paint {
            color: [on_screen(red), on_screen(green), on_screen(blue), hides.clamp(0., 1.)]
                .map(|channel| channel as f32),
            picture: None,
            wrap: [Wrap::Repeat; 2],
            hides: match material.and_then(|material| material.alpha_mode.as_deref()) {
                Some("MASK") => Hides::From(material.and_then(|material| material.alpha_cutoff).unwrap_or(0.5)),
                Some("BLEND") => Hides::Partly,
                _ => Hides::All,
            },
        };
        if let Some(texture) = texture {
            let texture = get(&self.document.textures, texture.index)?;
            if let Some(sampler) = texture.sampler {
                let sampler = get(&self.document.samplers, sampler)?;
                paint.wrap = [sampler.wrap_s, sampler.wrap_t].map(|wrap| match wrap {
                    Some(33071) => Wrap::Clamp,
                    Some(33648) => Wrap::Mirror,
                    _ => Wrap::Repeat,
                });
            }
            // One that has none here has it in a format not read: past the images, it is found missing.
            let image = texture
                .extensions
                .webp
                .as_ref()
                .map(|webp| webp.source)
                .or(texture.source);
            let image = image.unwrap_or(usize::MAX);
            let at = images.iter().position(|&other| other == image).unwrap_or_else(|| {
                images.push(image);
                images.len() - 1
            });
            paint.picture = Some(at);
        }
        Ok(paint)
    }

    /// Reads the `images` the paints of `model` name, as large as there is room for.
    fn paste(&self, images: &[usize], model: &mut Model) {
        let room = (MOST.saturating_sub(model.bytes() + PART * images.len()) / 4).min(MOST_PIXELS);
        for &image in images {
            let picture = self.picture(image);
            model.pictures_missing |= picture.is_none();
            // In the place of one that is missing, white, which leaves the color of the paint.
            let whole = picture.unwrap_or(Pixels {
                width: 1,
                height: 1,
                colors: vec![WHITE],
            });
            model.pictures.push(Picture {
                whole,
                halves: Default::default(),
            });
            // The largest first, until all have room.
            while model
                .pictures
                .iter()
                .map(|picture| picture.whole.colors.len())
                .sum::<usize>()
                > room
            {
                let largest = model
                    .pictures
                    .iter_mut()
                    .max_by_key(|picture| picture.whole.colors.len());
                let Some((picture, half)) = largest.and_then(|p| p.whole.half().map(|half| (p, half))) else {
                    break;
                };
                picture.whole = half;
            }
        }
    }

    fn picture(&self, image: usize) -> Option<Pixels> {
        let view = self.document.images.get(image)?.buffer_view?;
        let picture = image::load_from_memory(self.view(view).ok()?.0).ok()?.into_rgba8();
        let (width, height) = picture.dimensions();
        (width > 0 && height > 0).then(|| Pixels {
            width: width as usize,
            height: height as usize,
            colors: picture.pixels().map(|pixel| pixel.0).collect(),
        })
    }
}

/// How a screen shows an amount of light, both up to 1.
fn on_screen(light: f64) -> f64 {
    let light = light.clamp(0., 1.);
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1. / 2.4) - 0.055
    }
}

/// Where a corner is on its picture, once the picture is moved, turned and made larger or smaller on it.
fn transformed(transform: Option<&Transform>, [u, v]: [f64; 2]) -> [f32; 2] {
    let Some(transform) = transform else {
        return [u, v].map(|at| at as f32);
    };
    let (sin, cos) = transform.rotation.sin_cos();
    let [across, down] = transform.scale.unwrap_or([1.; 2]);
    let (u, v) = (u * across, v * down);
    [
        cos * u + sin * v + transform.offset[0],
        cos * v - sin * u + transform.offset[1],
    ]
    .map(|at| at as f32)
}

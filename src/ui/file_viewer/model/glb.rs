// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A glb: glTF 2.0 in one file, a JSON that tells what is in the bytes after it. Its nodes are put where they stand, its
//! skins as they are bound, its colors and pictures on what they paint. It is measured in meters, with y up. What moves
//! it and what lights it are not read.

use std::array::from_fn;
use std::collections::HashMap;

use gasho_gpui::file_text::decode_base64;
use image::{DynamicImage, GenericImageView};
use serde::Deserialize;
use serde::de::IgnoredAny;

use super::{
    BROKEN, Glow, Hides, Look, MOST, Model, PART, Paint, Part, Picture, Pixels, Read, Shape, TOO_FINE, UNPAINTED,
    WHITE, Wrap, unit,
};

/// The extensions read, and those that change nothing of the shape and its colors. A file that needs another is refused.
const KNOWN: [&str; 7] = [
    "EXT_texture_avif",
    "EXT_texture_webp",
    "KHR_lights_punctual",
    "KHR_mesh_quantization",
    "KHR_node_visibility",
    "KHR_texture_basisu",
    "KHR_texture_transform",
];
const KNOWN_MATERIALS: &str = "KHR_materials_";
/// Tells where there is another of what a node is of. A file is refused for it also when it says that it can be read
/// without, as Blender does: one would be there for all.
const MANY_OF_ONE: &str = "EXT_mesh_gpu_instancing";
/// How much is seen through what all of the light goes through: what is left is what glass shows of itself.
const CLEAR: f64 = 0.75;
/// How light each channel of a color is that is hardly told from the box of the light theme.
const PALE: f32 = 0.9;
/// The most pixels of a picture that are read, of a larger one those at even steps: beside it, as it is in the file, there
/// is no room for as many more.
const MOST_PIXELS: usize = 1 << 25;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Document {
    extensions_used: Vec<String>,
    extensions_required: Vec<String>,
    scene: usize,
    scenes: Vec<Scene>,
    nodes: Vec<Node>,
    meshes: Vec<Mesh>,
    skins: Vec<Skin>,
    accessors: Vec<Accessor>,
    buffers: Vec<Buffer>,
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
    /// How much its mesh is changed to each of its other shapes, when not as the mesh says.
    weights: Option<Vec<f64>>,
    skin: Option<usize>,
    matrix: Option<Matrix>,
    translation: Option<[f64; 3]>,
    rotation: Option<[f64; 4]>,
    scale: Option<[f64; 3]>,
    extensions: NodeExtensions,
}

#[derive(Default, Deserialize)]
struct NodeExtensions {
    #[serde(rename = "KHR_node_visibility")]
    visibility: Option<Visibility>,
}

/// Whether a node is seen, and those in it.
#[derive(Deserialize)]
struct Visibility {
    visible: Option<bool>,
}

/// A node of the scene, by its number.
struct Placed {
    node: usize,
    place: Matrix,
    /// Neither it nor one it is in is hidden.
    shown: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Mesh {
    primitives: Vec<Primitive>,
    weights: Vec<f64>,
}

#[derive(Deserialize)]
struct Primitive {
    /// The accessor of each of what its corners have, by its name.
    attributes: HashMap<String, usize>,
    indices: Option<usize>,
    material: Option<usize>,
    mode: Option<u32>,
    /// The other shapes it is changed to: by how much, of each of what its corners have.
    #[serde(default)]
    targets: Vec<HashMap<String, usize>>,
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

#[derive(Default, Deserialize)]
#[serde(default)]
struct Buffer {
    /// Where it is, when it is not in this file as bytes.
    uri: Option<String>,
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
    extensions: MaterialExtensions,
    emissive_factor: [f32; 3],
    emissive_texture: Option<TextureUse>,
    alpha_mode: Option<String>,
    alpha_cutoff: Option<f32>,
    double_sided: bool,
}

#[derive(Default, Deserialize)]
struct MaterialExtensions {
    /// The other way to tell a material, which some programs wrote alone before.
    #[serde(rename = "KHR_materials_pbrSpecularGlossiness")]
    glossiness: Option<Surface>,
    #[serde(rename = "KHR_materials_unlit")]
    unlit: Option<IgnoredAny>,
    #[serde(rename = "KHR_materials_transmission")]
    transmission: Option<Transmission>,
}

/// How much of the light goes through it, as through glass.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Transmission {
    transmission_factor: f32,
    /// Where on it the light does, which is not read.
    transmission_texture: Option<IgnoredAny>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Surface {
    #[serde(alias = "diffuseFactor")]
    base_color_factor: Option<[f32; 4]>,
    #[serde(alias = "diffuseTexture")]
    base_color_texture: Option<TextureUse>,
}

/// The color of the light something gives off, and the picture that tells where it does.
type Light<'a> = ([f32; 3], Option<&'a TextureUse>);

impl Material {
    /// Its color, the picture on it, and the light it gives off beside.
    fn color(&self) -> ([f32; 4], Option<&TextureUse>, Option<Light<'_>>) {
        let surface = self.extensions.glossiness.as_ref();
        let surface = surface.unwrap_or(&self.pbr_metallic_roughness);
        let color = surface.base_color_factor.unwrap_or([1.; 4]);
        // One that no light changes gives off none.
        let gives_off = self.emissive_factor != [0.; 3] && self.extensions.unlit.is_none();
        let light = gives_off.then_some((self.emissive_factor, self.emissive_texture.as_ref()));
        // One that is black all over is seen by the light it gives off, if it does. What is seen through it is told by its
        // own color and picture alone.
        if let Some(([red, green, blue], picture)) = light
            && color[..3] == [0.; 3]
            && surface.base_color_texture.is_none()
            && !matches!(self.alpha_mode.as_deref(), Some("BLEND" | "MASK"))
        {
            return ([red, green, blue, color[3]], picture, None);
        }
        (color, surface.base_color_texture.as_ref(), light)
    }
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

impl TextureUse {
    /// Which list tells the places of the corners on the picture, and how it is moved on them.
    fn places(&self) -> (usize, Option<&Transform>) {
        let transform = self.extensions.transform.as_ref();
        let list = transform.and_then(|transform| transform.tex_coord);
        (list.unwrap_or(self.tex_coord), transform)
    }
}

#[derive(Default, Deserialize)]
struct TextureUseExtensions {
    #[serde(rename = "KHR_texture_transform")]
    transform: Option<Transform>,
}

#[derive(Default, PartialEq, Deserialize)]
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
    mag_filter: Option<u32>,
    wrap_s: Option<u32>,
    wrap_t: Option<u32>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Image {
    buffer_view: Option<usize>,
    /// Where it is, when it is not in the bytes: in a file beside this one, which is not read, or in this itself.
    uri: Option<String>,
}

/// One column after another, as glTF writes it.
type Matrix = [f64; 16];

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    from_fn(|at| (0..4).map(|k| a[k * 4 + at % 4] * b[at / 4 * 4 + k]).sum())
}

/// Whether what is moved by it is seen as in a mirror.
fn mirrors(by: &Matrix) -> bool {
    let turned = |at: usize| {
        let (u, v) = ((at + 1) % 3, (at + 2) % 3);
        by[at] * (by[4 + u] * by[8 + v] - by[4 + v] * by[8 + u])
    };
    turned(0) + turned(1) + turned(2) < 0.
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

/// The elements of an accessor, as `N` numbers each: 1 for those it does not have, as the last of a color without one.
/// Each is read as it is asked for: many primitives may have a few each of one long list.
struct Elements<'a, const N: usize> {
    count: usize,
    /// How many numbers each has in the bytes, of what kind.
    wide: usize,
    component: Component,
    normalized: bool,
    /// Where they are, and how far apart. Without, all are 0.
    bytes: Option<(&'a [u8], usize)>,
    /// Those in place of the ones there, by their number.
    others: HashMap<usize, &'a [u8]>,
}

impl<const N: usize> Elements<'_, N> {
    fn get(&self, at: usize) -> Read<[f64; N]> {
        if at >= self.count {
            return Err(BROKEN.into());
        }
        let size = self.component.size;
        let bytes = match (self.others.get(&at), self.bytes) {
            (Some(other), _) => *other,
            (None, Some((bytes, stride))) => piece(bytes, at, stride, size * self.wide).ok_or(BROKEN)?,
            (None, None) => return Ok([0.; N]),
        };
        Ok(from_fn(|at| match bytes.get(at * size..) {
            Some(bytes) if at < self.wide => {
                let number = (self.component.read)(bytes);
                if self.normalized {
                    (number / self.component.most).max(-1.)
                } else {
                    number
                }
            }
            _ => 1.,
        }))
    }
}

fn get<T>(all: &[T], at: usize) -> Read<&T> {
    all.get(at).ok_or_else(|| BROKEN.into())
}

/// An image of the file that is on a paint.
pub(super) struct Used {
    /// Its number.
    pub(super) image: usize,
    /// How the paints hide what is behind them whose color it is: that which makes the most of how much each of its pixels
    /// says it hides. None when it tells only the light they give off.
    pub(super) hides: Option<Hides>,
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
    for Placed { node, place, shown } in &nodes {
        let node = get(&glb.document.nodes, *node)?;
        let Some(mesh) = node.mesh.filter(|_| *shown) else {
            continue;
        };
        // One made no size at all is hidden too. A skin puts its mesh where its bones are.
        if node.skin.is_none() && (0..12).all(|at| at % 4 == 3 || place[at] == 0.) {
            continue;
        }
        let bones = match node.skin {
            Some(skin) => Some(glb.bones(skin, &nodes)?),
            None => None,
        };
        let mesh = get(&glb.document.meshes, mesh)?;
        let weights = node.weights.as_ref().unwrap_or(&mesh.weights);
        for primitive in &mesh.primitives {
            glb.add(primitive, weights, place, bones.as_deref(), &mut shape, &mut images)?;
        }
    }
    let mut model = shape.finish(true, false)?;
    glb.paste(&images, &mut model);
    // White all over and changed by no light, as where its pictures cannot be read, it would tell no form, and not be
    // seen on the box of the light theme: it is lit as any other.
    let blank = |part: &Part| {
        let picture = part.paint.picture.map(|at| &model.pictures[at].whole.colors);
        part.paint.unlit
            && part.paint.color[..3].iter().all(|&channel| channel > PALE)
            && picture.is_none_or(|colors| colors.iter().all(|color| *color == WHITE))
    };
    if model.colors.is_empty() && model.parts.iter().all(blank) {
        for part in &mut model.parts {
            part.paint.unlit = false;
        }
    }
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
            .find(|name| !KNOWN.contains(&name.as_str()) && !name.starts_with(KNOWN_MATERIALS))
            .or_else(|| document.extensions_used.iter().find(|name| *name == MANY_OF_ONE));
        if let Some(name) = unknown {
            return Err(format!("{name} を使うファイルには対応していないので、表示できません。"));
        }
        Ok(Self {
            document,
            bytes: binary.unwrap_or_default(),
        })
    }

    /// The nodes of its scene as the file has them one after another, each before its children, and where each is.
    fn nodes(&self) -> Read<Vec<Placed>> {
        let roots = self.document.scenes.get(self.document.scene);
        let whole = from_fn(|at| if at.is_multiple_of(5) { 1. } else { 0. });
        let roots = roots.into_iter().flat_map(|scene| &scene.nodes);
        // The next is the last of these.
        let mut left: Vec<(usize, Matrix, bool)> = roots.rev().map(|&root| (root, whole, true)).collect();
        let mut met = vec![false; self.document.nodes.len()];
        let mut nodes = Vec::new();
        while let Some((at, parent, shown)) = left.pop() {
            let node = get(&self.document.nodes, at)?;
            // A node is the child of one other at most, or they would go around in a circle.
            if std::mem::replace(&mut met[at], true) {
                return Err(BROKEN.into());
            }
            let place = times(&parent, &node.local());
            let visible = node
                .extensions
                .visibility
                .as_ref()
                .and_then(|visibility| visibility.visible);
            let shown = shown && visible.unwrap_or(true);
            left.extend(node.children.iter().rev().map(|&child| (child, place, shown)));
            nodes.push(Placed { node: at, place, shown });
        }
        Ok(nodes)
    }

    /// Where each joint of a skin takes what is bound to it.
    fn bones(&self, skin: usize, nodes: &[Placed]) -> Read<Vec<Matrix>> {
        let skin = get(&self.document.skins, skin)?;
        let bound = match skin.inverse_bind_matrices {
            Some(accessor) => Some(self.elements::<16>(accessor, &["MAT4"])?),
            None => None,
        };
        let places: HashMap<usize, &Matrix> = nodes.iter().map(|placed| (placed.node, &placed.place)).collect();
        skin.joints
            .iter()
            .enumerate()
            .map(|(at, joint)| {
                let place = *places.get(joint).ok_or(BROKEN)?;
                Ok(match &bound {
                    Some(bound) => times(place, &bound.get(at)?),
                    None => *place,
                })
            })
            .collect()
    }

    /// The bytes of a view, and how far apart what is in it is, when that is not how long it is.
    fn view(&self, view: usize) -> Read<(&'a [u8], Option<usize>)> {
        let view = get(&self.document.buffer_views, view)?;
        // The first alone may be the bytes after the JSON, and is, when there are any.
        let first = self.document.buffers.first().filter(|_| self.bytes.is_empty());
        let named = first.and_then(|buffer| buffer.uri.as_deref());
        if view.buffer != 0 || named.is_some_and(|uri| !uri.starts_with("data:")) {
            return Err("中身の一部が別のファイルにあるので、表示できません。".into());
        }
        let bytes = piece(self.bytes, view.byte_offset, 1, view.byte_length).ok_or(BROKEN)?;
        // Some write 0 for one after another.
        Ok((bytes, view.byte_stride.filter(|&stride| stride > 0)))
    }

    /// The elements of an accessor of one of `kinds`.
    fn elements<const N: usize>(&self, accessor: usize, kinds: &[&str]) -> Read<Elements<'a, N>> {
        let accessor = get(&self.document.accessors, accessor)?;
        let count = accessor.count;
        if count > MOST / 4 {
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
        let bytes = match accessor.buffer_view {
            Some(view) => {
                let (bytes, stride) = self.view(view)?;
                let bytes = bytes.get(accessor.byte_offset..).ok_or(BROKEN)?;
                let stride = stride.unwrap_or(size);
                if count > 0 {
                    piece(bytes, count - 1, stride, size).ok_or(BROKEN)?;
                }
                Some((bytes, stride))
            }
            None => None,
        };
        let mut others = HashMap::new();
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
                let which = (index.read)(which) as usize;
                if which >= accessor.count {
                    return Err(BROKEN.into());
                }
                others.insert(which, what);
            }
        }
        Ok(Elements {
            count,
            wide,
            component,
            normalized: accessor.normalized,
            bytes,
            others,
        })
    }

    /// What the corners of a primitive have by `name`, when they have it.
    fn attribute<const N: usize>(&self, of: &Primitive, name: &str, kinds: &[&str]) -> Read<Option<Elements<'a, N>>> {
        match of.attributes.get(name) {
            Some(&accessor) => self.elements(accessor, kinds).map(Some),
            None => Ok(None),
        }
    }

    /// Adds the triangles of a primitive of a node that is at `place`, or whose skin has `bones`, changed to its other
    /// shapes by `weights`.
    fn add(
        &self,
        primitive: &Primitive,
        weights: &[f64],
        place: &Matrix,
        bones: Option<&[Matrix]>,
        shape: &mut Shape,
        images: &mut Vec<Used>,
    ) -> Read<()> {
        let mode = primitive.mode.unwrap_or(4);
        // The others are points and lines.
        if !(4..=6).contains(&mode) {
            return Ok(());
        }
        let Some(points) = self.attribute::<3>(primitive, "POSITION", &["VEC3"])? else {
            return Ok(());
        };
        let mut changes = Vec::new();
        for (target, weight) in primitive.targets.iter().zip(weights) {
            if let Some(&by) = target.get("POSITION").filter(|_| *weight != 0.) {
                changes.push((self.elements::<3>(by, &["VEC3"])?, *weight));
            }
        }
        let normals = self.attribute::<3>(primitive, "NORMAL", &["VEC3"])?;
        let colors = self.attribute::<4>(primitive, "COLOR_0", &["VEC3", "VEC4"])?;
        let joints = self.attribute::<4>(primitive, "JOINTS_0", &["VEC4"])?;
        let weights = self.attribute::<4>(primitive, "WEIGHTS_0", &["VEC4"])?;
        let bound = bones.zip(joints.as_ref()).zip(weights.as_ref());
        let material = match primitive.material {
            Some(material) => Some(get(&self.document.materials, material)?),
            None => None,
        };
        let (color, texture, light) = material.map_or(([1.; 4], None, None), Material::color);
        // A box that something may run into is there, and not to be seen.
        if !self.paint(material, color, None, None, images)?.shows() {
            return Ok(());
        }
        let laid = texture.or(light.and_then(|(_, texture)| texture));
        let laid = laid.map(TextureUse::places);
        let places = match laid {
            Some((list, _)) => self.attribute::<2>(primitive, &format!("TEXCOORD_{list}"), &["VEC2", "VEC3"])?,
            None => None,
        };
        let transform = laid.and_then(|(_, transform)| transform);

        // Where the corner `at` is put.
        let place = |at: usize| -> Read<Matrix> {
            let Some(((bones, joints), weights)) = bound else {
                return Ok(*place);
            };
            let (joints, weights) = (joints.get(at)?, weights.get(at)?);
            // They are 1 in all, but for rounding and for those past the first four. A corner that has none goes with
            // the first joint.
            let all: f64 = weights.iter().sum();
            let weights = if all > 0. {
                weights.map(|weight| weight / all)
            } else {
                [1., 0., 0., 0.]
            };
            let mut skinned: Matrix = [0.; 16];
            for (joint, weight) in joints.iter().zip(weights) {
                if weight != 0. {
                    let bone = get(bones, *joint as usize)?;
                    skinned = from_fn(|at| skinned[at] + bone[at] * weight);
                }
            }
            Ok(skinned)
        };
        let look = |at: usize, place: &Matrix| -> Read<Look> {
            let mut look = UNPAINTED;
            if let Some(normals) = &normals {
                look.normal = moved_normal(place, normals.get(at)?);
            }
            if let Some(colors) = &colors {
                let [red, green, blue, hides] = colors.get(at)?;
                look.color = [on_screen(red), on_screen(green), on_screen(blue), hides]
                    .map(|channel| (channel * 255.).round() as u8);
            }
            if let Some(places) = &places {
                look.place = transformed(transform, places.get(at)?);
            }
            Ok(look)
        };

        let corners: Vec<usize> = match primitive.indices {
            Some(accessor) => {
                let corners = self.elements::<1>(accessor, &["SCALAR"])?;
                (0..corners.count)
                    .map(|at| corners.get(at).map(|[corner]| corner as usize))
                    .collect::<Read<_>>()?
            }
            None => (0..points.count).collect(),
        };
        if corners.iter().any(|&corner| corner >= points.count) {
            return Err(BROKEN.into());
        }
        let count = match mode {
            4 => corners.len() / 3,
            _ => corners.len().saturating_sub(2),
        };
        let mirrored = match corners.first() {
            Some(&corner) => mirrors(&place(corner)?),
            None => false,
        };
        // Its corners may be a few of a list that many primitives have in common: those of its triangles are added alone.
        let least = corners.iter().copied().min().unwrap_or(0);
        let most = corners.iter().copied().max().unwrap_or(0);
        let mut added = vec![None; most - least + 1];
        for at in 0..count {
            // Each goes around the same way.
            let mut triangle = match mode {
                4 => [at * 3, at * 3 + 1, at * 3 + 2],
                5 => [at, at + 1 + at % 2, at + 2 - at % 2],
                _ => [0, at + 1, at + 2],
            };
            if mirrored {
                triangle.swap(1, 2);
            }
            let mut numbers = [0; 3];
            for (number, corner) in numbers.iter_mut().zip(triangle) {
                let corner = corners[corner];
                *number = match added[corner - least] {
                    Some(number) => number,
                    None => {
                        let place = place(corner)?;
                        let mut point = points.get(corner)?;
                        for (by, weight) in &changes {
                            let by = by.get(corner).unwrap_or_default();
                            point = from_fn(|axis| point[axis] + by[axis] * weight);
                        }
                        let number = shape.corner(moved(&place, point), look(corner, &place)?)?;
                        added[corner - least] = Some(number);
                        number
                    }
                };
            }
            shape.triangle(numbers)?;
        }
        if count > 0 {
            // Without the places of its corners, a picture is on none of them. Each has one: of a light that is told by
            // another, it is not known where it is.
            let texture = texture.filter(|_| places.is_some());
            let light = light.filter(|(_, texture)| {
                texture.is_none_or(|texture| places.is_some() && Some(texture.places()) == laid)
            });
            shape.paint(self.paint(material, color, texture, light, images)?);
        }
        Ok(())
    }

    /// The paint of a material of `color` that gives off `light`, and which of the file's images are on it: added to
    /// `images`, unless they are there.
    fn paint(
        &self,
        material: Option<&Material>,
        color: [f32; 4],
        texture: Option<&TextureUse>,
        light: Option<Light<'_>>,
        images: &mut Vec<Used>,
    ) -> Read<Paint> {
        let [red, green, blue, hides] = color.map(f64::from);
        let extensions = material.map(|material| &material.extensions);
        let mode = material.and_then(|material| material.alpha_mode.as_deref());
        // What is cut through is there or not. Of what a picture tells to be glass in places, it is not known where: it
        // may be a lamp's, all but its bulb.
        let clear = extensions
            .and_then(|extensions| extensions.transmission.as_ref())
            .filter(|through| mode != Some("MASK") && through.transmission_texture.is_none())
            .map_or(0., |through| {
                f64::from(through.transmission_factor).clamp(0., 1.) * CLEAR
            });
        // Without a mode, how much its color hides counts for nothing.
        let hides = match mode {
            Some("BLEND" | "MASK") => hides * (1. - clear),
            _ => 1. - clear,
        };
        let mut paint = Paint {
            color: [on_screen(red), on_screen(green), on_screen(blue), hides.clamp(0., 1.)]
                .map(|channel| channel as f32),
            picture: None,
            wrap: [Wrap::Repeat; 2],
            sharp: false,
            glow: None,
            both_sides: material.is_some_and(|material| material.double_sided),
            hides: match mode {
                Some("MASK") => Hides::From(material.and_then(|material| material.alpha_cutoff).unwrap_or(0.5)),
                Some("BLEND") => Hides::Partly,
                _ if clear > 0. => Hides::Evenly,
                _ => Hides::All,
            },
            unlit: extensions.is_some_and(|extensions| extensions.unlit.is_some()),
        };
        if let Some(laid) = texture.or(light.and_then(|(_, texture)| texture))
            && let Some(sampler) = get(&self.document.textures, laid.index)?.sampler
        {
            let sampler = get(&self.document.samplers, sampler)?;
            paint.sharp = sampler.mag_filter == Some(9728);
            paint.wrap = [sampler.wrap_s, sampler.wrap_t].map(|wrap| match wrap {
                Some(33071) => Wrap::Clamp,
                Some(33648) => Wrap::Mirror,
                _ => Wrap::Repeat,
            });
        }
        if let Some(texture) = texture {
            paint.picture = Some(self.image(texture, Some(paint.hides), images)?);
        }
        if let Some((color, texture)) = light {
            paint.glow = Some(Glow {
                color: color.map(|channel| on_screen(f64::from(channel)) as f32),
                picture: match texture {
                    Some(texture) => Some(self.image(texture, None, images)?),
                    None => None,
                },
            });
        }
        Ok(paint)
    }

    /// Where the image of a texture is among `images`: added to them, unless it is there. Of a paint that `hides` so what
    /// is behind it, it is the color; of none, the light.
    fn image(&self, texture: &TextureUse, hides: Option<Hides>, images: &mut Vec<Used>) -> Read<usize> {
        let texture = get(&self.document.textures, texture.index)?;
        // One that has none here has it in a format not read: past the images, it is found missing.
        let image = texture
            .extensions
            .webp
            .as_ref()
            .map(|webp| webp.source)
            .or(texture.source)
            .unwrap_or(usize::MAX);
        Ok(number(images, image, hides))
    }

    /// Reads the `images` the paints of `model` name, as large as there is room for.
    fn paste(&self, images: &[Used], model: &mut Model) {
        let room = MOST.saturating_sub(model.bytes() + PART * images.len()) / 4;
        let mut missing = Vec::with_capacity(images.len());
        for used in images {
            let picture = self.picture(used.image);
            missing.push(picture.is_none());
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
            fit(&mut model.pictures, images, room);
        }
        model.pictures_missing = missing.contains(&true);
        // Where the light is that a missing one tells of is not known.
        for part in &mut model.parts {
            if part.paint.glowing().is_some_and(|at| missing[at]) {
                part.paint.glow = None;
            }
        }
    }

    fn picture(&self, image: usize) -> Option<Pixels> {
        let image = self.document.images.get(image)?;
        let within = |uri: &String| decode_base64(uri.strip_prefix("data:")?.split_once(";base64,")?.1);
        let picture = match image.buffer_view {
            Some(view) => image::load_from_memory(self.view(view).ok()?.0),
            None => image::load_from_memory(&image.uri.as_ref().and_then(within)?),
        };
        thinned(&picture.ok()?, MOST_PIXELS)
    }
}

/// Where an `image` is among `images`: added to them, unless it is there. It is kept once for all the paints it is on.
pub(super) fn number(images: &mut Vec<Used>, image: usize, hides: Option<Hides>) -> usize {
    let at = images.iter().position(|used| used.image == image);
    let at = at.unwrap_or(images.len());
    if at == images.len() {
        images.push(Used { image, hides });
    } else if hides > images[at].hides {
        images[at].hides = hides;
    }
    at
}

/// Makes the `pictures`, of the images as they are `used`, smaller until they have no more than so many pixels: the largest
/// first, and one that tells only a light before a color as large.
pub(super) fn fit(pictures: &mut [Picture], used: &[Used], most: usize) {
    while pictures.iter().map(|picture| picture.whole.colors.len()).sum::<usize>() > most {
        let largest = pictures
            .iter_mut()
            .zip(used)
            .max_by_key(|(picture, used)| picture.whole.colors.len() * if used.hides.is_none() { 4 } else { 1 });
        let Some((picture, half)) = largest.and_then(|(picture, used)| {
            let half = picture.whole.half(used.hides.unwrap_or(Hides::All), false)?;
            Some((picture, half))
        }) else {
            break;
        };
        picture.whole = half;
    }
}

/// The pixels of a picture: of one of more than `most`, those at even steps.
pub(super) fn thinned(picture: &DynamicImage, most: usize) -> Option<Pixels> {
    let sides = <[u32; 2]>::from(picture.dimensions());
    let left = |step: u32| sides.map(|side| side.div_ceil(step) as usize);
    let step = (1..).find(|&step| left(step).iter().product::<usize>() <= most)?;
    let [width, height] = left(step);
    let mut colors = Vec::with_capacity(width * height);
    for y in (0..sides[1]).step_by(step as usize) {
        colors.extend((0..sides[0]).step_by(step as usize).map(|x| picture.get_pixel(x, y).0));
    }
    (!colors.is_empty()).then_some(Pixels { width, height, colors })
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

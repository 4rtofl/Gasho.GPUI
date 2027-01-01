// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#732 on what a 3D model is read into and how it is drawn. The window that shows it
//! is tried in `file_viewer/tests.rs`, and the app itself, started to read one, in `tests/file_viewer.rs`.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use gasho_gpui::attachment::base64_encode;
use gasho_gpui::triangles::{dot, minus};
use gasho_gpui_test_support::is_the_picture_kept;
use image::{DynamicImage, GrayImage, ImageFormat, Luma, Rgba, RgbaImage};
use serde_json::{Value, json};

use super::super::formats::{Contents, Format, Reads};
use super::draw::{Depths, Frame, View, draw};
use super::glb::{Used, fit, number, thinned};
use super::{
    Glow, Hides, Look, MOST, Model, PART, PLAIN, Paint, Part, Picture, Pixels, Shape, UNPAINTED, Why, has_surface,
};

const WIDTH: usize = 200;
const HEIGHT: usize = 100;
/// How far a model reaches from the middle of a picture of that size: its shorter half, less a little.
const REACH: f32 = 47.5;

/// The faces of a block, by the numbers of their corners, which go around to the left as seen from outside.
const FACES: [[u16; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
];

/// The corners of a block 40 wide, 30 deep and 12 high, with z up as an stl has it. Its top is smaller, at the right and
/// in front, and the sides at the left and behind slope up to it: no other way to look at it shows it alike.
fn corner(at: u16) -> [f32; 3] {
    let side = |bit: u16, from: f32, to: f32| if at & bit == 0 { from } else { to };
    let top = at & 4 != 0;
    [
        side(1, if top { 20. } else { 0. }, 40.),
        side(2, 0., if top { 10. } else { 30. }),
        side(4, 0., 12.),
    ]
}

fn triangles() -> impl Iterator<Item = [u16; 3]> {
    FACES.into_iter().flat_map(|[a, b, c, d]| [[a, b, c], [a, c, d]])
}

fn stl(head: &str) -> Vec<u8> {
    let mut bytes = head.as_bytes().to_vec();
    bytes.resize(80, 0);
    bytes.extend((triangles().count() as u32).to_le_bytes());
    for triangle in triangles() {
        bytes.extend([0; 12]);
        bytes.extend(triangle.map(corner).iter().flatten().flat_map(|at| at.to_le_bytes()));
        bytes.extend([0; 2]);
    }
    bytes
}

fn stl_text() -> String {
    let mut text = "solid block\n".to_owned();
    for triangle in triangles() {
        text += "  facet normal 0 0 0\n    outer loop\n";
        for [x, y, z] in triangle.map(corner) {
            text += &format!("      vertex {x:e} {y:e} {z}\n");
        }
        text += "    endloop\n  endfacet\n";
    }
    text + "endsolid block\n"
}

fn obj() -> String {
    let mut text = "# y is up\n".to_owned();
    for [x, y, z] in (0..8).map(corner) {
        text += &format!("v {x} {z} {}\n", -y);
    }
    for face in FACES {
        let [a, b, c, d] = face.map(|corner| corner + 1);
        text += &format!("f {a} {b} {c} {d}\n");
    }
    text
}

/// A glb of what `document` says of `binary`.
fn glb(document: &Value, binary: &[u8]) -> Vec<u8> {
    let mut json = document.to_string().into_bytes();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut binary = binary.to_vec();
    binary.resize(binary.len().next_multiple_of(4), 0);
    let mut bytes = b"glTF".to_vec();
    let length = 12 + 8 + json.len() + 8 + binary.len();
    for number in [2, length, json.len()] {
        bytes.extend((number as u32).to_le_bytes());
    }
    bytes.extend(b"JSON");
    bytes.extend(json);
    bytes.extend((binary.len() as u32).to_le_bytes());
    bytes.extend(b"BIN\0");
    bytes.extend(binary);
    bytes
}

/// What the accessors of a glb are of, put together one after another.
#[derive(Default)]
struct Lists {
    accessors: Vec<Value>,
    views: Vec<Value>,
    binary: Vec<u8>,
}

impl Lists {
    /// Adds `bytes`, and tells the number of their view.
    fn view(&mut self, bytes: &[u8]) -> usize {
        self.binary.resize(self.binary.len().next_multiple_of(4), 0);
        self.views
            .push(json!({"buffer": 0, "byteOffset": self.binary.len(), "byteLength": bytes.len()}));
        self.binary.extend(bytes);
        self.views.len() - 1
    }

    /// Adds an accessor, and tells its number.
    fn accessor(&mut self, accessor: Value) -> usize {
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    fn floats<const N: usize>(&mut self, all: &[[f32; N]]) -> usize {
        let bytes: Vec<u8> = all.iter().flatten().flat_map(|number| number.to_le_bytes()).collect();
        let kind = match N {
            2 => "VEC2",
            3 => "VEC3",
            4 => "VEC4",
            _ => "MAT4",
        };
        let view = self.view(&bytes);
        self.accessor(json!({"bufferView": view, "componentType": 5126, "count": all.len(), "type": kind}))
    }

    fn corners(&mut self, all: &[u16]) -> usize {
        let bytes: Vec<u8> = all.iter().flat_map(|number| number.to_le_bytes()).collect();
        let view = self.view(&bytes);
        self.accessor(json!({"bufferView": view, "componentType": 5123, "count": all.len(), "type": "SCALAR"}))
    }

    /// The glb of what `document` says of them.
    fn glb(self, mut document: Value) -> Vec<u8> {
        document["asset"] = json!({"version": "2.0"});
        document["accessors"] = self.accessors.into();
        document["bufferViews"] = self.views.into();
        if document["buffers"].is_null() {
            document["buffers"] = json!([{"byteLength": self.binary.len()}]);
        }
        glb(&document, &self.binary)
    }
}

/// The block as programs that have z up write a glb: under a node that turns it for y to be.
fn glb_block() -> Vec<u8> {
    let mut lists = Lists::default();
    let points = lists.floats(&[0, 1, 2, 3, 4, 5, 6, 7].map(corner));
    let corners = lists.corners(&triangles().flatten().collect::<Vec<_>>());
    let half = std::f32::consts::FRAC_1_SQRT_2;
    lists.glb(json!({
        "scenes": [{"nodes": [0]}],
        "nodes": [{"rotation": [-half, 0, 0, half], "children": [1]}, {"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": points}, "indices": corners}]}],
    }))
}

/// A sheet 2 wide and 1 high, seen from the front: its corners, where they are on a picture, and its triangles.
const SHEET: [[f32; 3]; 4] = [[-1., -0.5, 0.], [1., -0.5, 0.], [1., 0.5, 0.], [-1., 0.5, 0.]];
const PLACES: [[f32; 2]; 4] = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
const SQUARE: [u16; 6] = [0, 1, 2, 0, 2, 3];

/// A sheet with `picture` on it, and a blue one 1 behind it, as `change` has them.
fn sheets_of(picture: &[u8], change: impl FnOnce(&mut Lists, &mut Value)) -> Vec<u8> {
    let mut lists = Lists::default();
    let (points, places, corners) = (lists.floats(&SHEET), lists.floats(&PLACES), lists.corners(&SQUARE));
    let picture = lists.view(picture);
    let mesh = |material: usize| {
        let attributes = json!({"POSITION": points, "TEXCOORD_0": places});
        json!({"primitives": [{"attributes": attributes, "indices": corners, "material": material}]})
    };
    let mut document = json!({
        "scenes": [{"nodes": [0, 1]}],
        "nodes": [{"mesh": 0, "translation": [0, 0, 1]}, {"mesh": 1}],
        "meshes": [mesh(0), mesh(1)],
        "materials": [
            {"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}},
            {"pbrMetallicRoughness": {"baseColorFactor": [0, 0, 1, 1]}}
        ],
        "textures": [{"source": 0, "sampler": 0}],
        "samplers": [{}],
        "images": [{"bufferView": picture, "mimeType": "image/png"}],
    });
    change(&mut lists, &mut document);
    lists.glb(document)
}

pub(in crate::ui::file_viewer) fn glb_sheets(picture: &[u8]) -> Vec<u8> {
    sheets_of(picture, |_, _| {})
}

/// The two sheets, the one in front as `change` has it: red, unless that says otherwise.
fn red_sheet(change: impl FnOnce(&mut Lists, &mut Value)) -> Model {
    let glb = sheets_of(&png(), |lists, document| {
        document["materials"][0] = json!({"pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 1]}});
        document["materials"][1]["doubleSided"] = json!(true);
        change(lists, document);
    });
    model("glb", &glb)
}

/// As seen from right behind.
fn behind() -> View {
    View::FRONT.turned([std::f32::consts::PI * 100., 0.])
}

/// A png of two pixels by two: red, green, and blue and white under them.
fn png() -> Vec<u8> {
    let pixels = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 255, 255],
    ];
    let mut png = Cursor::new(Vec::new());
    RgbaImage::from_raw(2, 2, pixels.concat())
        .unwrap()
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

/// A png as wide as it is high, `light` or black where `light` says of its columns and rows.
fn gray(side: u32, light: impl Fn(u32, u32) -> bool) -> Vec<u8> {
    let picture = GrayImage::from_fn(side, side, |x, y| Luma([if light(x, y) { 255 } else { 0 }]));
    let mut png = Cursor::new(Vec::new());
    DynamicImage::from(picture)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

/// A png of so many pixels across, red where it is `seen`, and nothing elsewhere.
fn cut_out(side: u32, seen: impl Fn(u32) -> bool) -> Vec<u8> {
    let picture = RgbaImage::from_fn(side, side, |x, _| Rgba(if seen(x) { [255, 0, 0, 255] } else { [0; 4] }));
    let mut png = Cursor::new(Vec::new());
    DynamicImage::from(picture)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

fn read(format: &str, bytes: &[u8]) -> Contents {
    let Reads::Whole(read) = Format::by_id(format).unwrap().reads else {
        panic!("{format} is read at once");
    };
    read(bytes.to_vec(), 0)
}

fn model(format: &str, bytes: &[u8]) -> Model {
    match read(format, bytes) {
        Contents::Model(model) => *model,
        other => panic!("{format}: {other:?}"),
    }
}

/// Until when a picture is waited for here.
fn later() -> Instant {
    Instant::now() + Duration::from_secs(600)
}

/// The pixels, and how near what is in them is.
struct Drawn(Vec<u8>, Depths);

impl Drawn {
    fn new(model: &Model, view: View) -> Self {
        let frame = Frame::new([WIDTH as f32, HEIGHT as f32], 1., 2);
        let (pixels, depths) = draw(model, view, frame, &AtomicBool::new(false), later()).unwrap();
        Self(pixels, depths)
    }

    /// The pixel there: red, green, blue and how much it hides.
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let at = (y * WIDTH + x) * 4;
        [self.0[at + 2], self.0[at + 1], self.0[at], self.0[at + 3]]
    }

    /// Which of red, green and blue are at each quarter of the sheet in front: the upper two, and those under them.
    fn quarters(&self) -> [[bool; 3]; 4] {
        [(81, 40), (119, 40), (81, 59), (119, 59)].map(|(x, y)| {
            let [red, green, blue, _] = self.at(x, y);
            [red, green, blue].map(|channel| channel > 128)
        })
    }

    /// Which of `count` pixels across or down have something, the first and the last.
    fn ends(count: usize, has: impl Fn(usize) -> bool) -> [f32; 2] {
        let first = (0..count).find(|&at| has(at)).expect("something is drawn");
        let last = (0..count).rfind(|&at| has(at)).expect("something is drawn");
        [first as f32, last as f32 + 1.]
    }

    /// From where to where it is across, and down.
    fn extent(&self) -> [[f32; 2]; 2] {
        [
            Self::ends(WIDTH, |x| (0..HEIGHT).any(|y| self.at(x, y)[3] > 0)),
            Self::ends(HEIGHT, |y| (0..WIDTH).any(|x| self.at(x, y)[3] > 0)),
        ]
    }
}

/// The way `model` is looked at once it is dragged from `at` by so many pixels.
fn dragged(model: &Model, view: View, at: [f32; 2], by: [f32; 2]) -> View {
    let Drawn(_, depths) = Drawn::new(model, view);
    let held = view.held(at, [WIDTH as f32, HEIGHT as f32], Some(&depths));
    view.turned_about(by, &held, model.half())
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.5
}

// Conditions 1 and 3.
#[test]
fn each_format_is_drawn_whole_in_the_middle_of_the_box_and_measured() {
    for (name, model) in [
        ("an stl", model("stl", &stl(""))),
        // Its first word is that of a text.
        ("an stl of solid", model("stl", &stl("solid block"))),
        ("an stl in text", model("stl", stl_text().as_bytes())),
        ("an obj", model("obj", obj().as_bytes())),
        ("a glb", model("glb", &glb_block())),
    ] {
        for (side, expected) in model.size.into_iter().zip([40., 12., 30.]) {
            assert!((side - expected).abs() < 1e-3, "{name}: {:?}", model.size);
        }
        assert_eq!(model.count(), 12, "{name}");
        assert_eq!(model.meters, name == "a glb", "{name}");
        let scale = REACH / (40f32.hypot(12.).hypot(30.) / 2.);
        for (view, width, height) in [(View::FRONT, 40., 12.), (View::TOP, 40., 30.), (View::SIDE, 30., 12.)] {
            let [[left, right], [top, bottom]] = Drawn::new(&model, view).extent();
            assert!(near(right - left, width * scale), "{name}, {view:?}: {left} to {right}");
            assert!(
                near(bottom - top, height * scale),
                "{name}, {view:?}: {top} to {bottom}"
            );
            assert!(near(left + right, WIDTH as f32), "{name}, {view:?}: {left} to {right}");
            assert!(near(top + bottom, HEIGHT as f32), "{name}, {view:?}: {top} to {bottom}");
        }
        // Its top is at the right and in front, which is at the left from the right, and below from above.
        let [front, top, side] = [View::FRONT, View::TOP, View::SIDE].map(|view| Drawn::new(&model, view));
        for (drawn, x, y, hides) in [
            (&front, 125, 43, 255),
            (&front, 75, 43, 0),
            (&front, 75, 58, 255),
            (&side, 80, 43, 255),
            (&side, 120, 43, 0),
            (&side, 115, 58, 255),
        ] {
            assert_eq!(drawn.at(x, y)[3], hides, "{name}: {x}, {y}");
        }
        assert_eq!(
            top.at(118, 70),
            front.at(118, 50),
            "{name}: its top faces up as its front the front"
        );
        assert!(
            top.at(118, 30)[2] > top.at(118, 70)[2],
            "{name}: the slope behind has more light"
        );
    }
}

// Condition 1: of what has no thickness that way, nothing is seen from the front.
#[test]
fn a_sheet_is_looked_at_first_from_where_it_is_seen() {
    for (name, text, view) in [
        ("a floor", "v 0 0 0\nv 1 0 0\nv 1 0 1\nv 0 0 1\nf 1 2 3 4\n", View::TOP),
        ("a wall", "v 0 0 0\nv 0 1 0\nv 0 1 1\nv 0 0 1\nf 1 2 3 4\n", View::SIDE),
        // As a coaster lies, whose edge is all that is seen from the front.
        (
            "a plate",
            "v 0 0 0\nv 50 0 0\nv 50 1 50\nv 0 1 50\nf 1 2 3 4\n",
            View::TOP,
        ),
        ("a card", "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n", View::FRONT),
    ] {
        let model = model("obj", text.as_bytes());
        assert_eq!(View::first(model.size), view, "{name}");
        assert_eq!(Drawn::new(&model, view).at(100, 50)[3], 255, "{name}");
    }
    assert_eq!(View::first(model("stl", &stl("")).size), View::FRONT);

    // One that has a thickness is seen as a line from its edge, however thin: a layer of a 3D printer is.
    let layer = "v 0 0 0\nv 200 0 0\nv 0 0.2 0\nv 200 0.2 0\nv 0 0 200\nv 200 0 200\nv 0 0.2 200\nv 200 0.2 200\n\
        f 1 3 4 2\nf 5 6 8 7\nf 1 2 6 5\nf 3 7 8 4\nf 1 5 7 3\nf 2 4 8 6\n";
    let layer = model("obj", layer.as_bytes());
    for view in [View::FRONT, View::SIDE] {
        assert!(Drawn::new(&layer, view).at(100, 50)[3] > 100, "{view:?}");
    }

    // Turned by numbers cut short, it is a little thick, which is no size of it.
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let floor = red_sheet(|_, document| {
        document["scenes"][0]["nodes"] = json!([1]);
        document["nodes"][1]["rotation"] = json!([-half, 0, 0, half]);
    });
    assert_eq!(floor.size[1], 0., "{:?}", floor.size);
    assert_eq!(View::first(floor.size), View::TOP);
}

/// That an obj or an stl of the block is read as it is.
fn is_the_block(name: &str, model: &Model) {
    for (side, expected) in model.size.into_iter().zip([40., 12., 30.]) {
        assert!((side - expected).abs() < 1e-3, "{name}: {:?}", model.size);
    }
}

// Condition 1: what other programs write besides, or in another way.
#[test]
fn a_file_is_read_as_other_programs_write_it() {
    let corners = obj().split_once('\n').unwrap().1.to_owned();
    let mut longer = stl("solid block");
    longer.extend(*b"more");
    // As the programs do that have z up, and write their corners as they have them.
    let z_up = |head: &str| {
        let mut text = format!("# {head}\n");
        for [x, y, z] in (0..8).map(corner) {
            text += &format!("v {x} {y} {z}\n");
        }
        text + &corners[corners.find("f ").unwrap()..]
    };
    for (name, format, bytes, count) in [
        // As PowerShell does.
        ("an obj after a mark", "obj", format!("\u{feff}{corners}").into(), 12),
        (
            "an stl in text after a mark",
            "stl",
            format!("\u{feff}{}", stl_text()).into(),
            12,
        ),
        (
            "an stl of two solids on one line",
            "stl",
            stl_text().repeat(2).replace('\n', " ").into(),
            24,
        ),
        (
            "a face over two lines",
            "obj",
            corners.replace("f 1 ", "f 1 \\\r\n ").into(),
            12,
        ),
        (
            "a comment that ends as a line that goes on",
            "obj",
            format!("# C:\\models\\\n{corners}").into(),
            12,
        ),
        (
            "a name in Shift_JIS, whose last byte is that of a line that goes on",
            "obj",
            [b"usemtl \x95\x5c\n".as_slice(), corners.as_bytes()].concat(),
            12,
        ),
        ("OpenSCAD's", "obj", z_up("OpenSCAD obj exporter").into(), 12),
        (
            "OpenSCAD's after a mark",
            "obj",
            format!("\u{feff}{}", z_up("OpenSCAD obj exporter")).into(),
            12,
        ),
        (
            "FreeCAD's",
            "obj",
            z_up("Created by FreeCAD <https://www.freecad.org>").into(),
            12,
        ),
        (
            "Tinkercad's",
            "obj",
            z_up("Object Export From Tinkercad Server 2015").into(),
            12,
        ),
        (
            "Cura's",
            "obj",
            z_up("URANIUM OBJ EXPORT Fri 25 Dec 2026 12:00:00").into(),
            12,
        ),
        (
            "JSCAD's",
            "obj",
            z_up("Wavefront OBJ file generated by JSCAD").into(),
            12,
        ),
        ("LeoCAD's", "obj", z_up("Model exported from LeoCAD").into(), 12),
        (
            "BRL-CAD's",
            "obj",
            z_up("BRL-CAD generated Wavefront OBJ file (Units mm)").into(),
            12,
        ),
        (
            "a normal of no numbers, and a face of two corners",
            "obj",
            format!("{corners}vn -nan(ind) -nan(ind) -nan(ind)\nf 1//1 2//1 4//1\nf 1 2\n").into(),
            13,
        ),
        (
            "normals that are not there",
            "obj",
            format!("{corners}f 1/1/1 2/1/0 4/1/9\n").into(),
            13,
        ),
        ("an stl of solid with more after it", "stl", longer, 12),
        (
            "an stl of a triangle to a line",
            "stl",
            stl_text().replace("\n    ", " ").replace("endloop\n", "endloop").into(),
            12,
        ),
        (
            "an stl with remarks",
            "stl",
            (stl_text()
                .replace("  facet", "// The next vertex ring\n  facet")
                .replace("\n    endloop", " # the last vertex\n    endloop")
                + "This solid was made by hand\n")
                .into(),
            12,
        ),
    ] {
        let model = model(format, &bytes);
        is_the_block(name, &model);
        assert_eq!(model.count(), count, "{name}");
    }
    let turned = model(
        "obj",
        (z_up("OpenSCAD obj exporter") + "vn 0 -1 0\nf 1//1 2//1 6//1\n").as_bytes(),
    );
    let upright = model("obj", format!("{corners}vn 0 0 1\nf 1//1 2//1 6//1\n").as_bytes());
    assert_eq!((&turned.points, &turned.normals), (&upright.points, &upright.normals));
    assert!(turned.z_up && !upright.z_up);
    // The Viewer opens by itself over the texts of these.
    for (name, text, has) in [
        ("block.obj", obj(), true),
        ("BLOCK.STL", stl_text(), true),
        ("empty.stl", "solid empty\nendsolid empty\n".into(), false),
    ] {
        assert_eq!(has_surface(name, &text), has, "{name}");
    }
    // What a compiler makes has the same extension.
    assert_eq!(read("obj", b"\x64\x86\x02\x00\nv .text\n"), Contents::Unknown);
}

// Condition 1: the same sheet, whichever way a glb tells its corners.
#[test]
fn a_glb_is_read_whichever_way_it_tells_its_corners() {
    type Change = fn(&mut Lists, &mut Value);
    let ways: [(&str, Change); 13] = [
        ("a list", |_, _| {}),
        ("a strip", |lists, document| {
            let front = &mut document["meshes"][0]["primitives"][0];
            front["indices"] = json!(lists.corners(&[3, 0, 2, 1]));
            front["mode"] = json!(5);
        }),
        ("a fan", |lists, document| {
            let front = &mut document["meshes"][0]["primitives"][0];
            front["indices"] = json!(lists.corners(&[0, 1, 2, 3]));
            front["mode"] = json!(6);
        }),
        ("no numbers of corners", |lists, document| {
            let points = lists.floats(&SQUARE.map(|corner| SHEET[usize::from(corner)]));
            document["meshes"][0]["primitives"][0] = json!({"attributes": {"POSITION": points}, "material": 0});
        }),
        ("whole numbers, with room between", |lists, document| {
            let points = SHEET.map(|[x, y, z]| [x, y, z, 0.].map(|side: f32| (side * 32767.) as i16));
            let bytes: Vec<u8> = points.iter().flatten().flat_map(|side| side.to_le_bytes()).collect();
            let view = lists.view(&bytes);
            lists.views[view]["byteStride"] = json!(8);
            let points = lists.accessor(json!({
                "bufferView": view, "componentType": 5122, "normalized": true, "count": 4, "type": "VEC3"
            }));
            document["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(points);
        }),
        ("those that are not 0", |lists, document| {
            let which = lists.view(&[0, 1, 2, 3]);
            let what: Vec<u8> = SHEET.iter().flatten().flat_map(|side| side.to_le_bytes()).collect();
            let what = lists.view(&what);
            let points = lists.accessor(json!({"componentType": 5126, "count": 4, "type": "VEC3", "sparse": {
                "count": 4,
                "indices": {"bufferView": which, "componentType": 5121},
                "values": {"bufferView": what}
            }}));
            document["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(points);
        }),
        ("one in place of another", |lists, document| {
            let mut points = SHEET;
            points[2] = [0.; 3];
            let points = lists.floats(&points);
            let which = lists.view(&[2]);
            let what: Vec<u8> = SHEET[2].iter().flat_map(|side| side.to_le_bytes()).collect();
            let what = lists.view(&what);
            lists.accessors[points]["sparse"] = json!({
                "count": 1,
                "indices": {"bufferView": which, "componentType": 5121},
                "values": {"bufferView": what}
            });
            document["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(points);
        }),
        ("a stride of none", |lists, _| {
            for view in &mut lists.views {
                view["byteStride"] = json!(0);
            }
        }),
        ("the name of the file its bytes were in", |_, document| {
            document["buffers"] = json!([{"uri": "model.bin"}]);
        }),
        ("a node in another", |lists, document| {
            let points = lists.floats(&SHEET.map(|[x, y, z]| [x - 0.5, y, z]));
            document["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = json!(points);
            let half = [0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 1., 1.];
            document["nodes"] = json!([
                {"matrix": half, "children": [2]},
                {"mesh": 1},
                {"mesh": 0, "translation": [1, 0, 0], "scale": [2, 2, 2]}
            ]);
        }),
        ("a node that mirrors it", |_, document| {
            document["nodes"][0]["scale"] = json!([-1, 1, 1]);
        }),
        ("a shape it is changed to", |lists, document| {
            let narrow = lists.floats(&SHEET.map(|[x, y, z]| [x * 0.5, y, z]));
            let wider = lists.floats(&SHEET.map(|[x, _, _]| [x, 0., 0.]));
            let front = &mut document["meshes"][0]["primitives"][0];
            front["attributes"]["POSITION"] = json!(narrow);
            front["targets"] = json!([{"POSITION": narrow}, {"POSITION": wider}]);
            document["meshes"][0]["weights"] = json!([0, 0.5]);
        }),
        // Some corners are bound to more joints than are told here, and one to none.
        ("a skin", |lists, document| {
            let joints = lists.view(&[0u8, 1, 0, 0].repeat(4));
            let joints = lists.accessor(json!({
                "bufferView": joints, "componentType": 5121, "count": 4, "type": "VEC4"
            }));
            let quarter = [0.25, 0.25, 0., 0.];
            let weights = lists.floats(&[quarter, quarter, [0.; 4], quarter]);
            let mut back = [0f32; 16];
            for at in [0, 5, 10, 15] {
                back[at] = 1.;
            }
            back[14] = -2.;
            let bound = lists.floats(&[back, back]);
            let front = &mut document["meshes"][0]["primitives"][0]["attributes"];
            front["JOINTS_0"] = json!(joints);
            front["WEIGHTS_0"] = json!(weights);
            document["skins"] = json!([{"joints": [2, 3], "inverseBindMatrices": bound}]);
            document["scenes"][0]["nodes"] = json!([0, 1, 2, 3]);
            document["nodes"] = json!([
                {"mesh": 0, "skin": 0, "translation": [9, 9, 9]},
                {"mesh": 1},
                {"translation": [0, 0, 3]},
                {"translation": [0, 0, 3]}
            ]);
        }),
    ];
    for (name, change) in ways {
        let model = red_sheet(change);
        for (side, expected) in model.size.into_iter().zip([2., 1., 1.]) {
            assert!((side - expected).abs() < 1e-3, "{name}: {:?}", model.size);
        }
        let front = Drawn::new(&model, View::FRONT);
        for (x, y) in [(65, 35), (135, 35), (65, 65), (135, 65)] {
            let [red, _, blue, hides] = front.at(x, y);
            assert!(
                red > 128 && blue == 0 && hides == 255,
                "{name}: {x}, {y}: {red} {blue} {hides}"
            );
        }
    }
}

// Many programs write one list of corners for all the parts of a mesh.
#[test]
fn a_part_takes_the_corners_of_its_own_triangles_alone() {
    let model = red_sheet(|lists, document| {
        // After four that are another's.
        let points = lists.floats(&[[[9.; 3]; 4], SHEET].concat());
        let halves = [&SQUARE[..3], &SQUARE[3..]].map(|half| {
            let corners: Vec<u16> = half.iter().map(|corner| corner + 4).collect();
            lists.corners(&corners)
        });
        let mut part = document["meshes"][0]["primitives"][0].clone();
        part["attributes"] = json!({"POSITION": points});
        document["meshes"][0]["primitives"] = halves
            .map(|corners| {
                let mut part = part.clone();
                part["indices"] = json!(corners);
                part
            })
            .to_vec()
            .into();
    });
    // Three of each half, and four of the sheet behind.
    assert_eq!((model.points.len(), model.count()), (10, 4));
    assert_eq!(model.size, [2., 1., 1.]);
}

// Condition 1: as three.js writes a building put together of many parts, each of which names the one list of them all. It
// took longer than a file is read for when the whole list was read for each.
#[test]
fn a_list_that_many_parts_have_in_common_is_read_soon() {
    let glb = sheets_of(&png(), |lists, document| {
        let mut points = SHEET.to_vec();
        points.resize(300_000, [9.; 3]);
        let points = lists.floats(&points);
        let part = &mut document["meshes"][0]["primitives"][0];
        part["attributes"] = json!({"POSITION": points, "NORMAL": points});
        let parts = vec![part.clone(); 2000];
        document["meshes"][0]["primitives"] = parts.into();
    });
    let begun = Instant::now();
    let model = model("glb", &glb);
    let taken = begun.elapsed();
    assert_eq!((model.size, model.count()), ([2., 1., 1.], 4002));
    assert!(taken < Duration::from_secs(10), "{taken:?}");
}

// Condition 1: as a scene of small boxes, each of another color than the one before it.
#[test]
fn a_model_of_many_parts_is_read_soon() {
    let begun = Instant::now();
    let mut shape = Shape::default();
    for corner in [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]] {
        shape.corner(corner, UNPAINTED).unwrap();
    }
    for at in 0..100_000 {
        shape.triangle([0, 1, 2]).unwrap();
        shape.paint(Paint {
            unlit: at % 2 == 0,
            ..PLAIN
        });
    }
    let model = shape.finish(true, false).unwrap();
    let taken = begun.elapsed();
    assert_eq!((model.count(), model.parts.len()), (100_000, 100_000));
    assert!(model.parts.iter().all(|part| part.count == 1));
    assert!(taken < Duration::from_secs(10), "{taken:?}");
}

// Condition 5: without the way its surface faces at each corner, there is room for as many as an stl has.
#[test]
fn a_model_too_large_with_its_normals_is_read_without_them() {
    let mut shape = Shape::default();
    for at in 0..600_000 {
        let at = f64::from(at);
        let look = Look {
            normal: [0., 0., 1.],
            ..UNPAINTED
        };
        let corners = [[at, 0., 0.], [at + 1., 0., 0.], [at, 1., 0.]].map(|point| shape.corner(point, look).unwrap());
        shape.triangle(corners).unwrap();
    }
    shape.paint(PLAIN);
    let model = shape.finish(true, false).unwrap();
    assert_eq!(model.count(), 600_000);
    assert!(model.normals.is_empty());
}

// Condition 2: a drag turns what is in front with the pointer.
#[test]
fn a_model_is_turned_with_the_pointer_and_zoomed_about_it() {
    // What is in front is at the lower left; a speck far behind it is at the upper right.
    let text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 10 10 -10\nv 10.01 10 -10\nv 10 10.01 -10\nf 1 2 3\nf 4 5 6\n";
    let corner = model("obj", text.as_bytes());
    let place = |view: View| {
        let [[left, _], [_, bottom]] = Drawn::new(&corner, view).extent();
        [left, bottom]
    };
    let [left, bottom] = place(View::FRONT);
    assert!(place(View::FRONT.turned([20., 0.]))[0] > left + 3., "to the right");
    assert!(place(View::FRONT.turned([0., 20.]))[1] > bottom + 3., "down");
    // No further than from right above or below.
    assert_eq!(View::FRONT.turned([0., 1000.]), View::TOP);

    let block = model("stl", &stl(""));
    let size = [WIDTH as f32, HEIGHT as f32];
    let half = block.half();
    let [[_, right], _] = Drawn::new(&block, View::FRONT).extent();
    let at = [right - WIDTH as f32 / 2., 0.];
    let zoomed = View::FRONT.zoomed(2., at, size, half);
    let [[left, still], [top, bottom]] = Drawn::new(&block, zoomed).extent();
    assert!(near(still, right), "{still} is at {right}");
    assert_eq!(left, 0., "it goes past the box");
    let [_, [top_before, bottom_before]] = Drawn::new(&block, View::FRONT).extent();
    assert!(near(bottom - top, (bottom_before - top_before) * 2.));
    assert_eq!(
        zoomed.zoomed(0.1, at, size, half),
        View::FRONT,
        "nor smaller than it fits"
    );

    // A wheel that turns to the side, or on past the largest, changes nothing: the picture there is not drawn again.
    for zoom in [3., 1000.] {
        let view = View::FRONT
            .turned([33., 21.])
            .zoomed(zoom, [20., -10.], size, half)
            .turned([90., -15.]);
        let factor = if zoom > 100. { 2. } else { 1. };
        for at in [[0., 0.], [31., 17.], [-44., 5.], [13., -29.]] {
            assert_eq!(view.zoomed(factor, at, size, half), view, "{zoom}, {at:?}");
        }
    }

    // Where the model is not, it is zoomed about the nearest of it.
    let under = View::FRONT.zoomed(4., [0., 45.], size, half);
    assert_eq!(Drawn::new(&block, under).at(100, 50)[3], 255, "it stays in the box");

    // It is turned about what is pressed, no faster than before it was zoomed: a corner in front stays where it is, and
    // the end of a rod.
    let edges = |view: View| {
        let [[_, right], [top, _]] = Drawn::new(&block, view).extent();
        [right, top]
    };
    let at = [35., -8.];
    let corner = View::FRONT.zoomed(6., at, size, half);
    let (before, after) = (edges(corner), edges(dragged(&block, corner, at, [30., 0.])));
    assert!(
        (after[0] - before[0]).abs() < 3. && near(after[1], before[1]),
        "{before:?} to {after:?}"
    );
    let rod = model(
        "obj",
        b"v 0 0 0\nv 200 0 0\nv 200 10 0\nv 0 10 0\nv 0 0 10\nv 200 0 10\nv 200 10 10\nv 0 10 10\n\
          f 5 6 7 8\nf 4 3 2 1\nf 8 7 3 4\nf 1 2 6 5\nf 2 3 7 6\nf 5 8 4 1\n",
    );
    let at = [46., 0.];
    let end = View::FRONT.zoomed(6., at, size, rod.half());
    for by in [[0., 0.], [360., 0.], [720., 0.], [-720., 180.], [1800., 0.]] {
        assert_eq!(
            Drawn::new(&rod, dragged(&rod, end, at, by)).at(100, 50)[3],
            255,
            "{by:?}"
        );
    }
}

// Condition 2: also what is deep in a model, as the bottom of a box is.
#[test]
fn what_is_seen_in_a_hollow_stays_there_as_it_is_turned() {
    // A frame, and a sheet as far behind it as it is wide.
    let square =
        |[x, y]: [f32; 2], side: f32, z: f32| [[x, y, z], [x + side, y, z], [x + side, y + side, z], [x, y + side, z]];
    let points = [
        square([0., 0.], 100., 100.),
        square([2., 2.], 96., 100.),
        square([65., 45.], 10., 0.),
    ]
    .concat();
    let faces = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7], [8, 9, 10, 11]];
    let front: Vec<u16> = faces.iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]).collect();
    let back: Vec<u16> = front.iter().rev().copied().collect();
    let glass = json!({"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 0.5]}});
    let size = [WIDTH as f32, HEIGHT as f32];
    let at = [REACH * 20. / (3f32.sqrt() * 50.), 0.];
    for (name, corners, material) in [
        ("its front", &front, json!({})),
        ("its back, which has no paint", &back, json!({})),
        ("glass", &front, glass.clone()),
        ("the back of glass", &back, glass),
    ] {
        let mut lists = Lists::default();
        let (points, corners) = (lists.floats(&points), lists.corners(corners));
        let hollow = lists.glb(json!({
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": points}, "indices": corners, "material": 0}]}],
            "materials": [material],
        }));
        let hollow = model("glb", &hollow);
        let half = hollow.half();
        let zoomed = View::FRONT.zoomed(8., at, size, half);
        let Drawn(_, there) = Drawn::new(&hollow, zoomed);
        // The frame is past the box.
        let edges = |view: View| Drawn::new(&hollow, view).extent().concat();
        // Pressed where nothing is, what is in the middle stays. It is what the picture has there that does, also when it
        // is not drawn yet as it is looked at.
        for (view, at) in [(zoomed, at), (zoomed, [90., 40.]), (zoomed.turned([100., 0.]), at)] {
            let before = edges(view);
            assert!(near(before[1] - before[0], 44.), "{name}: {before:?}");
            let held = view.held(at, size, Some(&there));
            for by in [[40., 0.], [0., 40.]] {
                let after = edges(view.turned_about(by, &held, half));
                assert!(
                    before
                        .iter()
                        .zip(&after)
                        .all(|(before, after)| (before - after).abs() < 3.),
                    "{name}, {at:?}, {by:?}: {before:?} to {after:?}"
                );
            }
        }
        // Made smaller where something nearer is seen, it stays under the pointer too, and as it is dragged from there:
        // here, the upper side of the frame.
        let under = [67.5, 39.5];
        let larger = View::FRONT.turned([50., 60.]).zoomed(6., [-3.5, -16.5], size, half);
        let smaller = larger.zoomed(0.7, under, size, half);
        let turned =
            [[60., 0.], [-60., 0.], [0., -60.], [0., 30.], [120., -40.]].map(|by| dragged(&hollow, smaller, under, by));
        for view in [larger, smaller].into_iter().chain(turned) {
            assert!(Drawn::new(&hollow, view).at(167, 89)[3] > 0, "{name}: {view:?}");
        }
    }
}

const RED: [bool; 3] = [true, false, false];
const GREEN: [bool; 3] = [false, true, false];
const BLUE: [bool; 3] = [false, false, true];
const WHITE: [bool; 3] = [true; 3];

// Condition 4.
#[test]
fn a_glb_has_its_colors_and_its_picture_and_what_is_nearer_hides_the_rest() {
    let sheets = model("glb", &glb_sheets(&png()));
    assert!(!sheets.pictures_missing);
    let front = Drawn::new(&sheets, View::FRONT);
    assert_eq!(front.quarters(), [RED, GREEN, BLUE, WHITE]);
    assert_eq!(front.at(100, 50)[3], 255);
    let behind = Drawn::new(&sheets, behind());
    for (x, y) in [(81, 40), (119, 40), (81, 59), (119, 59)] {
        let [red, green, blue, hides] = behind.at(x, y);
        assert!(
            blue > 128 && red < 10 && green < 10 && hides == 255,
            "{x}, {y}: {red} {green} {blue}"
        );
    }

    // It may be in what tells of it.
    let within = sheets_of(&png(), |_, document| {
        let picture = format!("data:image/png;base64,{}", base64_encode(&png()));
        document["images"][0] = json!({"uri": picture});
    });
    let within = model("glb", &within);
    assert!(!within.pictures_missing);
    assert_eq!(Drawn::new(&within, View::FRONT).quarters(), [RED, GREEN, BLUE, WHITE]);

    // One that cannot be read leaves the color, and is told.
    let avif = sheets_of(&png(), |_, document| {
        document["extensionsRequired"] = json!(["EXT_texture_avif"]);
        document["textures"][0] = json!({"extensions": {"EXT_texture_avif": {"source": 0}}});
    });
    for glb in [glb_sheets(&png()[..40]), avif] {
        let sheets = model("glb", &glb);
        assert!(sheets.pictures_missing);
        let [red, green, blue, _] = Drawn::new(&sheets, View::FRONT).at(81, 40);
        assert!(red > 128 && red == green && green == blue);
    }
}

// Condition 4: as the leaves of a tree, which would be gone as it is turned, and be there again as it is let go of.
#[test]
fn what_a_picture_has_nothing_of_is_seen_through_however_small_it_is_drawn() {
    for mode in ["MASK", "BLEND"] {
        let drawn = |picture: Vec<u8>| {
            let glb = sheets_of(&picture, |_, document| {
                document["materials"][0]["alphaMode"] = json!(mode);
            });
            Drawn::new(&model("glb", &glb), View::FRONT)
        };
        assert_eq!(
            drawn(cut_out(2, |x| x == 0)).quarters(),
            [RED, BLUE, RED, BLUE],
            "{mode}"
        );
        // One column in four, each narrower than a sample: a quarter of the red of a whole one, which is 185.
        let narrow = drawn(cut_out(512, |x| x % 4 == 0));
        let red: u32 = (70..130).map(|x| u32::from(narrow.at(x, 50)[0])).sum();
        assert!((35..58).contains(&(red / 60)), "{mode}: {red}");
    }
    // Without a mode, what it tells of how much it hides counts for nothing: all of its colors are seen, here a quarter
    // of the red and black, which is as light as black is seen.
    let whole = Drawn::new(&model("glb", &glb_sheets(&cut_out(512, |x| x % 4 == 0))), View::FRONT);
    let [red, _, blue, hides] = whole.at(100, 50);
    assert!(
        (80..96).contains(&red) && (34..49).contains(&blue) && hides == 255,
        "{red} {blue} {hides}"
    );
    // Also where another paint, whichever is first, cuts it out: it is kept once for both. It is green where it has
    // nothing, which is seen of the sheet behind.
    let picture = RgbaImage::from_fn(2, 2, |x, _| {
        Rgba(if x == 0 { [255, 0, 0, 255] } else { [0, 255, 0, 0] })
    });
    let mut png = Cursor::new(Vec::new());
    DynamicImage::from(picture)
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    for nodes in [[0, 1], [1, 0]] {
        let glb = sheets_of(png.get_ref(), |_, document| {
            document["scenes"][0]["nodes"] = json!(nodes);
            document["materials"][1] = document["materials"][0].clone();
            document["materials"][0]["alphaMode"] = json!("MASK");
            document["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([1, 0, 0, 1]);
        });
        let two = model("glb", &glb);
        assert_eq!(two.pictures.len(), 1);
        assert_eq!(
            Drawn::new(&two, View::FRONT).quarters(),
            [RED, GREEN, RED, GREEN],
            "{nodes:?}"
        );
    }
    // What hides all of it is not cut, not even where all is asked for: it is a little less by rounding.
    let glb = sheets_of(&gray(7, |_, _| true), |_, document| {
        document["materials"][0]["alphaMode"] = json!("MASK");
        document["materials"][0]["alphaCutoff"] = json!(1);
    });
    let sheet = Drawn::new(&model("glb", &glb), View::FRONT);
    for (x, y) in (70..130).flat_map(|x| (35..65).map(move |y| (x, y))) {
        assert_eq!(sheet.at(x, y), [185, 185, 185, 255], "{x} {y}");
    }
}

// Condition 4: a color is an amount of light, and a file has more than one way to tell it.
#[test]
fn a_glb_has_its_colors_whichever_way_it_tells_them() {
    for (name, material, expected) in [
        (
            "a color",
            json!({"pbrMetallicRoughness": {"baseColorFactor": [1, 0.5, 0, 1]}}),
            [255., 187.5, 0.],
        ),
        (
            "one from before",
            json!({"extensions": {"KHR_materials_pbrSpecularGlossiness": {"diffuseFactor": [1, 0.5, 0, 1]}}}),
            [255., 187.5, 0.],
        ),
        (
            "one it gives off",
            json!({"pbrMetallicRoughness": {"baseColorFactor": [0, 0, 0, 1]}, "emissiveFactor": [0, 1, 0.5]}),
            [0., 255., 187.5],
        ),
        (
            "one it gives off beside its own",
            json!({"pbrMetallicRoughness": {"baseColorFactor": [0.2, 0.2, 0.2, 1]}, "emissiveFactor": [1, 0, 0]}),
            [255., 111.2, 111.2],
        ),
        (
            "one it gives off beside white",
            json!({"emissiveFactor": [0, 0.62, 0.66]}),
            [196., 252.2, 255.],
        ),
        (
            "one it gives off that is its own",
            json!({"pbrMetallicRoughness": {"baseColorFactor": [0.2, 0, 0, 1]}, "emissiveFactor": [0.2, 0, 0]}),
            [174.7, 0., 0.],
        ),
        (
            "a cut through what is less than half there",
            json!({"alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.4]}}),
            [0., 0., 255.],
        ),
        (
            "what is more than half there",
            json!({"alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.6]}}),
            [255., 0., 0.],
        ),
        (
            "a cut through what is less there than the file says",
            json!({
                "alphaMode": "MASK", "alphaCutoff": 0.7, "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.6]}
            }),
            [0., 0., 255.],
        ),
    ] {
        let model = red_sheet(|_, document| document["materials"][0] = material);
        let seen = Drawn::new(&model, View::FRONT).at(100, 50);
        for (channel, expected) in seen.into_iter().zip(expected) {
            // What faces the front has so much of the light.
            assert!((f32::from(channel) - expected * 0.727).abs() < 2., "{name}: {seen:?}");
        }
    }
    // Black is seen by the light its surface gives back: on the dark of the window, it would not tell its form.
    for light in [0., 0.01] {
        let model = red_sheet(|_, document| {
            document["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([light, light, light, 1]);
        });
        let [red, green, blue, _] = Drawn::new(&model, View::FRONT).at(100, 50);
        assert!(
            (45..70).contains(&red) && red == green && green == blue,
            "{light}: {red}"
        );
    }
    // One that no light changes is of its own color from wherever it is seen.
    let unlit = red_sheet(|_, document| {
        document["materials"][0] = json!({
            "pbrMetallicRoughness": {"baseColorFactor": [1, 0.5, 0, 1]},
            "extensions": {"KHR_materials_unlit": {}}
        });
    });
    for view in [View::FRONT, View::FRONT.turned([100., 0.])] {
        let [red, green, blue, _] = Drawn::new(&unlit, view).at(100, 50);
        assert!(
            red == 255 && green.abs_diff(188) <= 1 && blue == 0,
            "{view:?}: {red} {green} {blue}"
        );
    }
    // Black all over, it would not be seen on the dark of the window. A picture has a black of its own, and so have the
    // colors of corners.
    for (black, seen) in [("all over", 70..85), ("in a picture", 0..1), ("at its corners", 0..1)] {
        let glb = sheets_of(&gray(2, |_, _| false), |lists, document| {
            document["materials"][0] = json!({"extensions": {"KHR_materials_unlit": {}}});
            let surface = &mut document["materials"][0]["pbrMetallicRoughness"];
            match black {
                "all over" => *surface = json!({"baseColorFactor": [0, 0, 0, 1]}),
                "in a picture" => *surface = json!({"baseColorTexture": {"index": 0}}),
                _ => {
                    *surface = json!({});
                    let colors = lists.floats(&[[0f32; 3]; 4]);
                    document["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"] = json!(colors);
                }
            }
        });
        let [red, green, blue, hides] = Drawn::new(&model("glb", &glb), View::FRONT).at(100, 50);
        assert!(
            seen.contains(&red) && red == green && green == blue && hides == 255,
            "{black}: {red} {green} {blue}, {hides}"
        );
    }
    // White all over, it would tell no form, and not be seen on the box of the light theme: it is lit as any other. White
    // beside another color is as it is told.
    for (beside, in_a_picture, seen) in [
        ([1, 1, 1, 1], false, 180..=190),
        ([1, 1, 1, 1], true, 180..=190),
        ([0, 0, 1, 1], false, 255..=255),
    ] {
        // Of a picture that cannot be read, white is left.
        let glb = sheets_of(&png()[..40], |_, document| {
            for (at, color) in [[1, 1, 1, 1], beside].into_iter().enumerate() {
                document["materials"][at] = json!({
                    "pbrMetallicRoughness": {"baseColorFactor": color},
                    "extensions": {"KHR_materials_unlit": {}}
                });
            }
            if in_a_picture {
                document["materials"][0]["pbrMetallicRoughness"] = json!({"baseColorTexture": {"index": 0}});
            }
        });
        let [red, green, blue, _] = Drawn::new(&model("glb", &glb), View::FRONT).at(100, 50);
        assert!(
            seen.contains(&red) && red == green && green == blue,
            "beside {beside:?}, {in_a_picture}: {red} {green} {blue}"
        );
    }
    // Of a picture, or of colors at its corners, it is as they are, whatever light it is told to give off.
    for told in ["in a picture", "at its corners"] {
        let glb = sheets_of(&png(), |lists, document| {
            for at in 0..2 {
                document["materials"][at] =
                    json!({"emissiveFactor": [1, 1, 1], "extensions": {"KHR_materials_unlit": {}}});
            }
            if told == "in a picture" {
                document["materials"][0]["pbrMetallicRoughness"] = json!({"baseColorTexture": {"index": 0}});
            } else {
                let colors = lists.floats(&[[1f32, 0., 0.]; 4]);
                document["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"] = json!(colors);
            }
        });
        let [red, green, blue, _] = Drawn::new(&model("glb", &glb), View::FRONT).at(81, 40);
        assert!(red > 245 && green < 10 && blue < 10, "{told}: {red} {green} {blue}");
    }
    // Glass, whatever its color says of how much it hides, which counts for nothing without `alphaMode`. Where a picture
    // tells which of it is glass, none is taken for it.
    for (through, reds) in [
        (json!({"transmissionFactor": 1}), 40..=52),
        (
            json!({"transmissionFactor": 1, "transmissionTexture": {"index": 0}}),
            185..=186,
        ),
    ] {
        let glass = red_sheet(|_, document| {
            document["materials"][0] = json!({
                "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 0.1]},
                "extensions": {"KHR_materials_transmission": through}
            });
        });
        let [red, _, blue, _] = Drawn::new(&glass, View::FRONT).at(100, 50);
        assert!(
            reds.contains(&red) && (185..=186).contains(&blue),
            "{red} {blue}, not {reds:?}"
        );
    }

    let on = json!({"index": 0});
    for (name, material) in [
        (
            "a picture from before",
            json!({"extensions": {"KHR_materials_pbrSpecularGlossiness": {"diffuseTexture": on}}}),
        ),
        (
            "a picture it gives off",
            json!({
                "pbrMetallicRoughness": {"baseColorFactor": [0, 0, 0, 1]},
                "emissiveFactor": [1, 1, 1],
                "emissiveTexture": on
            }),
        ),
    ] {
        let model = red_sheet(|_, document| document["materials"][0] = material);
        let quarters = Drawn::new(&model, View::FRONT).quarters();
        assert_eq!(quarters, [RED, GREEN, BLUE, WHITE], "{name}");
    }

    // A picture that tells where it gives off light, beside the one of its color: here of blue, at the upper left. One
    // that cannot be read, or is laid on by another list of places, tells it of nowhere.
    let light = RgbaImage::from_fn(2, 2, |x, y| Rgba([0, 0, if (x, y) == (0, 0) { 255 } else { 0 }, 255]));
    let mut picture = Cursor::new(Vec::new());
    DynamicImage::from(light)
        .write_to(&mut picture, ImageFormat::Png)
        .unwrap();
    let light = picture.into_inner();
    for (name, bytes, list, first, missing) in [
        ("one that is read", light.as_slice(), 0, [true, false, true], false),
        ("one that is not", &light[..40], 0, RED, true),
        ("one laid on another way", light.as_slice(), 1, RED, false),
    ] {
        let glb = sheets_of(&png(), |_, document| {
            let uri = format!("data:image/png;base64,{}", base64_encode(bytes));
            document["images"] = json!([document["images"][0], {"uri": uri}]);
            document["textures"] = json!([{"source": 0}, {"source": 1}]);
            document["materials"][0]["emissiveFactor"] = json!([1, 1, 1]);
            document["materials"][0]["emissiveTexture"] = json!({"index": 1, "texCoord": list});
        });
        let model = model("glb", &glb);
        assert_eq!(model.pictures_missing, missing, "{name}");
        let quarters = Drawn::new(&model, View::FRONT).quarters();
        assert_eq!(quarters, [first, GREEN, BLUE, WHITE], "{name}");
    }
    // On what is black, the picture of its color tells all the same what is cut out of it.
    let glb = sheets_of(&cut_out(2, |x| x == 0), |_, document| {
        document["materials"][0]["alphaMode"] = json!("MASK");
        document["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([0, 0, 0, 1]);
        document["materials"][0]["emissiveFactor"] = json!([0, 1, 0]);
    });
    let quarters = Drawn::new(&model("glb", &glb), View::FRONT).quarters();
    assert_eq!(quarters, [GREEN, BLUE, GREEN, BLUE]);
    // That of the light tells nothing of it: where it is clear, the black is seen, and not what is behind.
    for mode in ["MASK", "BLEND"] {
        let glb = sheets_of(&cut_out(2, |x| x == 0), |_, document| {
            document["materials"][0] = json!({
                "alphaMode": mode,
                "pbrMetallicRoughness": {"baseColorFactor": [0, 0, 0, 1]},
                "emissiveFactor": [1, 1, 1],
                "emissiveTexture": on
            });
        });
        let quarters = Drawn::new(&model("glb", &glb), View::FRONT).quarters();
        assert_eq!(quarters, [RED, [false; 3], RED, [false; 3]], "{mode}");
    }
    // Of what no light changes, not even black, none is seen.
    let glb = sheets_of(&png(), |_, document| {
        document["materials"][0] = json!({
            "pbrMetallicRoughness": {"baseColorFactor": [0, 0, 0, 1]},
            "emissiveFactor": [0, 1, 0],
            "extensions": {"KHR_materials_unlit": {}}
        });
    });
    let [red, green, ..] = Drawn::new(&model("glb", &glb), View::FRONT).at(100, 50);
    assert_eq!(red, green);
    // Alone on what has a color of its own, here nearly black.
    let model = red_sheet(|_, document| {
        document["materials"][0] = json!({
            "pbrMetallicRoughness": {"baseColorFactor": [0.001, 0.001, 0.001, 1]},
            "emissiveFactor": [1, 1, 1],
            "emissiveTexture": on
        });
    });
    let quarters = Drawn::new(&model, View::FRONT).quarters();
    assert_eq!(quarters, [RED, GREEN, BLUE, WHITE]);

    let model = red_sheet(|lists, document| {
        let (green, blue) = ([0., 1., 0.], [0., 0., 1.]);
        let colors = lists.floats(&[green, blue, blue, green]);
        let attributes = &mut document["meshes"][0]["primitives"][0]["attributes"];
        attributes["COLOR_0"] = json!(colors);
        document["materials"][0] = json!({});
    });
    let drawn = Drawn::new(&model, View::FRONT);
    assert!(
        drawn.at(65, 50)[1] > 128 && drawn.at(65, 50)[2] < 64,
        "{:?}",
        drawn.at(65, 50)
    );
    assert!(
        drawn.at(135, 50)[2] > 128 && drawn.at(135, 50)[1] < 64,
        "{:?}",
        drawn.at(135, 50)
    );
}

// Condition 4: as a pattern on a wall, on the same corners as it.
#[test]
fn of_two_surfaces_in_one_place_the_one_laid_on_the_other_is_seen() {
    for (mode, nodes, hides, seen) in [
        ("OPAQUE", [0, 1], 1., BLUE),
        ("OPAQUE", [1, 0], 1., RED),
        ("MASK", [0, 1], 1., BLUE),
        ("BLEND", [0, 1], 1., BLUE),
        ("BLEND", [1, 0], 1., BLUE),
        ("BLEND", [1, 0], 0.8, BLUE),
    ] {
        for in_another in [false, true] {
            let model = red_sheet(|_, document| {
                document["scenes"][0]["nodes"] = json!(nodes);
                document["nodes"][1]["translation"] = document["nodes"][0]["translation"].clone();
                if in_another {
                    document["nodes"] = json!([document["nodes"][0], document["nodes"][1], {"children": nodes}]);
                    document["scenes"][0]["nodes"] = json!([2]);
                }
                document["materials"][1]["alphaMode"] = json!(mode);
                document["materials"][1]["pbrMetallicRoughness"]["baseColorFactor"] = json!([0, 0, 1, hides]);
            });
            let quarters = Drawn::new(&model, View::FRONT).quarters();
            assert_eq!(quarters, [seen; 4], "{mode} {nodes:?} {hides} {in_another}");
        }
    }
}

// Condition 4: as a pane that stands aslant, whose middle is farther than what is behind the nearer half of it.
#[test]
fn a_pane_is_seen_before_what_hides_all_however_that_is_told() {
    let (sin, cos) = std::f32::consts::FRAC_PI_8.sin_cos();
    for mode in ["OPAQUE", "BLEND"] {
        let model = red_sheet(|_, document| {
            document["materials"][0]["alphaMode"] = json!(mode);
            document["materials"][1]["alphaMode"] = json!("BLEND");
            document["materials"][1]["pbrMetallicRoughness"]["baseColorFactor"] = json!([0, 0, 1, 0.3]);
            document["nodes"][1] = json!({"mesh": 1, "translation": [0, 0, 1], "rotation": [0, sin, 0, cos]});
        });
        let [red, _, blue, _] = Drawn::new(&model, View::FRONT).at(89, 64);
        // 0.7 of the red of the sheet, and 0.3 of the blue of the pane, which has less of the light.
        assert!(
            (128..133).contains(&red) && (27..32).contains(&blue),
            "{mode}: {red} {blue}"
        );
    }
}

// Condition 4: whichever is first in the file.
#[test]
fn what_is_seen_through_lies_over_what_is_behind_it() {
    for hides in [0.5, 1.] {
        let model = red_sheet(|_, document| {
            document["materials"] = [[1., 0., 0., hides], [0., 0., 1., hides]]
                .map(|color| {
                    json!({"alphaMode": "BLEND", "doubleSided": true, "pbrMetallicRoughness": {"baseColorFactor": color}})
                })
                .to_vec()
                .into();
        });
        let [red, _, blue, _] = Drawn::new(&model, View::FRONT).at(100, 50);
        assert!(red > blue && (blue > 0) == (hides < 1.), "{hides}: {red} over {blue}");
        let [red, _, blue, _] = Drawn::new(&model, behind()).at(100, 50);
        assert!(blue > red && (red > 0) == (hides < 1.), "{hides}: {blue} over {red}");
    }
}

// Condition 4: as three.js writes a box that is see-through, whose back is not to be seen through its front.
#[test]
fn what_is_seen_through_and_has_one_side_hides_as_much_as_it_says() {
    for nodes in [json!([0, 1]), json!([1, 0]), json!([0]), json!([1])] {
        let name = nodes.to_string();
        let model = red_sheet(|_, document| {
            document["materials"][0] =
                json!({"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.3]}});
            // The second faces the other way.
            document["nodes"] = json!([{"mesh": 0, "translation": [0, 0, 1]}, {"mesh": 0, "rotation": [0, 1, 0, 0]}]);
            document["scenes"][0]["nodes"] = nodes;
        });
        let [red, _, _, hides] = Drawn::new(&model, View::FRONT).at(100, 50);
        assert!(hides.abs_diff(77) <= 2 && red > 128, "{name}: {red}, {hides}");
    }
    // Where it has nothing, as beside the leaf on a card, what is behind it is seen, also from the back.
    let glb = sheets_of(&cut_out(64, |x| x < 32), |_, document| {
        document["materials"][0]["alphaMode"] = json!("BLEND");
        document["materials"][1]["alphaMode"] = json!("BLEND");
        document["nodes"][1]["rotation"] = json!([0, 1, 0, 0]);
    });
    let quarters = Drawn::new(&model("glb", &glb), View::FRONT).quarters();
    assert_eq!(quarters, [RED, BLUE, RED, BLUE]);
    // The back is not seen through it either where it hides all, as the label on a bottle.
    let model = red_sheet(|_, document| {
        document["materials"] = json!([
            {"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.3]}},
            {"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [0, 0, 1, 1]}}
        ]);
        document["nodes"][1]["rotation"] = json!([0, 1, 0, 0]);
    });
    let [red, _, blue, hides] = Drawn::new(&model, View::FRONT).at(100, 50);
    assert!(
        hides.abs_diff(77) <= 2 && red > 128 && blue == 0,
        "{red} {blue}, {hides}"
    );
    assert_eq!(Drawn::new(&model, behind()).at(100, 50)[2..], [185, 255]);

    // Nor does its own back take the place of what is behind it, of which the back is seen too: water in a cup.
    let model = red_sheet(|_, document| {
        document["materials"][0] =
            json!({"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 0, 0, 0.3]}});
        document["materials"][1]["doubleSided"] = json!(false);
        let away = [0, 1, 0, 0];
        document["nodes"] = json!([
            {"mesh": 0, "translation": [0, 0, 1]},
            {"mesh": 0, "translation": [0, 0, 0.5], "rotation": away},
            {"mesh": 1, "rotation": away}
        ]);
        document["scenes"][0]["nodes"] = json!([0, 1, 2]);
    });
    let [red, _, blue, hides] = Drawn::new(&model, View::FRONT).at(100, 50);
    assert!(
        red.abs_diff(56) <= 1 && blue.abs_diff(130) <= 1 && hides == 255,
        "{red} {blue}, {hides}"
    );
}

// Condition 3: what is not to be seen is not measured either.
#[test]
fn what_a_glb_hides_is_not_of_the_model() {
    type Change = fn(&mut Value);
    let far = json!({"mesh": 1, "translation": [9, 0, 0]});
    let ways: [(&str, Change); 5] = [
        ("hidden", |document| {
            document["nodes"][2]["extensions"] = json!({"KHR_node_visibility": {"visible": false}});
        }),
        ("in what is hidden", |document| {
            document["nodes"][2]["extensions"] = json!({"KHR_node_visibility": {"visible": true}});
            document["nodes"][3] = json!({"children": [2], "extensions": {"KHR_node_visibility": {"visible": false}}});
            document["scenes"][0]["nodes"] = json!([0, 1, 3]);
            document["extensionsRequired"] = json!(["KHR_node_visibility"]);
        }),
        ("of no size", |document| {
            document["nodes"][2]["scale"] = json!([0, 0, 0])
        }),
        ("that hides nothing", |document| {
            document["meshes"][2] = document["meshes"][1].clone();
            document["meshes"][2]["primitives"][0]["material"] = json!(2);
            document["materials"][2] =
                json!({"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 0]}});
            document["nodes"][2]["mesh"] = json!(2);
        }),
        ("cut out whole", |document| {
            document["meshes"][2] = document["meshes"][1].clone();
            document["meshes"][2]["primitives"][0]["material"] = json!(2);
            document["materials"][2] =
                json!({"alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 0.2]}});
            document["nodes"][2]["mesh"] = json!(2);
        }),
    ];
    for (name, hide) in ways {
        let model = red_sheet(|_, document| {
            for list in ["nodes", "meshes", "materials"] {
                document[list].as_array_mut().unwrap().resize(4, json!({}));
            }
            document["nodes"][2] = far.clone();
            document["scenes"][0]["nodes"] = json!([0, 1, 2]);
            hide(document);
        });
        assert_eq!((model.size, model.count()), ([2., 1., 1.], 4), "{name}");
    }
}

// Condition 4: as the black shell around a figure, turned inside out, which draws its outline.
#[test]
fn the_back_of_a_surface_of_one_side_hides_no_other() {
    let two = red_sheet(|_, document| {
        document["materials"][0]["doubleSided"] = json!(true);
        document["materials"][1]["doubleSided"] = json!(false);
    });
    let [red, _, blue, _] = Drawn::new(&two, behind()).at(100, 50);
    assert!(red > 128 && blue == 0, "{red} {blue}");
    // Alone, it is seen all the same.
    let one = red_sheet(|_, document| {
        document["materials"][1]["doubleSided"] = json!(false);
        document["scenes"][0]["nodes"] = json!([1]);
    });
    assert!(Drawn::new(&one, behind()).at(100, 50)[2] > 128);
}

// Condition 4.
#[test]
fn a_picture_is_laid_on_as_the_file_says() {
    let laid = |sampler: Value, transform: Value| {
        let glb = sheets_of(&png(), |_, document| {
            document["samplers"][0] = sampler;
            document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["extensions"] =
                json!({"KHR_texture_transform": transform});
        });
        Drawn::new(&model("glb", &glb), View::FRONT)
    };
    let next = json!({"offset": [1, 0]});
    for (wrap, quarters) in [
        (10497, [RED, GREEN, BLUE, WHITE]),
        (33648, [GREEN, RED, WHITE, BLUE]),
        (33071, [GREEN, GREEN, WHITE, WHITE]),
    ] {
        let laid = laid(json!({"wrapS": wrap}), next.clone());
        assert_eq!(laid.quarters(), quarters, "{wrap}");
    }
    // The picture turns to the right as where it is looked up turns to the left.
    let turned = laid(json!({}), json!({"rotation": std::f32::consts::FRAC_PI_2}));
    assert_eq!(turned.quarters(), [BLUE, RED, WHITE, GREEN]);

    for (wrap, quarters) in [(33648, [BLUE, WHITE, RED, GREEN]), (33071, [BLUE, WHITE, BLUE, WHITE])] {
        let laid = laid(json!({"wrapT": wrap}), json!({"offset": [0, 1]}));
        assert_eq!(laid.quarters(), quarters, "{wrap}");
    }
    // Where it is may be told by another list, which the way it is moved may name again.
    for (list, moved) in [(1, json!({})), (0, json!({"KHR_texture_transform": {"texCoord": 1}}))] {
        let glb = sheets_of(&png(), |lists, document| {
            let other = lists.floats(&PLACES.map(|[u, v]| [1. - u, v]));
            document["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_1"] = json!(other);
            document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] =
                json!({"index": 0, "texCoord": list, "extensions": moved});
        });
        let laid = Drawn::new(&model("glb", &glb), View::FRONT);
        assert_eq!(laid.quarters(), [GREEN, RED, WHITE, BLUE], "{list}");
    }
    let wide = laid(json!({}), json!({"scale": [0.5, 1]}));
    assert_eq!(wide.quarters(), [RED, RED, BLUE, BLUE]);
    // As Assimp writes the places of an obj that has three numbers for each.
    let glb = sheets_of(&png(), |lists, document| {
        let places = lists.floats(&PLACES.map(|[u, v]| [u, v, 0.]));
        document["meshes"][0]["primitives"][0]["attributes"]["TEXCOORD_0"] = json!(places);
    });
    let laid_so = Drawn::new(&model("glb", &glb), View::FRONT);
    assert_eq!(laid_so.quarters(), [RED, GREEN, BLUE, WHITE]);

    // Between two of its pixels, one goes over into the other, but for one of few pixels which is to be sharp.
    let [red, green, ..] = laid(json!({}), json!({})).at(97, 40);
    assert!(red > 20 && green > 20, "{red} {green}");
    let [red, green, ..] = laid(json!({"magFilter": 9728}), json!({})).at(97, 40);
    assert!(red > 128 && green == 0, "{red} {green}");
}

// Condition 4.
#[test]
fn a_picture_is_as_fine_as_it_was_and_its_pixels_run_together_where_it_is_seen_small() {
    // As large as the answer of the process has room for.
    let fine = model("glb", &glb_sheets(&gray(4096, |_, _| true)));
    assert_eq!(fine.pictures[0].whole.width, 2048);
    assert_eq!(Drawn::new(&fine, View::FRONT).at(100, 50), [185, 185, 185, 255]);

    // One of more pixels than there is room to read is read at even steps.
    let picture = GrayImage::from_fn(7, 5, |x, y| Luma([(y * 10 + x) as u8]));
    let read = thinned(&picture.into(), 6).unwrap();
    assert_eq!((read.width, read.height), (3, 2));
    let grays: Vec<u8> = read.colors.iter().map(|color| color[0]).collect();
    assert_eq!(grays, [0, 3, 6, 30, 33, 36]);

    // One there is no room to keep is kept smaller. What is cut out of it is as before: of a line of one pixel, less than
    // half would be left. How much it hides tells how much its color counts, unless it hides all.
    for (hides, kept) in [
        (Hides::From(0.5), [255, 0, 0, 255]),
        (Hides::Partly, [255, 0, 0, 127]),
        (Hides::All, [127, 0, 0, 127]),
    ] {
        let line = [[0; 4], [255, 0, 0, 255], [0; 4], [0; 4]];
        let picture = || Picture {
            whole: Pixels {
                width: 4,
                height: 2,
                colors: line.repeat(2),
            },
            halves: Default::default(),
        };
        let used = |hides| Used { image: 0, hides };
        let mut pictures = [picture()];
        fit(&mut pictures, &[used(Some(hides))], 2);
        assert_eq!(pictures[0].whole.colors, [kept, [0; 4]], "{hides:?}");
        // One that tells only the light that is given off is so before the others.
        let mut pictures = [picture(), picture(), picture()];
        fit(&mut pictures, &[used(Some(hides)), used(None), used(Some(hides))], 18);
        assert_eq!(pictures.map(|picture| picture.whole.width), [4, 2, 4]);
    }

    // On more than one paint, whichever is first, it is kept once, for the one that makes the most of what it tells.
    let ways = [None, Some(Hides::All), Some(Hides::Partly), Some(Hides::From(0.5))];
    for (first, second) in (0..4).flat_map(|first| (0..4).map(move |second| (first, second))) {
        let mut images = Vec::new();
        let numbers = [first, second].map(|way| number(&mut images, 7, ways[way]));
        assert_eq!((numbers, images.len()), ([0, 0], 1));
        assert_eq!(images[0].hides, ways[first.max(second)], "{first} {second}");
        assert_eq!(number(&mut images, 8, None), 1);
    }

    // As light as it is seen large, where black is seen lighter than it is: also in the rough picture of a drag, which
    // may be of a smaller one than the fine picture is.
    for (side, smooth) in [(512, 1), (512, 2), (128, 1), (128, 2)] {
        let squares = model("glb", &glb_sheets(&gray(side, |x, y| (x + y) % 2 == 0)));
        let frame = Frame::new([WIDTH as f32, HEIGHT as f32], 1., smooth);
        let (pixels, depths) = draw(&squares, View::FRONT, frame, &AtomicBool::new(false), later()).unwrap();
        let drawn = Drawn(pixels, depths);
        let all: f32 = (70..130)
            .flat_map(|x| (35..65).map(move |y| (x, y)))
            .map(|(x, y)| f32::from(drawn.at(x, y)[0]))
            .sum();
        let mean = all / (60. * 30.);
        assert!(
            (mean - (255. + 76.5) / 2. * 0.727).abs() < 4.,
            "{side} {smooth}: {mean}"
        );
    }
}

// A surface that is round is lit as one.
#[test]
fn a_surface_is_lit_by_the_way_it_faces_at_each_corner() {
    let model = red_sheet(|lists, document| {
        let (left, right) = ([-0.8, 0., 0.6], [0.8, 0., 0.6]);
        let normals = lists.floats(&[left, right, right, left]);
        document["meshes"][0]["primitives"][0]["attributes"]["NORMAL"] = json!(normals);
    });
    let drawn = Drawn::new(&model, View::FRONT);
    let [left, middle, right] = [65, 100, 135].map(|x| drawn.at(x, 50)[0]);
    assert!(left > middle + 30 && middle > right + 30, "{left} {middle} {right}");

    // Also in a node that turns it by a quarter, and makes it wider one way.
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let model = red_sheet(|lists, document| {
        let points = lists.floats(&SHEET.map(|[x, y, z]| [y / 2., -x, z]));
        let normals = lists.floats(&[[1. / 3f32.sqrt(); 3]; 4]);
        let front = &mut document["meshes"][0]["primitives"][0]["attributes"];
        front["POSITION"] = json!(points);
        front["NORMAL"] = json!(normals);
        document["nodes"][0]["rotation"] = json!([0, 0, half, half]);
        document["nodes"][0]["scale"] = json!([2, 1, 1]);
    });
    // It faces up to the left there, by 2, 1 and 2 of 3.
    let [red, ..] = Drawn::new(&model, View::FRONT).at(100, 50);
    assert!(red.abs_diff(241) <= 1, "{red}");
}

// Condition 4.
#[test]
fn an_stl_is_of_one_color_which_the_light_tells_the_sides_of_apart() {
    let block = model("stl", &stl(""));
    let drawn = Drawn::new(&block, View::FRONT.turned([-60., 50.]));
    let mut colors: HashMap<[u8; 4], usize> = HashMap::new();
    for at in 0..WIDTH * HEIGHT {
        *colors.entry(drawn.at(at % WIDTH, at / WIDTH)).or_default() += 1;
    }
    // Where two sides meet, a pixel is of both.
    let sides: Vec<[u8; 4]> = colors
        .into_iter()
        .filter(|(color, count)| color[3] == 255 && *count > 100)
        .map(|(color, _)| color)
        .collect();
    assert!(sides.len() >= 3, "{sides:?}");
    for [red, green, blue, _] in &sides {
        let share = |channel: &u8| f32::from(*channel) / f32::from(*blue);
        assert!((share(red) - 0.72 / 0.82).abs() < 0.02 && (share(green) - 0.76 / 0.82).abs() < 0.02);
    }
}

// Condition 2: as a model of many triangles is let go of, on a screen of two pixels to the window's.
#[test]
fn a_fine_picture_is_where_the_rough_one_was() {
    let block = model("stl", &stl(""));
    for size in [[200., 100.], [201., 101.], [200.6, 100.4]] {
        // Where the middle of what is drawn is, in the window.
        let middle = |scale: f32, smooth: usize| {
            let frame = Frame::new(size, scale, smooth);
            let view = View::FRONT.turned([40., 30.]);
            let (drawn, _) = draw(&block, view, frame, &AtomicBool::new(false), later()).unwrap();
            let mut sum = [0f64; 3];
            for (at, pixel) in drawn.as_chunks::<4>().0.iter().enumerate() {
                let hides = f64::from(pixel[3]);
                sum[0] += hides * ((at % frame.width) as f64 + 0.5);
                sum[1] += hides * ((at / frame.width) as f64 + 0.5);
                sum[2] += hides;
            }
            [0, 1].map(|axis| sum[axis] / sum[2] / f64::from(scale))
        };
        let (rough, fine) = (middle(1., 1), middle(2., 2));
        for axis in 0..2 {
            assert!(
                (rough[axis] - fine[axis]).abs() < 0.25,
                "{size:?}: {rough:?} to {fine:?}"
            );
        }
    }
}

// A rough picture is shown larger than it is, and goes over into what is beside the model: that is of its color, and not
// black, which would be seen around it on a light ground.
#[test]
fn what_is_beside_a_model_in_a_rough_picture_has_its_color() {
    let frame = Frame::new([WIDTH as f32, HEIGHT as f32], 1., 1);
    let sheets = red_sheet(|_, _| {});
    let (drawn, _) = draw(&sheets, View::FRONT, frame, &AtomicBool::new(false), later()).unwrap();
    let at = |x: usize, y: usize| drawn.as_chunks::<4>().0[y * WIDTH + x];
    let left = (0..WIDTH).find(|&x| at(x, 50)[3] > 0).unwrap();
    let top = (0..HEIGHT).find(|&y| at(100, y)[3] > 0).unwrap();
    let [blue, green, red, _] = at(left, 50);
    assert!(red > 128);
    for beside in [at(left - 1, 50), at(100, top - 1), at(left - 1, top - 1)] {
        assert_eq!(beside, [blue, green, red, 0]);
    }
    for beyond in [at(left - 2, 50), at(100, top - 2)] {
        assert_eq!(beyond, [0; 4]);
    }
}

// 4rtofl/Gasho.GPUI#1243: what draws a model draws the solids of a card too, and it is seen as before.
#[test]
fn a_model_is_drawn_as_before_it_was_drawn_as_a_card_s_solids() {
    let size = [80., 60.];
    let turned = View::FRONT.turned([45., 30.]);
    // Black all over, and dark at its corners, each of which faces another way.
    let black = red_sheet(|lists, document| {
        let normals = lists.floats(&[[-0.8, 0., 0.6], [0.8, 0., 0.6], [0., 0.6, 0.8], [0., -0.6, 0.8]]);
        let colors = lists.floats(&[[0., 0., 0.], [0.02, 0., 0.1], [0.3, 0.2, 0.], [1., 1., 1.]]);
        document["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] = json!([0, 0, 0, 1]);
        for (mesh, name, list) in [(0, "NORMAL", normals), (1, "COLOR_0", colors)] {
            document["meshes"][mesh]["primitives"][0]["attributes"][name] = json!(list);
        }
        document["nodes"][1] = json!({"mesh": 1, "translation": [0.6, 0.6, 0]});
    });
    // Seen through: one that faces the front, one that faces away, and one of both sides aslant through them.
    let glass = red_sheet(|_, document| {
        let pane = |color: [f32; 4], both: bool| json!({"alphaMode": "BLEND", "doubleSided": both, "pbrMetallicRoughness": {"baseColorFactor": color}});
        document["materials"] = json!([
            pane([1., 0., 0., 0.4], false),
            pane([0., 0., 1., 0.5], true),
            {"pbrMetallicRoughness": {"baseColorFactor": [0, 0.6, 0.1, 1]}}
        ]);
        let meshes = document["meshes"].as_array_mut().unwrap();
        meshes.push(meshes[1].clone());
        meshes[2]["primitives"][0]["material"] = json!(2);
        document["nodes"] = json!([
            {"mesh": 0, "translation": [0, 0, 1]},
            {"mesh": 0, "translation": [0.4, 0.3, 0.5], "rotation": [0, 1, 0, 0]},
            {"mesh": 1, "translation": [0, 0, 0.8], "rotation": [0, 0.38268343, 0, 0.9238795]},
            {"mesh": 2, "translation": [-0.3, -0.3, 0], "rotation": [0, 1, 0, 0]}
        ]);
        document["scenes"][0]["nodes"] = json!([0, 1, 2, 3]);
    });
    let laid =
        |picture: &[u8], change: fn(&mut Value)| model("glb", &sheets_of(picture, |_, document| change(document)));
    let picture = laid(&png(), |_| {});
    let squares = laid(&gray(128, |x, y| (x / 2 + y / 2) % 2 == 0), |_| {});
    let cut = laid(&cut_out(64, |x| x % 16 < 9), |document| {
        document["materials"][0]["alphaMode"] = json!("MASK");
        document["materials"][0]["emissiveFactor"] = json!([0, 0.5, 0.2]);
        document["materials"][1]["alphaMode"] = json!("BLEND");
        document["materials"][1]["pbrMetallicRoughness"] =
            json!({"baseColorTexture": {"index": 0}, "baseColorFactor": [1, 1, 0, 0.6]});
    });
    let near = |model: &Model| turned.zoomed(2.5, [12., -8.], size, model.half());
    let cases = [
        (
            "viewer-block",
            &model("stl", &stl("")),
            View::FRONT.turned([-60., 50.]),
            2,
        ),
        ("viewer-black", &black, turned, 2),
        ("viewer-glass", &glass, turned, 2),
        ("viewer-glass-moving", &glass, View::FRONT.turned([260., -20.]), 1),
        ("viewer-picture", &picture, near(&picture), 2),
        ("viewer-squares", &squares, turned, 1),
        ("viewer-cut-out", &cut, turned, 2),
    ];
    for (name, model, view, smooth) in cases {
        let frame = Frame::new(size, 1., smooth);
        let (pixels, _) = draw(model, view, frame, &AtomicBool::new(false), later()).unwrap();
        is_the_picture_kept(name, frame.width, &pixels);
    }
}

// Condition 5: what is no longer to be seen is not drawn to its end, nor what takes too long.
#[test]
fn a_picture_that_is_unwanted_is_left() {
    let frame = Frame::new([WIDTH as f32, HEIGHT as f32], 1., 1);
    let block = model("stl", &stl(""));
    assert!(draw(&block, View::FRONT, frame, &AtomicBool::new(true), later()).is_none());
    let now = Instant::now();
    assert!(draw(&block, View::FRONT, frame, &AtomicBool::new(false), now).is_none());
}

// Condition 6.
#[test]
fn a_broken_file_is_refused() {
    let looped = json!({"scenes": [{"nodes": [0]}], "nodes": [{"children": [1]}, {"children": [0]}]});
    let mut text = stl_text();
    text.truncate(text.len() / 2);
    for (name, format, bytes, why) in [
        ("an empty stl", "stl", Vec::new(), Why::Broken),
        ("an stl cut short", "stl", stl("")[..500].to_vec(), Why::Broken),
        ("an stl in text cut short", "stl", text.into(), Why::Broken),
        (
            "an stl in text cut short in its second part",
            "stl",
            (stl_text() + "solid more\n").into(),
            Why::Broken,
        ),
        (
            "an stl of nothing",
            "stl",
            b"solid a\nendsolid a\n".to_vec(),
            Why::Empty,
        ),
        ("an empty obj", "obj", Vec::new(), Why::Empty),
        (
            "an obj without the corner",
            "obj",
            b"v 0 0 0\nv 1 0 0\nf 1 2 3\n".to_vec(),
            Why::Broken,
        ),
        ("an obj of no numbers", "obj", b"v a b c\n".to_vec(), Why::Broken),
        // Of a line, nothing is seen from anywhere.
        (
            "an obj of lines",
            "obj",
            b"v 0 0 0\nv 1 0 0\nv 3 0 0\nf 1 2 3\nf 1 2 1\n".to_vec(),
            Why::Empty,
        ),
        (
            "an obj of a line aslant",
            "obj",
            b"v 0 0 0\nv 0.1 0.2 0.3\nv 0.7 1.4 2.1\nf 1 2 3\n".to_vec(),
            Why::Empty,
        ),
        ("another file", "glb", b"PK\x03\x04".to_vec(), Why::Broken),
        ("nodes in a circle", "glb", glb(&looped, b""), Why::Broken),
        ("a glb of nothing", "glb", glb(&json!({}), b""), Why::Empty),
    ] {
        assert_eq!(read(format, &bytes), Contents::Declined(why), "{name}");
    }
    let whole = glb_block();
    for end in 0..whole.len() {
        assert_eq!(read("glb", &whole[..end]), Contents::Declined(Why::Broken), "{end}");
    }
    let mut elsewhere = glb(
        &json!({
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"}],
            "bufferViews": [{"buffer": 0, "byteLength": 36}],
            "buffers": [{"uri": "model.bin", "byteLength": 36}],
        }),
        b"",
    );
    // Without the bytes after the JSON, which are none.
    elsewhere.truncate(elsewhere.len() - 8);
    let length = elsewhere.len() as u32;
    elsewhere[8..12].copy_from_slice(&length.to_le_bytes());
    assert_eq!(read("glb", &elsewhere), Contents::Declined(Why::Elsewhere));
    let needs = json!({"extensionsRequired": ["KHR_draco_mesh_compression"]});
    assert!(
        matches!(read("glb", &glb(&needs, b"")), Contents::Declined(Why::Needs(name)) if name.contains("KHR_draco"))
    );
    // Blender does not tell that it is needed: without it, one alone is there of many.
    let uses = json!({"extensionsUsed": ["EXT_mesh_gpu_instancing"]});
    assert!(
        matches!(read("glb", &glb(&uses, b"")), Contents::Declined(Why::Needs(name)) if name.contains("instancing"))
    );
}

// Condition 6: whichever byte is another, it is refused or drawn, without a panic.
#[test]
fn a_file_with_a_byte_changed_is_refused_or_drawn() {
    let frame = Frame::new([20., 10.], 1., 1);
    for (format, bytes) in [
        ("stl", stl("")),
        ("stl", stl_text().into()),
        ("obj", obj().into()),
        ("glb", glb_sheets(&png())),
    ] {
        for at in 0..bytes.len() {
            let mut bytes = bytes.clone();
            bytes[at] ^= 0x55;
            if let Contents::Model(model) = read(format, &bytes) {
                assert!(draw(&model, View::FRONT, frame, &AtomicBool::new(false), later()).is_some());
            }
        }
    }
}

// A face of an obj may turn inward, and may count its corners back from the last.
#[test]
fn an_obj_whose_face_is_an_l_leaves_its_corner_out() {
    let text =
        "v 0 0 0\nv 2 0 0\nv 2 1 0\nv 1 1 0\nv 1 2 0\nv 0 2 0\nvn 0 0 1\nf -6//1 -5//1 -4//1 -3//1 -2//1 -1//1 # L\n";
    let face = model("obj", text.as_bytes());
    assert_eq!(face.count(), 4);
    let drawn = Drawn::new(&face, View::FRONT);
    for (x, y, hides) in [(83, 33, 255), (117, 33, 0), (83, 67, 255), (117, 67, 255)] {
        assert_eq!(drawn.at(x, y)[3], hides, "{x}, {y}");
    }
}

/// How large the triangles of a model are together, as its file measures it.
fn area(model: &Model) -> f64 {
    let areas = model.triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|corner| model.points[corner as usize]);
        let (u, v) = (minus(b, a), minus(c, a));
        (dot(u, u) * dot(v, v) - dot(u, v).powi(2)).max(0.).sqrt() / 2.
    });
    let radius = model.size.iter().map(|side| side * side).sum::<f64>().sqrt() / 2.;
    f64::from(areas.sum::<f32>()) * radius * radius
}

// Nor is it filled where a corner lies on a side but for rounding, as in one that is neither upright nor level.
#[test]
fn an_l_that_is_turned_by_any_angle_leaves_its_corner_out() {
    // Three squares of 10, each of whose corners is one of the face's.
    let text = "v -5.966534 -7.930065 -1.230666\nv 0 0 0\nv 5.966534 7.930065 1.230666\n\
        v -0.634868 13.652104 -3.635519\nv -7.23627 19.374143 -8.501705\nv -13.202804 11.444078 -9.732372\n\
        v -6.601402 5.722039 -4.866186\nv -12.567936 -2.208026 -6.096852\nf 1 2 3 4 5 6 7 8\n";
    let area = area(&model("obj", text.as_bytes()));
    assert!((area - 300.).abs() < 1., "{area}");
}

// Nor where corners one after another are in one place, as those of a curve told in few digits, or where its side goes to
// a corner and back.
#[test]
fn an_l_that_goes_back_the_way_it_came_leaves_its_corner_out() {
    let corners = [[0, 0], [3, 0], [3, 4], [2, 4], [1, 4], [1, 2], [0, 2], [0, 4]];
    // However small it is.
    for power in ["", "e-100"] {
        let corners: String = (corners.iter())
            .map(|[x, y]| format!("v {x}{power} {y}{power} 0\n"))
            .collect();
        let unit: f64 = format!("1{power}").parse().unwrap();
        for face in ["1 1 2 3 4 5 5 6 7", "1 2 3 4 5 8 5 6 7", "1 2 8 8 2 3 4 5 6 7 7"] {
            let area = area(&model("obj", format!("{corners}f {face}\n").as_bytes())) / unit / unit;
            assert!((area - 10.).abs() < 0.01, "{face}, {unit}: {area}");
        }
    }
}

// Which side of it is its inside is not told.
#[test]
fn a_face_that_crosses_itself_is_made_of_triangles_all_the_same() {
    let corners = "v 0 0 0\nv 1 0 0\nv 1 2 0\nv 2 2 0\nv 2 1 0\nv 0 1 0\n";
    for (face, count) in [("1 4 2 6", 2), ("1 2 3 4 5 6", 4)] {
        let model = model("obj", format!("{corners}f {face}\n").as_bytes());
        assert_eq!(model.count(), count, "{face}");
    }
}

// The window has what the process read, to the last bit.
#[test]
fn a_model_goes_through_the_answer_of_the_process_as_it_is() {
    let read = read("glb", &glb_sheets(&png()));
    let answer = serde_json::to_vec(&read).unwrap();
    assert_eq!(serde_json::from_slice::<Contents>(&answer).unwrap(), read);

    // The longest a part is there, of four letters for each three bytes that are counted for it.
    let share = 0.012_345_679;
    let part = Part {
        count: MOST,
        paint: Paint {
            color: [share; 4],
            picture: Some(MOST),
            glow: Some(Glow {
                color: [share; 3],
                picture: Some(MOST),
            }),
            hides: Hides::From(share),
            both_sides: false,
            ..PLAIN
        },
    };
    let letters = serde_json::to_string(&part).unwrap().len() + 1;
    assert!(letters * 3 <= PART * 4, "{letters}");
}

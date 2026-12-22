// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#732 on what a 3D model is read into and how it is drawn. The window that shows it
//! is tried in `file_viewer/tests.rs`, and the app itself, started to read one, in `tests/file_viewer.rs`.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::AtomicBool;

use image::{ImageFormat, RgbaImage};
use serde_json::{Value, json};

use super::super::formats::{Contents, Format};
use super::draw::{Frame, View, draw};
use super::{BROKEN, EMPTY, Model};

const WIDTH: usize = 200;
const HEIGHT: usize = 100;
/// How far a model reaches from the middle of a picture of that size: its shorter half, less a little.
const REACH: f32 = 47.5;

/// The faces of a box, by the numbers of their corners.
const FACES: [[u16; 4]; 6] = [
    [0, 1, 3, 2],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 3, 7, 6],
    [0, 2, 6, 4],
    [1, 3, 7, 5],
];

/// The corners of a box 40 wide, 30 deep and 12 high, with z up as an stl has it.
fn corner(at: u16) -> [f32; 3] {
    let side = |bit: u16, length: f32| if at & bit == 0 { 0. } else { length };
    [side(1, 40.), side(2, 30.), side(4, 12.)]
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

/// The box as programs that have z up write a glb: under a node that turns it for y to be.
fn glb_block() -> Vec<u8> {
    let mut binary: Vec<u8> = (0..8).flat_map(corner).flat_map(f32::to_le_bytes).collect();
    binary.extend(triangles().flatten().flat_map(u16::to_le_bytes));
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let document = json!({
        "asset": {"version": "2.0"},
        "scenes": [{"nodes": [0]}],
        "nodes": [{"rotation": [-half, 0, 0, half], "children": [1]}, {"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 8, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5123, "count": 36, "type": "SCALAR"}
        ],
        "bufferViews": [
            {"buffer": 0, "byteLength": 96},
            {"buffer": 0, "byteOffset": 96, "byteLength": 72}
        ],
        "buffers": [{"byteLength": binary.len()}]
    });
    glb(&document, &binary)
}

/// A sheet 2 wide and 1 high with `picture` on it, and a blue one behind it.
fn glb_sheets(picture: &[u8]) -> Vec<u8> {
    let corners = [[-1f32, -0.5, 0.], [1., -0.5, 0.], [1., 0.5, 0.], [-1., 0.5, 0.]];
    let places = [[0f32, 1.], [1., 1.], [1., 0.], [0., 0.]];
    let mut binary: Vec<u8> = corners.into_iter().flatten().flat_map(f32::to_le_bytes).collect();
    binary.extend(places.into_iter().flatten().flat_map(f32::to_le_bytes));
    binary.extend([0u16, 1, 2, 0, 2, 3].into_iter().flat_map(u16::to_le_bytes));
    binary.extend(picture);
    let document = json!({
        "asset": {"version": "2.0"},
        "scenes": [{"nodes": [0, 1]}],
        "nodes": [{"mesh": 0, "translation": [0, 0, 1]}, {"mesh": 1}],
        "meshes": [
            {"primitives": [{"attributes": {"POSITION": 0, "TEXCOORD_0": 1}, "indices": 2, "material": 0}]},
            {"primitives": [{"attributes": {"POSITION": 0}, "indices": 2, "material": 1}]}
        ],
        "materials": [
            {"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}},
            {"pbrMetallicRoughness": {"baseColorFactor": [0, 0, 1, 1]}}
        ],
        "textures": [{"source": 0}],
        "images": [{"bufferView": 3, "mimeType": "image/png"}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC2"},
            {"bufferView": 2, "componentType": 5123, "count": 6, "type": "SCALAR"}
        ],
        "bufferViews": [
            {"buffer": 0, "byteLength": 48},
            {"buffer": 0, "byteOffset": 48, "byteLength": 32},
            {"buffer": 0, "byteOffset": 80, "byteLength": 12},
            {"buffer": 0, "byteOffset": 92, "byteLength": picture.len()}
        ],
        "buffers": [{"byteLength": binary.len()}]
    });
    glb(&document, &binary)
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

fn read(format: &str, bytes: &[u8]) -> Contents {
    (Format::by_id(format).unwrap().read)(bytes.to_vec())
}

fn model(format: &str, bytes: &[u8]) -> Model {
    match read(format, bytes) {
        Contents::Model(model) => *model,
        other => panic!("{format}: {other:?}"),
    }
}

struct Drawn(Vec<u8>);

impl Drawn {
    fn new(model: &Model, view: View) -> Self {
        let frame = Frame {
            width: WIDTH,
            height: HEIGHT,
            smooth: 2,
        };
        Self(draw(model, view, frame, &AtomicBool::new(false)).unwrap())
    }

    /// The pixel there: red, green, blue and how much it hides.
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let at = (y * WIDTH + x) * 4;
        [self.0[at + 2], self.0[at + 1], self.0[at], self.0[at + 3]]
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
    }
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
    let [[_, right], _] = Drawn::new(&block, View::FRONT).extent();
    let at = [right - WIDTH as f32 / 2., 0.];
    let zoomed = View::FRONT.zoomed(2., at, size);
    let [[left, still], [top, bottom]] = Drawn::new(&block, zoomed).extent();
    assert!(near(still, right), "{still} is at {right}");
    assert_eq!(left, 0., "it goes past the box");
    let [_, [top_before, bottom_before]] = Drawn::new(&block, View::FRONT).extent();
    assert!(near(bottom - top, (bottom_before - top_before) * 2.));
    assert_eq!(zoomed.zoomed(0.1, at, size), View::FRONT, "nor smaller than it fits");
}

// Condition 4.
#[test]
fn a_glb_has_its_colors_and_its_picture_and_what_is_nearer_hides_the_rest() {
    let sheets = model("glb", &glb_sheets(&png()));
    assert!(!sheets.pictures_missing);
    let front = Drawn::new(&sheets, View::FRONT);
    for (x, y, colors) in [
        (81, 40, [true, false, false]),
        (119, 40, [false, true, false]),
        (81, 59, [false, false, true]),
        (119, 59, [true, true, true]),
    ] {
        let [red, green, blue, hides] = front.at(x, y);
        let seen = [red, green, blue].map(|channel| channel > 128);
        assert_eq!((seen, hides), (colors, 255), "{x}, {y}: {red} {green} {blue}");
    }
    let behind = Drawn::new(&sheets, View::FRONT.turned([std::f32::consts::PI * 100., 0.]));
    for (x, y) in [(81, 40), (119, 40), (81, 59), (119, 59)] {
        let [red, green, blue, hides] = behind.at(x, y);
        assert!(
            blue > 128 && red < 10 && green < 10 && hides == 255,
            "{x}, {y}: {red} {green} {blue}"
        );
    }

    // One that cannot be read leaves the color, and is told.
    let sheets = model("glb", &glb_sheets(&png()[..40]));
    assert!(sheets.pictures_missing);
    let [red, green, blue, _] = Drawn::new(&sheets, View::FRONT).at(81, 40);
    assert!(red > 128 && red == green && green == blue);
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
    assert_eq!(sides.len(), 3, "{sides:?}");
    for [red, green, blue, _] in &sides {
        let share = |channel: &u8| f32::from(*channel) / f32::from(*blue);
        assert!((share(red) - 0.72 / 0.82).abs() < 0.02 && (share(green) - 0.76 / 0.82).abs() < 0.02);
    }
}

// Condition 5: what is no longer to be seen is not drawn to its end.
#[test]
fn a_picture_that_is_unwanted_is_left() {
    let frame = Frame {
        width: WIDTH,
        height: HEIGHT,
        smooth: 1,
    };
    let block = model("stl", &stl(""));
    assert_eq!(draw(&block, View::FRONT, frame, &AtomicBool::new(true)), None);
}

// Condition 6.
#[test]
fn a_broken_file_is_refused() {
    let looped = json!({"scenes": [{"nodes": [0]}], "nodes": [{"children": [1]}, {"children": [0]}]});
    let mut text = stl_text();
    text.truncate(text.len() / 2);
    for (name, format, bytes, why) in [
        ("an empty stl", "stl", Vec::new(), BROKEN),
        ("an stl cut short", "stl", stl("")[..500].to_vec(), BROKEN),
        ("an stl in text cut short", "stl", text.into(), BROKEN),
        ("an stl of nothing", "stl", b"solid a\nendsolid a\n".to_vec(), EMPTY),
        ("an empty obj", "obj", Vec::new(), EMPTY),
        (
            "an obj without the corner",
            "obj",
            b"v 0 0 0\nv 1 0 0\nf 1 2 3\n".to_vec(),
            BROKEN,
        ),
        ("an obj of no numbers", "obj", b"v a b c\n".to_vec(), BROKEN),
        ("another file", "glb", b"PK\x03\x04".to_vec(), BROKEN),
        ("nodes in a circle", "glb", glb(&looped, b""), BROKEN),
        ("a glb of nothing", "glb", glb(&json!({}), b""), EMPTY),
    ] {
        assert_eq!(read(format, &bytes), Contents::Refused(why.into()), "{name}");
    }
    let whole = glb_block();
    for end in 0..whole.len() {
        assert_eq!(read("glb", &whole[..end]), Contents::Refused(BROKEN.into()), "{end}");
    }
    let needs = json!({"extensionsRequired": ["KHR_draco_mesh_compression"]});
    assert!(matches!(read("glb", &glb(&needs, b"")), Contents::Refused(why) if why.contains("KHR_draco")));
}

// Condition 6: whichever byte is another, it is refused or drawn, without a panic.
#[test]
fn a_file_with_a_byte_changed_is_refused_or_drawn() {
    let frame = Frame {
        width: 20,
        height: 10,
        smooth: 1,
    };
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
                assert!(draw(&model, View::FRONT, frame, &AtomicBool::new(false)).is_some());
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

// The window has what the process read, to the last bit.
#[test]
fn a_model_goes_through_the_answer_of_the_process_as_it_is() {
    let read = read("glb", &glb_sheets(&png()));
    let answer = serde_json::to_vec(&read).unwrap();
    assert_eq!(serde_json::from_slice::<Contents>(&answer).unwrap(), read);
}

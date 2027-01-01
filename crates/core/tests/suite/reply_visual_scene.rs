// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#788 (完了の条件) on what the solids of a card are made into, how they are drawn
//! and what is pressed. The window is tried in `src/ui/g2rusl/window_tests/scene.rs`. Gasho Canary's.
#![cfg(feature = "canary")]

use std::array::from_fn;
use std::f64::consts::PI;
use std::sync::atomic::AtomicBool;

use g2rusl::tree::{Body, Color, Part, Press, Scene, Solid, Theme};
use g2rusl::{Now, Tree, check};
use gasho_gpui_core::reply_visual::cards::scene::{MOST, Made, around, beside, kind, marks, numbers, presses, view};
use gasho_gpui_core::reply_visual::model::draw::{Camera, Frame, View, draw, draw_on, spread_colors};
use gasho_gpui_test_support::is_the_picture_kept;

const HELIX: &str = include_str!("../../../../tests/fixtures/g2rusl/helix.g2");
const PLANE: &str = include_str!("../../../../tests/fixtures/g2rusl/plane.g2");
const VALLEY: &str = include_str!("../../../../tests/fixtures/g2rusl/valley.g2");

/// The tree of a text, with `values` set.
fn tree(source: &str, values: &[(&str, f64)]) -> Tree {
    let checked = check(source);
    let program = (checked.program).unwrap_or_else(|| panic!("a text with no error: {:?}", checked.diagnostics));
    let mut state = program.start();
    for (name, value) in values {
        state.set(name, *value).expect("a value of it");
    }
    program.run(&mut state, &Now::default()).expect("goes on")
}

fn scene_of(tree: &Tree) -> Scene {
    (tree.nodes.iter())
        .find_map(|node| match &node.part {
            Part::Scene(scene) => Some(scene.clone()),
            _ => None,
        })
        .expect("a scene")
}

/// A scene 10 wide and high of `solids`, seen from its front.
fn scene(solids: &str) -> Scene {
    let source = format!(
        r#"state on = "none"
<Card title="x">
  <Scene width={{200}} height={{200}} size={{10}} yaw={{0}} pitch={{0}} label="立体">{solids}</Scene>
  <Text>{{`今は ${{on}}`}}</Text>
</Card>"#
    );
    scene_of(&tree(&source, &[]))
}

/// That scene with nothing in it.
fn empty() -> Scene {
    let mut scene = scene("<Sphere x={0} y={0} z={0} r={1} />");
    scene.solids.clear();
    scene
}

fn solid(form: Body) -> Solid {
    Solid {
        form,
        opacity: 1.,
        press: None,
    }
}

/// The picture of a scene, 200 pixels wide.
struct Drawn {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

fn drawn(scene: &Scene, view: View) -> Drawn {
    let (width, height) = (200, (200. * scene.height / scene.width).round() as usize);
    let frame = Frame {
        width,
        height,
        smooth: 2,
    };
    let made = Made::new(scene, Theme::Ink, width as f32);
    let pixels = draw(&made.model, view, frame, &AtomicBool::new(false)).expect("a picture");
    Drawn { pixels, width, height }
}

impl Drawn {
    /// Red, green, blue and how much it hides.
    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let [b, g, r, a] = self.pixels.as_chunks::<4>().0[y * self.width + x];
        [r, g, b, a]
    }

    fn is_empty(&self, x: usize, y: usize) -> bool {
        self.at(x, y)[3] == 0
    }

    /// Nothing is at its edges, and something is inside.
    fn is_whole(&self) -> bool {
        let (right, bottom) = (self.width - 1, self.height - 1);
        (0..self.width).all(|x| self.is_empty(x, 0) && self.is_empty(x, bottom))
            && (0..self.height).all(|y| self.is_empty(0, y) && self.is_empty(right, y))
            && (0..self.pixels.len() / 4).any(|at| self.pixels[at * 4 + 3] == 255)
    }
}

fn front(scene: &Scene) -> View {
    view(scene, [0.; 2])
}

/// The press at a place of the picture, 200 pixels wide.
fn pressed(scene: &Scene, view: View, at: [f32; 2]) -> Option<Option<String>> {
    let made = Made::new(scene, Theme::Ink, 200.);
    let camera = Camera::new(view, [200., 200.]);
    let press = made.at(&camera, at)?;
    Some(press.map(|press| format!("{:?}", presses(scene)[press].value)))
}

// 完了の条件 1
#[test]
fn the_whole_of_a_scene_is_in_its_picture() {
    for source in [HELIX, PLANE, VALLEY] {
        let scene = scene_of(&tree(source, &[]));
        assert!(drawn(&scene, front(&scene)).is_whole(), "{source}");
    }
}

// 完了の条件 1
#[test]
fn what_is_near_hides_what_is_far_whichever_is_written_first() {
    let near = r##"<Box x={0} y={0} z={3} w={2} h={2} d={1} color="#ff0000" />"##;
    let far = r##"<Sphere x={0} y={0} z={-2} r={4} color="#0000ff" />"##;
    for solids in [format!("{near}{far}"), format!("{far}{near}")] {
        let scene = scene(&solids);
        let picture = drawn(&scene, front(&scene));
        let [r, _, b, a] = picture.at(100, 100);
        assert!(r > 100 && b == 0 && a == 255, "the near one");
        let [r, _, b, a] = picture.at(100, 40);
        assert!(r == 0 && b > 100 && a == 255, "the far one around it");
        assert!(picture.is_empty(2, 2));
        // From the back, it is the other way.
        let picture = drawn(&scene, view(&scene, [PI as f32, 0.]));
        let [r, _, b, _] = picture.at(100, 100);
        assert!(r == 0 && b > 50, "{r}, {b}");
    }
}

// 完了の条件 1: what is seen through lets what is behind it be seen, once.
#[test]
fn what_is_seen_through_shows_what_is_behind_it() {
    let glass = r##"<Sphere x={0} y={0} z={2} r={2} color="#ff0000" opacity={0.5} />"##;
    let behind = r##"<Box x={0} y={0} z={-3} w={1} h={1} d={1} color="#0000ff" />"##;
    for solids in [format!("{glass}{behind}"), format!("{behind}{glass}")] {
        let scene = scene(&solids);
        let picture = drawn(&scene, front(&scene));
        let [r, _, b, a] = picture.at(100, 100);
        assert!(r > 60 && b > 60 && a == 255, "{r}, {b}, {a}");
        // Its back is not drawn over its front.
        let alone = picture.at(100, 70)[3];
        assert!((126..=130).contains(&alone), "{alone}");
    }
}

// 完了の条件 1: what is seen through is drawn from the farthest, by each piece of a solid and not by its middle: a slope
// goes on in front of the box, and is behind it all the same where it is seen.
#[test]
fn what_is_seen_through_is_drawn_from_the_farthest_piece() {
    let slope = r##"<Surface heights={[[4, 4], [-4, -4], [-4, -4]]} w={8} d={8} color="#ff0000" color2="#ff0000" opacity={0.7} />"##;
    let front_of_it = r##"<Box x={0} y={0} z={-1} w={2} h={2} d={0.2} color="#0000ff" opacity={0.7} />"##;
    for solids in [format!("{slope}{front_of_it}"), format!("{front_of_it}{slope}")] {
        let scene = scene(&solids);
        let [r, _, b, _] = drawn(&scene, front(&scene)).at(100, 100);
        assert!(b > r && r > 0, "the box is over the slope: {r}, {b}");
        let [r, _, b, _] = drawn(&scene, view(&scene, [PI as f32, 0.])).at(100, 100);
        assert!(r > b && b > 0, "and from the back, under it: {r}, {b}");
    }
}

// 完了の条件 1 と 4: of two that are as near, as one laid on the other, the later is seen and pressed.
#[test]
fn of_two_as_near_the_later_is_seen_and_pressed() {
    let solid = |more: &str| format!("<Box x={{0}} y={{0}} z={{0}} w={{4}} h={{4}} d={{4}} {more} />");
    let (red, blue) = (solid(r##"color="#ff0000""##), solid(r##"color="#0000ff""##));
    let seen = |solids: &str| {
        let scene = scene(solids);
        let [r, _, b, _] = drawn(&scene, front(&scene)).at(100, 100);
        (r > 0, b > 0)
    };
    assert_eq!(seen(&format!("{red}{blue}")), (false, true));
    assert_eq!(seen(&format!("{blue}{red}")), (true, false));
    let tint = solid(r##"color="#0000ff" opacity={0.5}"##);
    assert_eq!(seen(&format!("{red}{tint}")), (true, true), "seen through");

    let both = scene(
        &["first", "second"]
            .map(|value| solid(&format!(r#"bind={{on}} value="{value}""#)))
            .concat(),
    );
    let second = format!("{:?}", g2rusl::Scalar::Text("second".into()));
    assert_eq!(pressed(&both, front(&both), [100., 100.]), Some(Some(second)));
}

// 完了の条件 1: each solid is as large as it says, and shut ones have their fronts out, in a mirror too.
#[test]
fn each_solid_is_where_and_as_large_as_it_says() {
    let cases = [
        ("<Sphere x={1} y={2} z={0} r={1} />", [100., 40., 140., 80.]),
        ("<Box x={-1} y={0} z={0} w={2} h={4} d={1} />", [60., 60., 100., 140.]),
        (
            "<Tube x1={-2} y1={0} z1={0} x2={2} y2={0} z2={0} r={1} />",
            [60., 80., 140., 120.],
        ),
        (
            "<Tube x1={0} y1={-2} z1={0} x2={0} y2={2} z2={0} r={1} r2={0} />",
            [80., 60., 120., 140.],
        ),
    ];
    for (solid, [left, top, right, bottom]) in cases {
        for mirrored in [false, true] {
            let scene = scene(&match mirrored {
                false => solid.to_owned(),
                // Turned about to where it was.
                true => format!("<Body scale={{-1}}><Body scale={{-1}}>{solid}</Body></Body>"),
            });
            let picture = drawn(&scene, front(&scene));
            let seen: Vec<(usize, usize)> = (0..200)
                .flat_map(|y| (0..200).map(move |x| (x, y)))
                .filter(|&(x, y)| picture.at(x, y)[3] > 127)
                .collect();
            let xs = || seen.iter().map(|(x, _)| *x as f32);
            let ys = || seen.iter().map(|(_, y)| *y as f32);
            let around = [
                xs().fold(200., f32::min),
                ys().fold(200., f32::min),
                xs().fold(0., f32::max) + 1.,
                ys().fold(0., f32::max) + 1.,
            ];
            for (is, says) in around.iter().zip([left, top, right, bottom]) {
                // A tip is thinner than a pixel, and what is near a little larger.
                assert!((is - says).abs() <= 4., "{solid}, {mirrored}: {around:?}");
            }
        }
        // Of a solid in a mirror, what is seen is its front too: as light as it is seen elsewhere.
        let once = scene(&format!("<Body scale={{-1}}>{solid}</Body>"));
        let made = Made::new(&once, Theme::Ink, 200.);
        let camera = Camera::new(front(&once), [200., 200.]);
        let model = &made.model;
        let middle: [f32; 3] = from_fn(|axis| {
            let sides = || model.points.iter().map(|point| point[axis]);
            (sides().fold(f32::MAX, f32::min) + sides().fold(f32::MIN, f32::max)) / 2.
        });
        for corners in &model.triangles {
            let [a, b, c] = corners.map(|corner| model.points[corner as usize].map(f64::from));
            let (u, v): ([f64; 3], [f64; 3]) = (from_fn(|axis| b[axis] - a[axis]), from_fn(|axis| c[axis] - a[axis]));
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let out: f64 = (0..3)
                .map(|axis| normal[axis] * (a[axis] - f64::from(middle[axis])))
                .sum();
            assert!(out >= -1e-6, "{solid}: {out}");
        }
        assert!(camera.sample([0.; 3])[0] == 100.);
    }
}

// 完了の条件 3: a body is turned around z, then x, then y, counterclockwise seen from the positive side of each.
#[test]
fn a_body_is_turned_around_z_then_x_then_y() {
    let near = |solids: &str, says: [f64; 3]| {
        let scene = scene(solids);
        let points = Made::new(&scene, Theme::Ink, 200.).model.points;
        // Of a small box, in the lengths of the scene, which the picture holds 10 of.
        let middle: [f64; 3] = from_fn(|axis| {
            let sum: f64 = points.iter().map(|point| f64::from(point[axis]) * 5.).sum();
            sum / points.len() as f64
        });
        assert!(
            (0..3).all(|axis| (middle[axis] - says[axis]).abs() < 1e-4),
            "{solids}: {middle:?}, {says:?}"
        );
    };
    let turned = |[x, y, z]: [f64; 3], [a, b, c]: [f64; 3], says| {
        let small = format!("<Box x={{{x}}} y={{{y}}} z={{{z}}} w={{0.1}} h={{0.1}} d={{0.1}} />");
        near(
            &format!("<Body turnX={{{a}}} turnY={{{b}}} turnZ={{{c}}}>{small}</Body>"),
            says,
        );
    };
    turned([1., 0., 0.], [0., 0., 90.], [0., 1., 0.]);
    turned([0., 1., 0.], [90., 0., 0.], [0., 0., 1.]);
    turned([0., 0., 1.], [0., 90., 0.], [1., 0., 0.]);
    // x goes to y, y to z, and z to x.
    turned([1., 0., 0.], [90., 90., 90.], [1., 0., 0.]);
    turned([0., 1., 0.], [90., 90., 0.], [1., 0., 0.]);
    near(
        r#"<Body x={1} turnY={90} scale={2}><Body z={1} turnZ={90} scale={3}>
        <Box x={1} y={0} z={0} w={0.1} h={0.1} d={0.1} /></Body></Body>"#,
        [3., 6., 0.],
    );
}

// 完了の条件 2 と 3: turned to the right, what is in front goes to the right.
#[test]
fn a_scene_is_looked_at_as_it_says_and_as_it_was_turned() {
    let mut scene = scene(r##"<Sphere x={0} y={0} z={4} r={0.5} color="#ff0000" />"##);
    let at = |scene: &Scene, by| {
        let camera = Camera::new(view(scene, by), [200., 200.]);
        let [x, y, _] = camera.sample([0., 0., 0.8]);
        [x, y]
    };
    assert_eq!(at(&scene, [0.; 2]), [100., 100.]);
    assert!(at(&scene, [0.3, 0.])[0] > 110.);
    assert!(at(&scene, [0., 0.3])[1] > 110., "and down");
    let turned = front(&scene).turned([20., 20.]);
    assert!(turned.yaw > 0. && turned.pitch > 0. && turned.zoom == 1.);
    scene.yaw = 30.;
    scene.pitch = 20.;
    assert!(at(&scene, [0.; 2])[0] > 110. && at(&scene, [0.; 2])[1] > 110.);
    // Many times around is as once, and it is not turned over.
    scene.yaw = 360. * 20_000. + 30.;
    scene.pitch = 4000.;
    let far = view(&scene, [0., 2.]);
    assert!((far.yaw - 30_f32.to_radians()).abs() < 1e-3);
    assert!((far.pitch - 90_f32.to_radians()).abs() < 1e-3);
}

// 完了の条件 3
#[test]
fn a_value_is_seen_in_the_shape_the_place_and_the_way_of_the_solids() {
    // How many pixels are not as they were.
    let changed = |source: &str, name: &str, from: f64, to: f64| {
        let [a, b] = [from, to].map(|value| {
            let scene = scene_of(&tree(source, &[(name, value)]));
            drawn(&scene, front(&scene))
        });
        a.pixels.iter().zip(&b.pixels).filter(|(a, b)| a != b).count()
    };
    assert!(changed(HELIX, "twist", 34., 20.) > 500);
    assert!(changed(PLANE, "angle", 0., 30.) > 500);
    assert!(changed(VALLEY, "at", 0., 6.) > 100);
    assert_eq!(changed(PLANE, "angle", 30., 30.), 0);
}

// 完了の条件 3: the numbers a scene is moved by are those it is drawn by.
#[test]
fn the_numbers_of_a_scene_are_read_and_put_back() {
    for source in [HELIX, PLANE, VALLEY] {
        let scene = scene_of(&tree(source, &[]));
        let mut other = scene.clone();
        let mut read = Vec::new();
        numbers(&mut other, &mut |n| read.push(std::mem::take(n)));
        assert!(other != scene && kind(&other) == kind(&scene));
        let mut left = read.iter();
        numbers(&mut other, &mut |n| *n = *left.next().expect("as many"));
        assert!(left.next().is_none() && other == scene);
    }
    let [a, b] = [0., 3.].map(|at| kind(&scene_of(&tree(VALLEY, &[("at", at)]))));
    assert_ne!(a, b, "of more solids");
}

/// Two balls that are pressed, one before the other, a box that is not, in front of a third, and a body of two.
const PRESSED: &str = r#"
  <Sphere x={0} y={0} z={-3} r={2} bind={on} value="far" />
  <Sphere x={0} y={0} z={2} r={1} bind={on} value="near" />
  <Box x={-3.5} y={0} z={4} w={1} h={1} d={1} />
  <Sphere x={-3.5} y={0} z={-1} r={1} bind={on} value="hidden" />
  <Body x={3.5} bind={on} value="body">
    <Box x={0} y={1} z={0} w={1} h={1} d={1} />
    <Box x={0} y={-1} z={0} w={1} h={1} d={1} bind={on} value="own" />
  </Body>"#;

// 完了の条件 4
#[test]
fn the_nearest_solid_is_pressed() {
    let scene = scene(PRESSED);
    let says = |at| pressed(&scene, front(&scene), at).map(|press| press.unwrap_or_default());
    let text = |value: &str| Some(format!("{:?}", g2rusl::Scalar::Text(value.into())));
    assert_eq!(says([100., 100.]), text("near"));
    assert_eq!(says([100., 70.]), text("far"), "beside the near one");
    assert_eq!(says([20., 100.]), Some(String::new()), "the box is in front of it");
    assert_eq!(says([30., 86.]), text("hidden"), "beside the box");
    assert_eq!(says([170., 80.]), text("body"));
    assert_eq!(says([170., 120.]), text("own"));
    assert_eq!(says([100., 5.]), None);
    // From the back, the far one is the nearest.
    let back = view(&scene, [PI as f32, 0.]);
    let press = pressed(&scene, back, [100., 100.]).map(|press| press.unwrap_or_default());
    assert_eq!(press, text("far"));
}

// 完了の条件 4: the keys come to each where it is seen.
#[test]
fn each_press_is_seen_in_a_box() {
    let scene = scene(PRESSED);
    let seen = around(&scene, front(&scene));
    let expected = [
        [60., 60., 140., 140.],
        [80., 80., 120., 120.],
        [10., 80., 50., 120.],
        // What is in it is its own too.
        [160., 70., 180., 130.],
        [160., 110., 180., 130.],
    ];
    assert_eq!(seen.len(), expected.len());
    for (is, says) in seen.iter().zip(expected) {
        let is = is.expect("seen");
        // What is near is seen a little larger, and what is far a little smaller.
        assert!(
            (0..4).all(|side| (is[side] - says[side]).abs() < 8.),
            "{is:?}, {says:?}"
        );
    }
    // Out of the picture, there is no place for them.
    let mut far = scene;
    far.size = 1.;
    assert!(around(&far, front(&far)).iter().skip(2).all(Option::is_none));
}

#[test]
fn a_mark_is_written_where_it_is_and_inside_the_picture() {
    let scene = scene(
        r#"<Body x={1} turnZ={90}><Mark x={2} y={0} z={0} bind={on} value="m">上</Mark></Body>
        <Sphere x={0} y={0} z={0} r={4} /><Mark x={50} y={0} z={0}>外</Mark>"#,
    );
    let marks = marks(&scene, front(&scene));
    assert_eq!(marks.len(), 1, "that outside is not written");
    let mark = &marks[0];
    assert_eq!((&*mark.text, mark.press), ("上", Some(0)));
    assert!(
        (mark.at[0] - 120.).abs() < 0.01 && (mark.at[1] - 60.).abs() < 0.01,
        "{mark:?}"
    );

    let room = [200., 100.];
    assert_eq!(beside([50., 50.], [40., 16.], room), [58., 42.], "right of it");
    assert_eq!(beside([180., 50.], [40., 16.], room), [132., 42.], "or left");
    assert_eq!(beside([100., 2.], [190., 16.], room), [10., 0.], "and inside");
    assert_eq!(beside([100., 99.], [300., 16.], room), [0., 84.]);
}

/// Has `scene` made, drawn and asked for what is pressed, whatever it is of.
fn goes_through(scene: &Scene) {
    for by in [[0.; 2], [1., 0.5]] {
        let view = view(scene, by);
        assert!(view.yaw.is_finite() && view.pitch.is_finite());
        for width in [64_f32, 900.] {
            let made = Made::new(scene, Theme::Paper, width);
            let model = &made.model;
            assert!(model.triangles.len() <= MOST, "{}", model.triangles.len());
            assert!(model.points.len() <= 3 * MOST);
            assert!(model.points.iter().flatten().all(|side| side.is_finite()));
            assert!(model.normals.iter().flatten().all(|side| side.is_finite()));
            assert_eq!(model.parts.len(), made.presses.len());
        }
        let made = Made::new(scene, Theme::Paper, 64.);
        let frame = Frame {
            width: 64,
            height: 48,
            smooth: 1,
        };
        assert!(draw(&made.model, view, frame, &AtomicBool::new(false)).is_some());
        made.at(&Camera::new(view, [64., 48.]), [32., 24.]);
        around(scene, view);
        marks(scene, view);
    }
}

// 完了の条件 6
#[test]
fn as_many_solids_as_there_may_be_are_drawn() {
    let color = Color::Accent;
    let ball = |n: usize| {
        let at = |by: usize| (n * by % 17) as f64 / 2. - 4.;
        solid(Body::Sphere {
            x: at(3),
            y: at(5),
            z: at(7),
            r: 6.,
            color,
        })
    };
    let mut balls = empty();
    balls.solids = (0..g2rusl::limits::SHAPES).map(ball).collect();
    goes_through(&balls);
    for solid in &mut balls.solids {
        solid.opacity = 0.2;
    }
    goes_through(&balls);

    // As many heights as a text may give, in one surface and in many.
    let land = |rows: usize, columns: usize| {
        let row = |z: usize| (0..columns).map(|x| ((x * z) as f64 / 99.).sin()).collect();
        solid(Body::Surface {
            heights: (0..rows).map(row).collect(),
            w: 9.,
            d: 9.,
            x: 0.,
            y: 0.,
            z: 0.,
            color,
            color2: Color::Ink,
        })
    };
    for solids in [
        vec![land(440, 440)],
        vec![land(2, 90_000)],
        (0..800).map(|_| land(15, 15)).collect(),
    ] {
        balls.solids = solids;
        goes_through(&balls);
    }
}

// 完了の条件 6
#[test]
fn no_number_makes_it_fail() {
    let color = Color::Series(1);
    let odd = [
        0.,
        -0.,
        1e-300,
        1e-7,
        1.,
        1e7,
        1e300,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -3.,
    ];
    let mut odds = empty();
    for n in odd {
        for m in odd {
            let press = Press {
                name: "on".into(),
                value: g2rusl::Scalar::None,
                on: false,
            };
            let forms = [
                Body::Sphere {
                    x: n,
                    y: 0.,
                    z: m,
                    r: n,
                    color,
                },
                Body::Box {
                    x: 0.,
                    y: n,
                    z: 0.,
                    w: m,
                    h: n,
                    d: 1.,
                    color,
                },
                Body::Tube {
                    x1: n,
                    y1: 0.,
                    z1: 0.,
                    x2: m,
                    y2: 0.,
                    z2: 0.,
                    r: m,
                    r2: n,
                    color,
                },
                Body::Surface {
                    heights: vec![vec![n, 0.], vec![m, 1.]],
                    w: n,
                    d: m,
                    x: 0.,
                    y: 0.,
                    z: 0.,
                    color,
                    color2: Color::None,
                },
                Body::Mark {
                    x: n,
                    y: m,
                    z: 0.,
                    text: "印".into(),
                },
            ];
            let body = Body::Body {
                x: 0.,
                y: 0.,
                z: 0.,
                turn_x: n,
                turn_y: 0.,
                turn_z: m,
                scale: m,
                solids: forms.map(solid).into(),
            };
            odds.solids = vec![Solid {
                form: body,
                opacity: 0.5,
                press: Some(press),
            }];
            for size in [10., n] {
                odds.size = size;
                (odds.yaw, odds.pitch) = (n, m);
                goes_through(&odds);
            }
        }
    }
    // Nothing in it, and nothing painted.
    let unpainted = Body::Sphere {
        x: 0.,
        y: 0.,
        z: 0.,
        r: 1.,
        color: Color::None,
    };
    for solids in [Vec::new(), vec![solid(unpainted)]] {
        let mut scene = empty();
        scene.solids = solids;
        goes_through(&scene);
        assert!(drawn(&scene, front(&scene)).pixels.iter().all(|&side| side == 0));
    }
}

// 完了の条件 5 と 6: a picture no longer wanted is left soon, also where a few triangles are as large as it is.
#[test]
fn a_picture_that_is_unwanted_is_left() {
    let scene = scene(&"<Box x={0} y={0} z={0} w={90} h={90} d={90} />".repeat(30));
    let view = front(&scene);
    let made = Made::new(&scene, Theme::Ink, 200.);
    let frame = Frame {
        width: 200,
        height: 200,
        smooth: 1,
    };
    assert!(draw(&made.model, view, frame, &AtomicBool::new(false)).is_some());
    assert_eq!(draw(&made.model, view, frame, &AtomicBool::new(true)), None);
}

// 完了の条件 7: a round solid is round at the size it is drawn, and a thin one is in one piece.
#[test]
fn an_outline_is_round_and_a_thin_tube_is_whole() {
    let ball = scene("<Sphere x={0} y={0} z={0} r={4} />");
    for width in [400_f32, 1600.] {
        let made = Made::new(&ball, Theme::Ink, width);
        let radius = width * 0.4;
        let sides = made.model.triangles.len() as f64;
        // Rows are half as many as sides.
        let around = sides.sqrt();
        let off = f64::from(radius) * (1. - (PI / around).cos());
        assert!(off < 0.6, "{off} pixels from round at {width}");
    }
    let wire = scene("<Tube x1={-4} y1={0.31} z1={0} x2={4} y2={-0.27} z2={0} r={0.001} />");
    let picture = drawn(&wire, front(&wire));
    for x in 25..175 {
        assert!((80..120).any(|y| !picture.is_empty(x, y)), "broken at {x}");
    }
}

// 完了の条件 7: drawn larger than it is as it moves, a picture has no dark edge around what is in it.
#[test]
fn the_color_of_an_outline_goes_on_beside_it() {
    let scene = scene(r##"<Box x={0} y={0} z={0} w={4} h={4} d={4} color="#ff0000" />"##);
    let mut picture = drawn(&scene, front(&scene));
    let row = 100;
    let edge = (0..200).find(|&x| !picture.is_empty(x, row)).expect("a box");
    assert_eq!(picture.at(edge - 1, row), [0; 4]);
    let before = picture.at(edge, row);
    spread_colors(&mut picture.pixels, picture.width);
    let [red, _, _, hides] = picture.at(edge - 1, row);
    assert_eq!((red, hides), (before[0], 0));
    assert_eq!(picture.at(edge, row), before);
    assert_eq!(picture.at(edge - 2, row), [0; 4]);
    // None at all is left as it is.
    spread_colors(&mut [], 0);
}

#[test]
fn a_surface_has_the_color_of_its_height() {
    let scene = scene(r##"<Surface heights={[[0, 1], [0, 1]]} w={8} d={8} color="#ff0000" color2="#0000ff" />"##);
    let above = view(&scene, [0., 1.5]);
    let picture = drawn(&scene, above);
    let ([r, _, b, _], [r2, _, b2, _]) = (picture.at(30, 100), picture.at(170, 100));
    assert!(r > 100 && b < 60 && r2 < 60 && b2 > 100, "{r} {b} {r2} {b2}");
}

// The app on the web (4rtofl/Gasho.Epic#1661) has one thread alone.
#[test]
fn one_thread_draws_the_picture_that_several_do() {
    let scene = scene_of(&tree(HELIX, &[]));
    let view = view(&scene, [0.; 2]);
    let frame = Frame {
        width: 160,
        height: 117,
        smooth: 2,
    };
    let made = Made::new(&scene, Theme::Paper, frame.width as f32);
    let by = |threads| draw_on(threads, &made.model, view, frame, &AtomicBool::new(false)).expect("a picture");
    let one = by(1);
    assert!(one.iter().any(|&byte| byte != 0));
    for several in [2, 5, 8] {
        assert!(by(several) == one, "{several}");
    }
    let unwanted = AtomicBool::new(true);
    assert_eq!(draw_on(1, &made.model, view, frame, &unwanted), None);
}

/// Solids seen through, in front of one another and of some that are not, one of them in a mirror, and a land that goes
/// through them.
const GLASS: &str = r##"
  <Box x={-2} y={-1} z={-2} w={3} h={3} d={3} color="#101010" />
  <Sphere x={0} y={0} z={2} r={2.2} color="#ff3020" opacity={0.5} />
  <Sphere x={1.5} y={1} z={0} r={2} color="#2050ff" opacity={0.3} />
  <Body x={-1} turnX={20} turnY={30} turnZ={10} scale={-1.1}>
    <Box x={0} y={0} z={-1} w={2} h={3} d={1} color="#20c040" opacity={0.7} />
    <Tube x1={-3} y1={-2} z1={0} x2={3} y2={2} z2={1} r={0.5} r2={0} color="#ffd000" opacity={0.6} />
  </Body>
  <Surface heights={[[-3, -1, 0], [-2, 1, -1], [0, -2, 2]]} w={9} d={9} color="#8030c0" color2="#ffffff" opacity={0.8} />
  <Tube x1={3} y1={-4} z1={3} x2={3} y2={4} z2={-3} r={0.3} color="#ffffff" />"##;

// 4rtofl/Gasho.GPUI#1243: what draws a card's solids draws the Viewer's models too, and they are seen as before.
#[test]
fn solids_are_drawn_as_before_they_were_drawn_as_the_viewer_s_models() {
    let of = |source: &str| scene_of(&tree(source, &[]));
    let cases = [
        ("card-helix", of(HELIX), Theme::Ink, [0.; 2], 2),
        ("card-plane", of(PLANE), Theme::Paper, [0.4, 0.2], 2),
        ("card-valley", of(VALLEY), Theme::Ink, [-0.3, 0.1], 2),
        ("card-glass", scene(GLASS), Theme::Ink, [0.5, 0.3], 2),
        ("card-glass-moving", scene(GLASS), Theme::Paper, [2.5, -0.4], 1),
    ];
    for (name, scene, theme, by, smooth) in cases {
        let frame = Frame {
            width: 80,
            height: 60,
            smooth,
        };
        let made = Made::new(&scene, theme, frame.width as f32);
        let mut pixels = draw(&made.model, view(&scene, by), frame, &AtomicBool::new(false)).expect("a picture");
        if smooth == 1 {
            spread_colors(&mut pixels, frame.width);
        }
        is_the_picture_kept(name, frame.width, &pixels);
    }
}

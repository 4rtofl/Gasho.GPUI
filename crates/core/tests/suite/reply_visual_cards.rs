// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is calculated of the cards of a reply (4rtofl/Gasho.Epic#1460): Gasho Canary's.
#![cfg(feature = "canary")]

use g2rusl::{Now, State, Tree, check};
use gasho_gpui_core::markdown::{Block, Html, Inline, parse};
use gasho_gpui_core::reply_visual::cards;
use gasho_gpui_core::reply_visual::cards::follow::Follow;
use gasho_gpui_core::reply_visual::cards::layout::{self, Kind};
use gasho_gpui_core::reply_visual::cards::path::{Point, Segment, read, rounded};
use gasho_gpui_core::reply_visual::cards::seen::{dashes, laps, within};
use gasho_gpui_core::reply_visual::cards::ticks::{ACROSS, UP, between, snap, step};
use gasho_gpui_core::reply_visual::cards::{Cut, Written, ticket_of};

fn paragraph(text: &str) -> Vec<Inline> {
    match parse(text, Html::Text).into_iter().next() {
        Some(Block::Paragraph(spans)) => spans,
        other => panic!("not a paragraph: {other:?}"),
    }
}

fn text(text: &str) -> Inline {
    Inline::Text(text.into())
}

fn cut(spans: &[Inline], is: impl Fn(&str) -> bool) -> Option<Vec<Cut<'_, Inline>>> {
    fn written(span: &Inline) -> Written<'_> {
        match span {
            Inline::Break => Written::Break,
            Inline::Text(text) => Written::Text(text),
            _ => Written::Other,
        }
    }
    cards::cut(spans, written, is)
}

#[test]
fn a_ticket_is_a_line_of_its_own_of_six_letters_and_digits() {
    for line in ["[g2:6tqf2d]", "  [g2:6tqf2d]\t"] {
        assert_eq!(ticket_of(line), Some("6tqf2d"), "{line:?}");
    }
    for line in [
        "",
        "[g2:]",
        "[g2:6tqf2]",
        "[g2:6tqf2dd]",
        "[g2:6tqf2-]",
        "[g2:６tqf2]",
        "[g3:6tqf2d]",
        "札 [g2:6tqf2d]",
        "[g2:6tqf2d]。",
    ] {
        assert_eq!(ticket_of(line), None, "{line:?}");
    }
}

// 完了の条件 1: the card is in the ticket's place, and the words around it stay as they are.
#[test]
fn a_paragraph_is_cut_at_the_tickets_of_the_cards_there_are() {
    let is = |ticket: &str| ticket != "nocard";
    assert_eq!(cut(&paragraph("札の無い\n段落"), is), None);
    assert_eq!(cut(&paragraph("[g2:nocard]"), is), None);
    assert_eq!(
        cut(&paragraph("[g2:6tqf2d]"), is),
        Some(vec![Cut::Card("6tqf2d".into())])
    );
    assert_eq!(
        cut(
            &paragraph("前の **文**\n[g2:nocard]\n[g2:6tqf2d]\n[g2:abc123]\n後の文 [g2:abc123]"),
            is
        ),
        Some(vec![
            Cut::Lines(&[
                text("前の "),
                Inline::Strong(vec![text("文")]),
                Inline::Break,
                text("[g2:nocard]"),
            ]),
            Cut::Card("6tqf2d".into()),
            Cut::Card("abc123".into()),
            Cut::Lines(&[text("後の文 [g2:abc123]")]),
        ])
    );
    // As code, it is no ticket.
    assert_eq!(cut(&paragraph("`[g2:6tqf2d]`"), is), None);
}

#[test]
fn a_path_is_read_as_svg_writes_it() {
    use Segment::{Close, Curve, Line, Move};
    assert_eq!(
        read("M1 2l3,4H10v-1.5.5zm1 1 1 0"),
        [
            Move((1., 2.)),
            Line((4., 6.)),
            Line((10., 6.)),
            Line((10., 4.5)),
            Line((10., 5.)),
            Close,
            Move((2., 3.)),
            Line((3., 3.)),
        ]
    );
    assert_eq!(
        read("M0 0C1 0 2 1 2 2S3 4 4 4"),
        [
            Move((0., 0.)),
            Curve((1., 0.), (2., 1.), (2., 2.)),
            // The first control point mirrors the last one of the curve before.
            Curve((2., 3.), (3., 4.), (4., 4.)),
        ]
    );
    assert_eq!(
        read("M0 0Q3 0 3 3T6 6"),
        [
            Move((0., 0.)),
            Curve((2., 0.), (3., 1.), (3., 3.)),
            Curve((3., 5.), (4., 6.), (6., 6.)),
        ]
    );
    // What is no path ends it, and what is before stays.
    assert_eq!(read("M1 1L2 2X3 3"), [Move((1., 1.)), Line((2., 2.))]);
    for none in ["", "L1 1", "1 2", "M", "M1", "M1e999 0", "あ"] {
        assert!(read(none).is_empty(), "{none:?}");
    }
}

#[test]
fn an_arc_goes_round_its_middle_to_its_end() {
    // Half a circle of 10 around (10, 0), clockwise on the screen: over the top.
    let arc = read("M0 0A10 10 0 0 1 20 0");
    assert_eq!(arc.len(), 3);
    let Segment::Curve(_, _, top) = arc[1] else {
        panic!("{arc:?}")
    };
    assert!((top.0 - 10.).abs() < 1e-9 && (top.1 + 10.).abs() < 1e-9, "{top:?}");
    assert!(matches!(arc[2], Segment::Curve(_, _, to) if to == (20., 0.)));
    // The flags need no room after them, and radii too short grow.
    assert_eq!(read("M0 0a1 1 0 0120 0").len(), 3);
    assert_eq!(read("M0 0A0 5 0 0 1 9 9")[1], Segment::Line((9., 9.)));
}

#[test]
fn a_rectangle_s_corners_are_no_rounder_than_it_is_wide() {
    let square = rounded((0., 0.), 10., 4., 99.);
    assert_eq!(square[0], Segment::Move((2., 0.)));
    assert_eq!(square.len(), 1 + 4 * 2 + 1);
    assert_eq!(rounded((0., 0.), 10., 4., 0.).len(), 5);
}

#[test]
fn the_numbers_of_a_side_are_round_and_few() {
    assert_eq!(step(9. / 3.3, UP), 3.);
    assert_eq!(between(0., 9., 3.), [0., 3., 6., 9.]);
    assert_eq!(step(1. / 6., ACROSS), 0.2);
    assert_eq!(between(0., 1., 0.2), [0., 0.2, 0.4, 0.6, 0.8, 1.]);
    assert_eq!(between(-5., 5., 5.), [-5., 0., 5.]);
    assert!(between(0., 1e9, 1.).len() <= 24);
    for none in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(step(none, UP), 1.);
    }
    assert!(between(f64::NAN, 1., 1.).is_empty());
    // As far apart as numbers go.
    for step in [1., 1e300, f64::MAX] {
        let numbers = between(-1.7e308, 1.7e308, step);
        assert!(
            numbers.len() <= 24 && numbers.iter().all(|n| n.is_finite()),
            "{numbers:?}"
        );
    }
}

/// The points of `segments`.
fn points(segments: &[Segment]) -> Vec<Point> {
    let of = |segment: &Segment| match *segment {
        Segment::Move(p) | Segment::Line(p) => vec![p],
        Segment::Curve(a, b, p) => vec![a, b, p],
        Segment::Close => Vec::new(),
    };
    segments.iter().flat_map(of).collect()
}

/// The point `t` of the way along a curve.
fn on([from, a, b, to]: &[Point; 4], t: f64) -> Point {
    let left = 1. - t;
    let parts = [left * left * left, 3. * left * left * t, 3. * left * t * t, t * t * t];
    let of = |at: fn(&Point) -> f64| parts[0] * at(from) + parts[1] * at(a) + parts[2] * at(b) + parts[3] * at(to);
    (of(|p| p.0), of(|p| p.1))
}

const ROOM: [f64; 4] = [-1e4, -1e4, 1e4, 1e4];

#[test]
fn what_is_far_out_of_sight_goes_along_the_edge_and_the_rest_stays() {
    let (from, to) = (Segment::Move((0., 0.)), Segment::Line((300., 200.)));
    let curve = Segment::Curve((10., 0.), (0., 10.), (5., 5.));
    assert_eq!(within(&[from, to, curve, Segment::Close], ROOM), None);
    // It leaves the room as steep as it was.
    assert_eq!(
        within(&[from, Segment::Line((1.048576e10, 2.097152e10))], ROOM),
        Some(vec![from, Segment::Line((5e3, 1e4)), Segment::Line((1e4, 1e4))])
    );
    // Around a corner out of sight, it does not come through the middle.
    let around = [Segment::Move((-1e5, -1e4)), Segment::Line((1e4, 1.5e4))];
    let around = within(&around, ROOM).expect("cut");
    assert!(points(&around).contains(&(-1e4, 1e4)), "{around:?}");

    for d in [
        "M0 0 C1e18 0 0 1e18 0 0",
        "M0 0 C1e12 0 0 1e12 -1e12 -1e12 S5 5 100 100 Z",
        "M-1e9 50 A1e9 1e9 0 1 1 1e9 50 Z",
    ] {
        let cut = within(&read(d), ROOM).expect("cut");
        assert!(cut.len() < 400, "{d}: {}", cut.len());
        let inside = |p: &Point| p.0.abs() <= 1e4 && p.1.abs() <= 1e4;
        assert!(points(&cut).iter().all(inside), "{d}");
    }
    // Of a circle that goes through the middle, what is seen is on the curves it was, which are no circle themselves.
    let whole = read("M0 0 A1e6 1e6 0 1 1 0 2e6 A1e6 1e6 0 1 1 0 0 Z");
    let mut curves = Vec::new();
    let mut at = (0., 0.);
    for segment in &whole {
        if let Segment::Curve(a, b, to) = *segment {
            curves.push([at, a, b, to]);
            at = to;
        }
    }
    let cut = within(&whole, ROOM).expect("cut");
    let ends = cut.iter().filter_map(|segment| match *segment {
        Segment::Move(p) | Segment::Line(p) | Segment::Curve(_, _, p) => Some(p),
        Segment::Close => None,
    });
    let seen: Vec<Point> = ends.filter(|p| p.0.abs() < 9_999. && p.1 < 9e3).collect();
    assert!(seen.len() > 4, "{seen:?}");
    for (x, y) in seen {
        // Those that come through there go from left to right.
        let is_on = |curve: &[Point; 4]| {
            let (mut low, mut high) = (0., 1.);
            for _ in 0..60 {
                let middle = (low + high) / 2.;
                if on(curve, middle).0 < x {
                    low = middle
                } else {
                    high = middle
                }
            }
            let there = on(curve, low);
            (there.0 - x).abs() < 1e-3 && (there.1 - y).abs() < 1e-3
        };
        assert!(curves.iter().any(is_on), "({x}, {y})");
    }
}

#[test]
fn a_curve_through_no_place_is_not_halved_for_ever() {
    let seen = [0., 0., 400., 100.];
    for none in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let start = Segment::Move((0., 50.));
        let on = Segment::Line((200., 50.));
        // One that bends there goes straight to its end.
        let bent = [start, Segment::Curve((none, 50.), (60., none), (100., 50.)), on];
        let (drawn, count) = dashes(&bent, &[5., 5.], seen, 1000).expect("few");
        assert_eq!((count, drawn.len()), (20, 40), "{none}");
        // Of one that ends there, nothing is seen.
        let lost = [start, Segment::Curve((30., 50.), (60., 50.), (none, none)), on];
        assert_eq!(dashes(&lost, &[5., 5.], seen, 1000), Some((Vec::new(), 0)), "{none}");

        for path in [bent, lost, [Segment::Move((none, 50.)), on, Segment::Line((50., none))]] {
            let cut = within(&path, ROOM).expect("cut");
            let inside = |p: &Point| p.0.abs() <= 1e4 && p.1.abs() <= 1e4;
            assert!(cut.len() < 10 && points(&cut).iter().all(inside), "{none}: {cut:?}");
        }
    }
}

#[test]
fn a_number_goes_from_one_end_of_all_numbers_to_the_other() {
    let mut follow = Follow::default();
    follow.jump(1, &[-1e308, 0.]);
    for seconds in [0., 0.016, 0.016] {
        follow.go(1, &[1e308, 100.], seconds);
        assert!(follow.shown().iter().all(|n| n.is_finite()), "{:?}", follow.shown());
    }
    follow.go(1, &[1e308, 100.], 10.);
    assert!(!follow.go(1, &[1e308, 100.], 0.016), "it is there");
    assert_eq!(follow.shown(), [1e308, 100.]);
}

#[test]
fn the_dashes_that_are_seen_are_where_they_were() {
    let seen = [0., 0., 400., 100.];
    let long = [Segment::Move((-1e6, 50.)), Segment::Line((1e6, 50.))];
    assert_eq!(laps(&long, &[5., 5.]), 2e5);
    let (drawn, count) = dashes(&long, &[5., 5.], seen, 1000).expect("few");
    assert_eq!((count, drawn.len()), (40, 80));
    for (i, dash) in drawn.as_chunks::<2>().0.iter().enumerate() {
        let [Segment::Move(from), Segment::Line(to)] = dash else {
            panic!("no dash: {dash:?}");
        };
        let left = i as f64 * 10.;
        assert!(
            (from.0 - left).abs() < 1e-3 && (to.0 - left - 5.).abs() < 1e-3,
            "{dash:?}"
        );
    }
    // Lengths of an odd number are gone through twice.
    let (odd, _) = dashes(&long, &[5.], seen, 1000).expect("few");
    assert_eq!(points(&odd).len(), points(&drawn).len());
    // One dash goes round a corner.
    let corner = [
        Segment::Move((0., 0.)),
        Segment::Line((12., 0.)),
        Segment::Line((12., 50.)),
    ];
    let (drawn, _) = dashes(&corner, &[5., 5.], seen, 1000).expect("few");
    assert_eq!(
        drawn[2..5],
        [
            Segment::Move((10., 0.)),
            Segment::Line((12., 0.)),
            Segment::Line((12., 3.))
        ]
    );
    // Too many to be told apart, or none.
    for lengths in [&[0.01][..], &[1e-300], &[0., 0.], &[]] {
        assert_eq!(dashes(&long, lengths, seen, 1000), None, "{lengths:?}");
    }
    // Out of sight, none.
    let away = [
        Segment::Move((0., 500.)),
        Segment::Curve((1e6, 500.), (0., 9e6), (1e6, 1e6)),
    ];
    assert_eq!(dashes(&away, &[5., 5.], seen, 1000), Some((Vec::new(), 0)));
}

#[test]
fn a_slider_stops_at_its_steps() {
    assert_eq!(snap(33.4, 5., 100., 5.), 35.);
    assert_eq!(snap(f64::from(0.7f32), 0.5, 2., 0.1), 0.7);
    assert_eq!(snap(120., 0., 100., 10.), 100.);
    assert_eq!(snap(-3., 0., 100., 10.), 0.);
    // The last step may be shorter.
    assert_eq!(snap(10., 0., 10., 3.), 9.);
    // As large as whole numbers go, with no noise and none of it lost.
    assert_eq!(snap(12_345_678.4, 0., 1e8, 1.), 12_345_678.);
    assert_eq!(snap(10_000_000.3, 0., 2e7, 0.1), 10_000_000.3);
    let most = 9_007_199_254_740_991.;
    assert_eq!(snap(most, 0., most, 1.), most);
    assert_eq!(snap(-most, -most, 0., 1.), -most);
}

// 完了の条件 2 の「絵がすぐ変わる」: it goes there smoothly, and gets there.
#[test]
fn numbers_go_to_where_they_are_set_and_stop_there() {
    let mut follow = Follow::default();
    assert!(!follow.go(1, &[0., 10.], 0.016), "shown at once first");
    assert!(follow.go(1, &[100., 10.], 0.016));
    let on_the_way = follow.shown()[0];
    assert!(on_the_way > 0. && on_the_way < 100., "{on_the_way}");
    let frames = (0..120).take_while(|_| follow.go(1, &[100., 10.], 0.016)).count();
    assert!(frames < 60, "within a second: {frames}");
    assert_eq!(follow.shown(), [100., 10.]);
    assert!(!follow.go(2, &[1., 2.], 0.016), "of another drawing");
    assert_eq!(follow.shown(), [1., 2.]);
}

fn tree(source: &str, set: &[(&str, f64)]) -> Tree {
    let checked = check(source);
    let program = checked.program.unwrap_or_else(|| panic!("{:?}", checked.diagnostics));
    let mut state: State = program.start();
    for (name, value) in set {
        state.set(name, *value).expect("a value");
    }
    program.run(&mut state, &Now::default()).expect("a tree")
}

const ESTIMATE: &str = include_str!("../../../../tests/fixtures/g2rusl/estimate.g2");
const SUN: &str = include_str!("../../../../tests/fixtures/g2rusl/sun.g2");

#[test]
fn the_parts_of_a_card_are_in_groups_and_its_picture_apart() {
    let kinds = |source| -> Vec<(Kind, usize)> {
        let tree = tree(source, &[]);
        layout::groups(&tree).iter().map(|g| (g.kind, g.nodes.len())).collect()
    };
    assert_eq!(
        kinds(ESTIMATE),
        [
            (Kind::Sliders, 2),
            (Kind::Values, 1),
            (Kind::Notes, 1),
            (Kind::Actions, 1)
        ]
    );
    assert_eq!(
        kinds(SUN),
        [
            (Kind::Picture, 1),
            (Kind::Other, 1),
            (Kind::Values, 1),
            (Kind::Other, 2)
        ]
    );
}

// 完了の条件 7: what a card has fits in it, as narrow as in a window 320px wide.
#[test]
fn the_sides_and_the_sliders_fit_their_room() {
    let (picture, rest) = layout::beside(700.);
    assert!((picture + rest + layout::BESIDE - 700.).abs() < 0.01);
    assert!((picture / rest - 1.22).abs() < 0.01);
    assert_eq!(layout::bars(600., 30.), 36);
    for (room, value) in [(190f32, 30.), (220., 60.), (280., 60.), (280., 130.), (400., 200.)] {
        let bars = layout::bars(room, value) as f32 * 7. - 4.;
        assert!(bars + layout::SLIDER_VALUE + value <= room, "{value} in {room}");
    }
    // Two in a row, or one where they would be too narrow, and beside a picture.
    assert_eq!(layout::each(600., false), 288.);
    assert_eq!(layout::each(300., false), 300.);
    assert_eq!(layout::each(400., true), 400.);
    // A label goes on more lines before it takes the room of the values beside it; its words stay whole.
    assert_eq!(layout::value_room("太陽から（地球 = 1）", 30.), 39.);
    assert_eq!(layout::value_room("今", 120.), 120.);
    assert!(layout::value_room("darwin-arm64", 30.) > 90.);
    assert_eq!(layout::value_size(1, false, false), 52.);
    assert_eq!(layout::value_size(2, false, false), 40.);
    assert_eq!(layout::value_size(7, false, false), 28.);
    assert_eq!(layout::value_size(1, true, false), 44.);
}

#[test]
fn a_unit_is_large_enough_to_read_beside_a_small_value() {
    // 「17.5 組」: its digits and the room around its unit, and its unit.
    let (numbers, units) = (4. * 0.62 + 0.35, 1.);
    for size in [52f32, 44., 42., 40., 32., 30., 28.] {
        let figures = layout::figures(numbers, units, size, 600.);
        assert_eq!((figures.size, figures.unit), (size, size * 0.44), "as it was");
        assert!((figures.wide - size * (numbers + units * 0.44)).abs() < 0.01);
    }
    for size in [24f32, 22.] {
        let figures = layout::figures(numbers, units, size, 600.);
        assert_eq!((figures.size, figures.unit), (size, 12.));
        assert!((figures.wide - (size * numbers + 12.)).abs() < 0.01);
    }
}

#[test]
fn a_value_and_its_unit_fit_their_room() {
    for size in [52f32, 42., 28., 24., 22.] {
        for room in [120f32, 190., 240., 280.] {
            for (digits, units) in [(1., 0.), (4., 1.), (9., 3.), (12., 8.), (3., 14.), (1., 40.)] {
                let numbers = digits * 0.62 + if units > 0. { 0.35 } else { 0. };
                if numbers * 12. + units * 12. * 0.44 > room {
                    continue; // No size of it that is read fits.
                }
                let figures = layout::figures(numbers, units, size, room);
                let wide = figures.size * numbers + figures.unit * units;
                let of = format!("{digits} digits and {units} letters at {size} in {room}: {figures:?}");
                assert!(wide <= room + 0.01, "{of}");
                assert!((figures.wide - wide).abs() < 0.01, "{of}");
                assert!(figures.size >= 12. && figures.size <= size, "{of}");
                // A unit is smaller only where the smallest value leaves it no more room.
                assert!(figures.unit >= 11.99 || figures.size <= 12.01, "{of}");
            }
        }
    }
}

// 完了の条件 7: in the middle of a card not much higher than it is; in one that is, where it can be seen.
#[test]
fn a_picture_is_in_the_middle_or_where_it_is_seen_in_a_high_card() {
    let edge = 20.;
    // Whatever is seen of it.
    assert_eq!(layout::picture_top(460., 230., (-20., 480.), edge), 115.);
    assert_eq!(layout::picture_top(460., 230., (200., 480.), edge), 115.);
    assert_eq!(layout::picture_top(200., 200., (-20., 220.), edge), 0.);
    // At the top, then under the edge of what is seen, and no further than the end of the card.
    assert_eq!(layout::picture_top(900., 200., (-20., 400.), edge), 0.);
    assert_eq!(layout::picture_top(900., 200., (300., 720.), edge), 320.);
    assert_eq!(layout::picture_top(900., 200., (850., 920.), edge), 700.);
    // Higher than what is seen, its end comes before it stays.
    assert_eq!(layout::picture_top(1500., 600., (100., 500.), edge), 0.);
    assert_eq!(layout::picture_top(1500., 600., (400., 800.), edge), 180.);
}

// 完了の条件 9: a frame of a drawing leaves the conversation as it is, and a change of what it lays out does not.
#[test]
fn a_tree_whose_drawing_alone_moved_is_laid_out_alike() {
    let checked = check(SUN);
    let program = checked.program.expect("a card");
    let (mut state, mut now) = (program.start(), Now::default());
    let first = program.run(&mut state, &now).expect("a tree");
    assert!(program.tick(&state, &mut now, 0.1).expect("ticks"));
    let next = program.run(&mut state, &now).expect("a tree");
    assert_ne!(first, next);
    assert!(layout::alike(&first, &next));
    state.set("pick", "木星").expect("a planet");
    assert!(!layout::alike(&next, &program.run(&mut state, &now).expect("a tree")));
}

#[test]
fn a_drawing_that_leaves_out_more_is_laid_out_anew() {
    for source in [
        r#"live t = clock(100)
<Card title="点">
  <Canvas width={400} height={100} label="点の列">
    <Each of={range(0, 250 + min(100, floor(t)))} as="i"><Circle x={i} y={50} r={2} /></Each>
  </Canvas>
</Card>"#,
        r#"live t = clock(100)
<Card title="線">
  <Plot label="線の束">
    <Each of={range(0, 250 + min(100, floor(t)))} as="i"><Series points={[{ x: 0, y: i }, { x: 1, y: i }]} /></Each>
  </Plot>
</Card>"#,
    ] {
        let checked = check(source);
        let program = checked.program.unwrap_or_else(|| panic!("{:?}", checked.diagnostics));
        let (mut state, mut now) = (program.start(), Now::default());
        let first = program.run(&mut state, &now).expect("a tree");
        assert!(program.tick(&state, &mut now, 0.1).expect("ticks"));
        let next = program.run(&mut state, &now).expect("a tree");
        assert!(!layout::alike(&first, &next), "{source}");
    }
}

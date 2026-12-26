// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An obj: a text of corners and of the faces between them. It does not tell which way is up: y is, as most programs
//! write one, but for those known to have z up. Its colors are in files beside it, which are not read, and it does not
//! tell what it is measured in.

use std::array::from_fn;
use std::collections::HashMap;

use super::{BROKEN, Look, Model, PLAIN, Read, Shape, UNPAINTED, lines, three, unit, unmarked, upright};

/// A corner of a face, by the numbers of where it is and of which way it faces, from 0.
type Corner = (usize, Option<usize>);

/// How those begin that programs write which have z up, and leave it so.
const Z_UP: [&[u8]; 5] = [
    b"# OpenSCAD ",
    b"# FreeCAD ",
    b"# Created by FreeCAD ",
    b"# Object Export From Tinkercad ",
    // Cura.
    b"# URANIUM OBJ EXPORT ",
];

pub(super) fn read(mut bytes: Vec<u8>) -> Read<Model> {
    join(&mut bytes);
    let turned = Z_UP.iter().any(|head| bytes.starts_with(head));
    let turn = |place: [f64; 3]| if turned { upright(place) } else { place };
    let mut points = Vec::new();
    let mut normals = Vec::new();
    let mut shape = Shape::default();
    let mut known: HashMap<Corner, u32> = HashMap::new();
    for mut words in lines(&bytes) {
        match words.next() {
            Some(b"v") => points.push(turn(three(&mut words).ok_or(BROKEN)?)),
            Some(b"vn") => {
                // One of no numbers, as some programs write of a triangle that is none, tells nothing.
                let normal = three(&mut words).and_then(|normal| unit(turn(normal).map(|side| side as f32)));
                normals.push(normal.unwrap_or_default());
            }
            Some(b"f") => {
                let mut face = Vec::new();
                let mut numbers = Vec::new();
                for word in words.take_while(|word| !word.starts_with(b"#")) {
                    let corner = corner(word, points.len(), normals.len()).ok_or(BROKEN)?;
                    let point = points[corner.0];
                    face.push(point);
                    numbers.push(match known.get(&corner) {
                        Some(&number) => number,
                        None => {
                            let look = Look {
                                normal: corner.1.map_or(UNPAINTED.normal, |normal| normals[normal]),
                                ..UNPAINTED
                            };
                            let number = shape.corner(point, look)?;
                            known.insert(corner, number);
                            number
                        }
                    });
                }
                // One of two corners, or of one, has nothing between them.
                if face.len() < 3 {
                    continue;
                }
                for triangle in cut(&face) {
                    shape.triangle(triangle.map(|corner| numbers[corner]))?;
                }
            }
            _ => {}
        }
    }
    shape.paint(PLAIN);
    shape.finish(false, turned)
}

/// Makes a line that ends in a `\` one with the next, which it goes on in. One of names alone does not go on: that may be
/// the end of a path, or the half of a letter in Shift_JIS.
fn join(bytes: &mut [u8]) {
    let mut start = 0;
    let mut goes_on = false;
    while let Some(length) = bytes[start..].iter().position(|&byte| byte == b'\n') {
        let line = &mut bytes[start..=start + length];
        start += length + 1;
        let end = line.trim_ascii_end().len();
        let first = unmarked(line).trim_ascii_start().split(u8::is_ascii_whitespace).next();
        let of_numbers = goes_on || matches!(first, Some(b"v" | b"vn" | b"f"));
        goes_on = of_numbers && line[..end].ends_with(b"\\");
        if goes_on {
            line[end - 1..].fill(b' ');
        }
    }
}

/// `1`, `1/2`, `1/2/3` or `1//3`: where it is, where it is on a picture and which way it faces. Without that, or with a
/// number that none has, it is flat.
fn corner(word: &[u8], points: usize, normals: usize) -> Option<Corner> {
    let mut numbers = std::str::from_utf8(word).ok()?.split('/');
    let point = numbered(numbers.next()?, points)?;
    let normal = numbers.nth(1).and_then(|number| numbered(number, normals));
    Some((point, normal))
}

/// What a face calls `number`, of the `count` read so far: they count from 1, or back from the last with a minus.
fn numbered(number: &str, count: usize) -> Option<usize> {
    let at = match number.parse::<i64>().ok()? {
        0 => return None,
        number @ 1.. => number - 1,
        number => number + count as i64,
    };
    usize::try_from(at).ok().filter(|&at| at < count)
}

/// Whether a side goes back at `b` the way it came from `a`: then nothing is between. So it is of two in one place.
fn goes_back([a, b, c]: [[f64; 3]; 3]) -> bool {
    let way = |from: [f64; 3], to: [f64; 3]| -> [f64; 3] { from_fn(|axis| to[axis] - from[axis]) };
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|axis| a[axis] * b[axis]).sum::<f64>();
    let (there, back) = (way(a, b), way(b, c));
    let along = dot(there, back);
    // Their squares, multiplied, would be 0 for what is small enough.
    along <= 0. && dot(there, there).sqrt() * dot(back, back).sqrt() <= -along * (1. + 5e-13)
}

/// The triangles of a face, by the numbers of its corners. One of more than three corners may turn inward, as an L does:
/// a triangle is cut off at a corner that turns outward and has no other within it, until three are left.
fn cut(face: &[[f64; 3]]) -> Vec<[usize; 3]> {
    // Which way it faces: the longest side of that is the axis it is seen along.
    let mut normal = [0.; 3];
    for (a, b) in face.iter().zip(face.iter().cycle().skip(1)) {
        for (axis, side) in normal.iter_mut().enumerate() {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            *side += (a[u] - b[u]) * (a[v] + b[v]);
        }
    }
    let along = (1..3).fold(0, |most, axis| {
        if normal[axis].abs() > normal[most].abs() {
            axis
        } else {
            most
        }
    });
    let (u, v) = ((along + 1) % 3, (along + 2) % 3);
    let turn = |a: usize, b: usize, c: usize| {
        let [a, b, c] = [a, b, c].map(|corner| face[corner]);
        ((b[u] - a[u]) * (c[v] - a[v]) - (b[v] - a[v]) * (c[u] - a[u])) * normal[along].signum()
    };
    let wide = |axis: usize| {
        let (low, high) = face
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| {
                (low.min(corner[axis]), high.max(corner[axis]))
            });
        high - low
    };
    // How much a turn is that rounding alone may make of none: a file has six digits or so of a corner.
    let rounding = wide(u).max(wide(v)).powi(2) * 1e-7;
    let mut left: Vec<usize> = (0..face.len()).collect();
    // The corners at which it is not known yet whether the face goes back.
    let mut unsure = left.clone();
    let mut triangles = Vec::with_capacity(face.len().saturating_sub(2));
    while left.len() > 3 {
        let count = left.len();
        let about = |at: usize| [left[(at + count - 1) % count], left[at], left[(at + 1) % count]];
        if let Some(corner) = unsure.pop() {
            // They are left in the order of their numbers.
            let Ok(at) = left.binary_search(&corner) else {
                continue;
            };
            let [before, _, after] = about(at);
            if goes_back([before, corner, after].map(|corner| face[corner])) {
                unsure.extend([before, after]);
                left.remove(at);
            }
            continue;
        }
        let outward = |least: f64, side: f64| {
            (0..count).find(|&at| {
                let [a, b, c] = about(at);
                let within = |other: usize| {
                    [a, b, c].iter().all(|&corner| face[corner] != face[other])
                        && turn(a, b, other) >= side
                        && turn(b, c, other) >= side
                        && turn(c, a, other) >= side
                };
                turn(a, b, c) > least && !left.iter().any(|&other| within(other))
            })
        };
        // One on a side of the triangle is within it too: past it, the face turns inward. Where that leaves no corner,
        // those may be cut off that hardly turn. A face that crosses itself may have none of either: the one goes that
        // changes it the least.
        let turned = |at: usize| {
            let [a, b, c] = about(at);
            turn(a, b, c).abs()
        };
        let at = outward(rounding, -rounding)
            .or_else(|| outward(0., rounding))
            .or_else(|| (0..count).min_by(|&a, &b| turned(a).total_cmp(&turned(b))))
            .unwrap_or(0);
        let [before, corner, after] = about(at);
        triangles.push([before, corner, after]);
        unsure.extend([before, after]);
        left.remove(at);
    }
    triangles.extend(<[usize; 3]>::try_from(left).ok());
    triangles
}

// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An stl, in bytes or as text: triangles alone, each with its three corners. z is up, as in the programs of 3D printers,
//! and it tells neither a color nor what it is measured in.

use std::array::from_fn;
use std::collections::HashMap;

use super::{Model, PLAIN, Read, Shape, UNPAINTED, Why, lines, three, unmarked, upright};

/// Before the triangles of one in bytes: 80 bytes of anything, and how many they are.
const HEAD: usize = 84;
/// Which way it faces, its three corners, each as three numbers of four bytes, and two bytes more.
const TRIANGLE: usize = 50;

/// The corners met so far, by the bits of where they are: triangles side by side have theirs in common.
type Known = HashMap<[u32; 3], u32>;

pub(super) fn read(bytes: &[u8]) -> Read<Model> {
    let mut shape = Shape::default();
    let mut known = Known::new();
    let end = bytes.get(80..HEAD).and_then(|count| {
        let count = u32::from_le_bytes(count.try_into().ok()?) as usize;
        count.checked_mul(TRIANGLE)?.checked_add(HEAD)
    });
    let solid = unmarked(bytes)
        .trim_ascii_start()
        .get(..5)
        .is_some_and(|word| word.eq_ignore_ascii_case(b"solid"));
    match end.and_then(|end| bytes.get(HEAD..end)) {
        // One in bytes may begin with the word of a text too. A text is none of these: any four of its letters are a
        // number of more triangles than a file has room for.
        Some(triangles) => {
            for triangle in triangles.as_chunks::<TRIANGLE>().0 {
                let number = |at: usize| f32::from_le_bytes(from_fn(|byte| triangle[at + byte]));
                let corners = from_fn(|corner| from_fn(|axis| number(12 + corner * 12 + axis * 4)));
                add(corners, &mut shape, &mut known)?;
            }
        }
        None if solid => read_text(bytes, &mut shape, &mut known)?,
        None => return Err(Why::Broken),
    }
    shape.paint(PLAIN);
    shape.finish(false, true)
}

fn read_text(text: &[u8], shape: &mut Shape, known: &mut Known) -> Read<()> {
    let mut corners = Vec::new();
    let mut ended = false;
    for mut words in lines(text) {
        // A whole triangle may be on one line.
        while let Some(word) = words.next() {
            let is = |name: &[u8]| word.eq_ignore_ascii_case(name);
            if is(b"facet") {
                // `normal`, and which way it faces: its corners tell that too.
                words.nth(3);
            } else if is(b"outer") {
                // `loop`
                words.next();
            } else if is(b"vertex") {
                corners.push(three(&mut words).ok_or(Why::Broken)?.map(|at| at as f32));
            } else if is(b"endfacet") {
                let triangle: [[f32; 3]; 3] = corners.as_slice().try_into().map_err(|_| Why::Broken)?;
                add(triangle, shape, known)?;
                corners.clear();
            } else if is(b"solid") || is(b"endsolid") {
                // There may be more than one solid.
                ended = is(b"endsolid");
                // The rest is its name, which may be of any words, also of these. Where all is on one line, a triangle
                // is after it.
                let mut before = word;
                let begins = words.any(|word| {
                    let begins = before.eq_ignore_ascii_case(b"facet") && word.eq_ignore_ascii_case(b"normal");
                    before = word;
                    begins
                });
                if begins {
                    ended = false;
                    words.nth(2);
                }
            } else if !is(b"endloop") {
                // The rest is a remark, which may be of any words too.
                break;
            }
        }
    }
    // Without its end, the rest of it is missing.
    if ended && corners.is_empty() {
        Ok(())
    } else {
        Err(Why::Broken)
    }
}

fn add(corners: [[f32; 3]; 3], shape: &mut Shape, known: &mut Known) -> Read<()> {
    let mut triangle = [0; 3];
    for (number, corner) in triangle.iter_mut().zip(corners) {
        // -0 is 0.
        let point = upright(corner).map(|at| at + 0.);
        let bits = point.map(f32::to_bits);
        *number = match known.get(&bits) {
            Some(&number) => number,
            None => {
                let number = shape.corner(point.map(f64::from), UNPAINTED)?;
                known.insert(bits, number);
                number
            }
        };
    }
    shape.triangle(triangle)
}

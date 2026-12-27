// SPDX-License-Identifier: GPL-3.0-only

//! Fewer triangles for what is small in the picture: a point moves onto one of its neighbours where the surface changes the
//! least. Every point that is left is one that was there before, so its place in the picture, its weights and what moves it
//! with a face stay right.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use super::maths::{V3, cross, dot, long, sub, unit};
use crate::kit::{Part, Skin};

/// A line that can go, the cheapest first: what it costs, from where to where, and the turns of both ends when that was so.
type Offer = Reverse<(u64, u32, u32, u32, u32)>;

/// The sum of the squares of how far a place is from some planes, as ten numbers.
#[derive(Clone, Copy, Default)]
struct Planes([f64; 10]);

impl Planes {
    fn add(&mut self, normal: V3, on: V3, weight: f32) {
        let [a, b, c] = normal.map(f64::from);
        let d = -f64::from(dot(normal, on));
        let all = [
            a * a,
            a * b,
            a * c,
            a * d,
            b * b,
            b * c,
            b * d,
            c * c,
            c * d,
            d * d,
        ];
        for (sum, one) in self.0.iter_mut().zip(all) {
            *sum += one * f64::from(weight);
        }
    }

    fn join(&mut self, other: &Self) {
        for (sum, one) in self.0.iter_mut().zip(other.0) {
            *sum += one;
        }
    }

    fn far(&self, at: V3) -> f64 {
        let [x, y, z] = at.map(f64::from);
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, dd] = self.0;
        aa * x * x
            + bb * y * y
            + cc * z * z
            + dd
            + 2.0 * (ab * x * y + ac * x * z + bc * y * z + ad * x + bd * y + cd * z)
    }
}

/// The part with at most so many triangles, or as few as its edges and the edges in its picture allow, and which of its
/// points are left. `stays` says for the number of a point how much more it is worth than the others.
pub fn thin(part: &Part, most: usize, stays: impl Fn(usize) -> f32) -> (Part, Vec<u32>) {
    let count = part.at.len();
    let mut faces: Vec<Option<[u32; 3]>> = part.triangles.iter().copied().map(Some).collect();
    let mut left = faces.len();
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut planes = vec![Planes::default(); count];
    let mut lines: BTreeMap<[u32; 2], u32> = BTreeMap::new();
    for (number, face) in part.triangles.iter().enumerate() {
        let [a, b, c] = face.map(|n| part.at[n as usize]);
        let area = cross(sub(b, a), sub(c, a));
        for corner in 0..3 {
            let [from, to] = [face[corner], face[(corner + 1) % 3]];
            *lines.entry([from.min(to), from.max(to)]).or_default() += 1;
            of[face[corner] as usize].push(number);
            planes[face[corner] as usize].add(unit(area), a, long(area));
        }
    }
    // A point at an edge of the part, or where its picture is cut, stays where it is.
    let mut fixed = vec![false; count];
    for ([a, b], _) in lines.iter().filter(|(_, times)| **times != 2) {
        fixed[*a as usize] = true;
        fixed[*b as usize] = true;
    }
    let worth: Vec<f32> = (0..count).map(stays).collect();
    let mut turn = vec![0_u32; count];
    let mut heap: BinaryHeap<Offer> = BinaryHeap::new();
    let cost = |planes: &[Planes], from: u32, to: u32| {
        let [from, to] = [from as usize, to as usize];
        let far = planes[from].far(part.at[to]).max(0.0)
            + 1e-9 * f64::from(long(sub(part.at[from], part.at[to])));
        (far * f64::from(worth[from].max(1e-3))).to_bits()
    };
    let offer = |heap: &mut BinaryHeap<_>, planes: &[Planes], turn: &[u32], a: u32, b: u32| {
        for (from, to) in [(a, b), (b, a)] {
            if !fixed[from as usize] {
                let turns = (turn[from as usize], turn[to as usize]);
                heap.push(Reverse((
                    cost(planes, from, to),
                    from,
                    to,
                    turns.0,
                    turns.1,
                )));
            }
        }
    };
    for [a, b] in lines.keys() {
        offer(&mut heap, &planes, &turn, *a, *b);
    }
    while left > most {
        let Some(Reverse((_, from, to, was, had))) = heap.pop() else {
            break;
        };
        if turn[from as usize] != was || turn[to as usize] != had {
            continue;
        }
        let mine: Vec<usize> = of[from as usize]
            .iter()
            .copied()
            .filter(|n| faces[*n].is_some())
            .collect();
        if mine.is_empty() || !may(part, &faces, &of, &mine, from, to) {
            continue;
        }
        for number in mine {
            let Some(face) = &mut faces[number] else {
                continue;
            };
            if face.contains(&to) {
                faces[number] = None;
                left -= 1;
            } else {
                for corner in face.iter_mut().filter(|corner| **corner == from) {
                    *corner = to;
                }
                of[to as usize].push(number);
            }
        }
        let gone = planes[from as usize];
        planes[to as usize].join(&gone);
        of[from as usize].clear();
        turn[from as usize] = u32::MAX;
        turn[to as usize] += 1;
        of[to as usize].retain(|n| faces[*n].is_some());
        let mut beside: Vec<u32> = of[to as usize]
            .iter()
            .filter_map(|n| faces[*n])
            .flatten()
            .collect();
        beside.sort_unstable();
        beside.dedup();
        for other in beside.into_iter().filter(|other| *other != to) {
            offer(&mut heap, &planes, &turn, to, other);
        }
    }
    kept(part, &faces)
}

/// Whether a point may move onto its neighbour: no face turns over, and no more than two faces meet at a line.
fn may(
    part: &Part,
    faces: &[Option<[u32; 3]>],
    of: &[Vec<usize>],
    mine: &[usize],
    from: u32,
    to: u32,
) -> bool {
    let beside = |point: u32| {
        let all = of[point as usize]
            .iter()
            .filter_map(|n| faces[*n])
            .flatten();
        let mut all: Vec<u32> = all.filter(|other| *other != point).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let theirs = beside(to);
    let both = beside(from)
        .into_iter()
        .filter(|one| theirs.binary_search(one).is_ok())
        .count();
    if both != 2 {
        return false;
    }
    mine.iter()
        .filter_map(|n| faces[*n])
        .filter(|face| !face.contains(&to))
        .all(|face| {
            let looks = |face: [u32; 3]| {
                let [a, b, c] = face.map(|n| part.at[n as usize]);
                cross(sub(b, a), sub(c, a))
            };
            let (before, after) = (
                looks(face),
                looks(face.map(|n| if n == from { to } else { n })),
            );
            dot(unit(before), unit(after)) > 0.35 && long(after) > 1e-9
        })
}

/// The part with these faces alone and the points that they have.
fn kept(part: &Part, faces: &[Option<[u32; 3]>]) -> (Part, Vec<u32>) {
    let mut numbers: BTreeMap<u32, u32> = BTreeMap::new();
    for point in faces.iter().flatten().flatten() {
        numbers.insert(*point, 0);
    }
    for (number, (_, new)) in (0_u32..).zip(numbers.iter_mut()) {
        *new = number;
    }
    let from: Vec<u32> = numbers.keys().copied().collect();
    let mut other = Part::new(part.surface);
    let all = || from.iter().map(|n| *n as usize);
    other.at = all().map(|n| part.at[n]).collect();
    other.normals = all().map(|n| part.normals[n]).collect();
    other.uv = all().map(|n| part.uv[n]).collect();
    if !part.tint.is_empty() {
        other.tint = all().map(|n| part.tint[n]).collect();
    }
    other.skin = part.skin.as_ref().map(|skin| Skin {
        bones: skin.bones.clone(),
        weights: all().map(|n| skin.weights[n]).collect(),
    });
    other.triangles = faces
        .iter()
        .flatten()
        .map(|face| face.map(|n| numbers[&n]))
        .collect();
    (other, from)
}

/// The part without these triangles, and which of its points are left.
pub fn without(part: &Part, gone: impl Fn([u32; 3]) -> bool) -> (Part, Vec<u32>) {
    let faces: Vec<Option<[u32; 3]>> = part
        .triangles
        .iter()
        .map(|face| (!gone(*face)).then_some(*face))
        .collect();
    kept(part, &faces)
}

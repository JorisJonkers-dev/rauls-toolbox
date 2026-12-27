// SPDX-License-Identifier: GPL-3.0-only

//! The human model: points, the faces between them in groups that have a name, and targets, which say how far points move.
//! In metres, with the axes of the town: up is Y, the person looks along -Z, and the left hand is at -X.

use std::collections::BTreeMap;

use super::maths::{V3, add, cross, plus, sub, times};

/// The files have tenths of a metre, and the person there looks along +Z.
const METRES: f32 = 0.1;

/// A corner of a face: the number of its point, and that of its place in the picture.
pub type Corner = [u32; 2];

/// A model with the ways in which it can change.
#[derive(Debug, Clone, Default)]
pub struct Source {
    /// Its points.
    pub at: Vec<V3>,
    /// The places in the picture, to the right and down.
    pub uv: Vec<[f32; 2]>,
    /// The faces with four corners each, by the name of their group.
    pub groups: BTreeMap<String, Vec<[Corner; 4]>>,
    /// How far points move, by the name of the target.
    pub targets: BTreeMap<String, Target>,
    /// Whether code made it up, because the real one is not there.
    pub stands_in: bool,
}

/// How far some points move.
pub type Target = Vec<(u32, V3)>;

/// The points of a model that has a shape.
pub type Points = Vec<V3>;

fn town([x, y, z]: V3) -> V3 {
    [-x * METRES, y * METRES, -z * METRES]
}

fn numbers<const N: usize>(words: &mut std::str::SplitWhitespace<'_>) -> Option<[f32; N]> {
    let mut all = [0.0; N];
    for one in &mut all {
        *one = words
            .next()?
            .parse()
            .ok()
            .filter(|number: &f32| number.is_finite())?;
    }
    Some(all)
}

impl Source {
    /// Reads the points and the faces of an OBJ file, and nothing else of it.
    ///
    /// # Errors
    /// Says which line is not as expected.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut all = Self::default();
        let mut group = String::new();
        for (number, line) in text.lines().enumerate() {
            let mut words = line.split_whitespace();
            let sound = match words.next() {
                Some("v") => numbers(&mut words).map(|at| all.at.push(town(at))),
                Some("vt") => numbers(&mut words).map(|[right, up]| all.uv.push([right, 1.0 - up])),
                Some("g") => {
                    words.next().unwrap_or_default().clone_into(&mut group);
                    Some(())
                }
                Some("f") => {
                    let corners: Option<Vec<Corner>> = words.map(corner).collect();
                    let four = corners.and_then(|corners| corners.try_into().ok());
                    four.map(|four| all.groups.entry(group.clone()).or_default().push(four))
                }
                _ => Some(()),
            };
            sound.ok_or(format!("line {}: {line}", number + 1))?;
        }
        let [points, places] = [all.at.len(), all.uv.len()];
        let mut corners = all.groups.values().flatten().flatten();
        if !corners.all(|[at, uv]| (*at as usize) < points && (*uv as usize) < places) {
            return Err("a corner that is not there".to_owned());
        }
        Ok(all)
    }

    /// Adds a target: lines with the number of a point and how far it moves.
    ///
    /// # Errors
    /// Says which line is not as expected.
    pub fn add_target(&mut self, name: &str, text: &str) -> Result<(), String> {
        let mut target = Target::new();
        for (number, line) in text.lines().enumerate() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let mut words = line.split_whitespace();
            let point = words.next().and_then(|word| word.parse::<u32>().ok());
            let point = point.filter(|point| (*point as usize) < self.at.len());
            let one = point.zip(numbers(&mut words));
            let (point, by) = one.ok_or(format!("{name}, line {}: {line}", number + 1))?;
            target.push((point, town(by)));
        }
        self.targets.insert(name.to_owned(), target);
        Ok(())
    }

    /// The faces of a group. A name that is not there has none.
    pub fn group(&self, name: &str) -> &[[Corner; 4]] {
        self.groups.get(name).map_or(&[], Vec::as_slice)
    }

    /// Moves points as far as a target says, so many times.
    pub fn shape(&self, points: &mut Points, target: &str, much: f32) {
        for (point, by) in self.targets.get(target).into_iter().flatten() {
            let point = &mut points[*point as usize];
            *point = plus(*point, *by, much);
        }
    }

    /// The numbers of the points of a group, each once.
    pub fn points_of(&self, name: &str) -> Vec<u32> {
        let corners = self.group(name).iter().flatten();
        let mut all: Vec<u32> = corners.map(|[point, _]| *point).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// The middle of the points of a group.
    pub fn middle(&self, points: &Points, name: &str) -> V3 {
        let all = self.points_of(name);
        let sum = all
            .iter()
            .fold([0.0; 3], |sum, point| add(sum, points[*point as usize]));
        #[allow(clippy::cast_precision_loss, reason = "a group has few points")]
        let share = 1.0 / all.len().max(1) as f32;
        times(sum, share)
    }
}

/// `point/place` or `point/place/normal`, counted from 1.
fn corner(word: &str) -> Option<Corner> {
    let mut numbers = word.split('/');
    let mut next = || numbers.next()?.parse::<u32>().ok()?.checked_sub(1);
    Some([next()?, next()?])
}

/// The direction in which each point of these faces looks, not yet one long, by how large the faces around it are.
pub fn normals<'a>(points: &[V3], faces: impl IntoIterator<Item = &'a [Corner; 4]>) -> Vec<V3> {
    let mut all = vec![[0.0; 3]; points.len()];
    for face in faces {
        let [a, b, c, d] = face.map(|[point, _]| points[point as usize]);
        // The product of the two lines across a face is twice its area.
        let faces = cross(sub(c, a), sub(d, b));
        for [point, _] in face {
            all[*point as usize] = add(all[*point as usize], faces);
        }
    }
    all
}

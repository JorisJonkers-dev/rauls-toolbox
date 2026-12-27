// SPDX-License-Identifier: GPL-3.0-only

//! The numbers of a face: what each of the 50 shapes that are the same on both sides moves, and each of the 30 that are not.
//! A shape is a mix of targets of the model. A number of 1 is as far as a target goes; people have less than that.

use super::body::{Human, Who, freedom, shape};
use super::maths::{V3, add, sub, times};
use super::mesh::{Points, Source};
use crate::kit::Face;

/// A shape with the two targets at its ends: what a number above 0 does, and what one below 0 does. `%` stands for the
/// letter of the left and of the right side.
type Ends = (&'static str, &'static str, &'static str);

/// The shapes that are the same on both sides. The first four and the age are made of whole people: see [`whole`].
pub const SHAPES: [Ends; Face::SHAPES] = [
    ("africa", "", ""),
    ("asia", "", ""),
    ("weight", "", ""),
    ("other sex", "", ""),
    (
        "bones of the cheeks",
        "cheek/%-cheek-bones-incr",
        "cheek/%-cheek-bones-decr",
    ),
    (
        "cheeks",
        "cheek/%-cheek-volume-incr",
        "cheek/%-cheek-volume-decr",
    ),
    ("jaw bones", "chin/chin-bones-incr", "chin/chin-bones-decr"),
    (
        "cleft of the chin",
        "chin/chin-cleft-incr",
        "chin/chin-cleft-decr",
    ),
    (
        "height of the chin",
        "chin/chin-height-incr",
        "chin/chin-height-decr",
    ),
    (
        "corners of the jaw",
        "chin/chin-jaw-drop-incr",
        "chin/chin-jaw-drop-decr",
    ),
    (
        "lower jaw",
        "chin/chin-prognathism-incr",
        "chin/chin-prognathism-decr",
    ),
    (
        "chin",
        "chin/chin-prominent-incr",
        "chin/chin-prominent-decr",
    ),
    (
        "width of the chin",
        "chin/chin-width-incr",
        "chin/chin-width-decr",
    ),
    ("ears", "ears/%-ear-scale-incr", "ears/%-ear-scale-decr"),
    (
        "ears that stand off",
        "ears/%-ear-wing-incr",
        "ears/%-ear-wing-decr",
    ),
    (
        "lobes of the ears",
        "ears/%-ear-lobe-incr",
        "ears/%-ear-lobe-decr",
    ),
    (
        "brows that rise",
        "eyebrows/eyebrows-angle-up",
        "eyebrows/eyebrows-angle-down",
    ),
    (
        "height of the brows",
        "eyebrows/eyebrows-trans-up",
        "eyebrows/eyebrows-trans-down",
    ),
    (
        "bone of the brows",
        "eyebrows/eyebrows-trans-forward",
        "eyebrows/eyebrows-trans-backward",
    ),
    (
        "bags under the eyes",
        "eyes/%-eye-bag-incr",
        "eyes/%-eye-bag-decr",
    ),
    (
        "inner corners of the eyes",
        "eyes/%-eye-corner1-up",
        "eyes/%-eye-corner1-down",
    ),
    (
        "outer corners of the eyes",
        "eyes/%-eye-corner2-up",
        "eyes/%-eye-corner2-down",
    ),
    (
        "fold at the nose",
        "eyes/%-eye-epicanthus-in",
        "eyes/%-eye-epicanthus-out",
    ),
    (
        "heavy lids",
        "eyes/%-eye-eyefold-convex",
        "eyes/%-eye-eyefold-concave",
    ),
    (
        "open eyes",
        "eyes/%-eye-height2-incr",
        "eyes/%-eye-height2-decr",
    ),
    (
        "size of the eyes",
        "eyes/%-eye-scale-incr",
        "eyes/%-eye-scale-decr",
    ),
    (
        "eyes far apart",
        "eyes/%-eye-trans-out",
        "eyes/%-eye-trans-in",
    ),
    (
        "round forehead",
        "forehead/forehead-nubian-incr",
        "forehead/forehead-nubian-decr",
    ),
    (
        "height of the forehead",
        "forehead/forehead-scale-vert-incr",
        "forehead/forehead-scale-vert-decr",
    ),
    (
        "temples",
        "forehead/forehead-temple-incr",
        "forehead/forehead-temple-decr",
    ),
    (
        "fat of the face",
        "head/head-fat-incr",
        "head/head-fat-decr",
    ),
    (
        "width of the head",
        "head/head-scale-horiz-incr",
        "head/head-scale-horiz-decr",
    ),
    (
        "height of the head",
        "head/head-scale-vert-incr",
        "head/head-scale-vert-decr",
    ),
    (
        "depth of the head",
        "head/head-scale-depth-incr",
        "head/head-scale-depth-decr",
    ),
    ("age", "", ""),
    (
        "corners of the mouth",
        "mouth/mouth-angles-up",
        "mouth/mouth-angles-down",
    ),
    (
        "upper lip",
        "mouth/mouth-upperlip-volume-incr",
        "mouth/mouth-upperlip-volume-decr",
    ),
    (
        "lower lip",
        "mouth/mouth-lowerlip-volume-incr",
        "mouth/mouth-lowerlip-volume-decr",
    ),
    (
        "width of the mouth",
        "mouth/mouth-scale-horiz-incr",
        "mouth/mouth-scale-horiz-decr",
    ),
    (
        "lines beside the mouth",
        "mouth/mouth-laugh-lines-in",
        "mouth/mouth-laugh-lines-out",
    ),
    (
        "height of the mouth",
        "mouth/mouth-trans-up",
        "mouth/mouth-trans-down",
    ),
    (
        "double chin",
        "neck/neck-double-incr",
        "neck/neck-double-decr",
    ),
    (
        "bent nose",
        "nose/nose-curve-convex",
        "nose/nose-curve-concave",
    ),
    (
        "hump of the nose",
        "nose/nose-hump-incr",
        "nose/nose-hump-decr",
    ),
    (
        "tip of the nose",
        "nose/nose-point-up",
        "nose/nose-point-down",
    ),
    (
        "wings of the nose",
        "nose/nose-flaring-incr",
        "nose/nose-flaring-decr",
    ),
    (
        "depth of the nose",
        "nose/nose-scale-depth-incr",
        "nose/nose-scale-depth-decr",
    ),
    (
        "width of the nose",
        "nose/nose-scale-horiz-incr",
        "nose/nose-scale-horiz-decr",
    ),
    (
        "length of the nose",
        "nose/nose-scale-vert-incr",
        "nose/nose-scale-vert-decr",
    ),
    (
        "bridge of the nose",
        "nose/nose-width1-incr",
        "nose/nose-width1-decr",
    ),
];

/// The shapes that differ between the sides: a target of the left side against that of the right one.
pub const UNEVEN: [&str; Face::UNEVEN] = [
    "asym/asym-brown-1-%",
    "asym/asym-brown-2-%",
    "asym/asym-cheek-1-%",
    "asym/asym-cheek-2-%",
    "asym/asym-ear-1-%",
    "asym/asym-ear-2-%",
    "asym/asym-ear-3-%",
    "asym/asym-ear-4-%",
    "asym/asym-eye-1-%",
    "asym/asym-eye-2-%",
    "asym/asym-eye-3-%",
    "asym/asym-eye-4-%",
    "asym/asym-eye-5-%",
    "asym/asym-eye-6-%",
    "asym/asym-eye-7-%",
    "asym/asym-eye-8-%",
    "asym/asym-jaw-1-%",
    "asym/asym-jaw-2-%",
    "asym/asym-jaw-3-%",
    "asym/asym-mouth-1-%",
    "asym/asym-mouth-2-%",
    "asym/asym-nose-1-%",
    "asym/asym-nose-2-%",
    "asym/asym-nose-3-%",
    "asym/asym-nose-4-%",
    "asym/asym-temple-1-%",
    "asym/asym-temple-2-%",
    "asym/asym-top-1-%",
    "asym/asym-top-2-%",
    "eyes/%-eye-height2-incr",
];

/// The number of a shape by its name.
///
/// # Panics
/// When there is no shape with this name.
pub fn number(name: &str) -> usize {
    let found = SHAPES.iter().position(|(shape, ..)| *shape == name);
    found.unwrap_or_else(|| panic!("no shape is called {name}"))
}

/// How far every point of the model goes for each shape, for a head of this sex and age.
pub struct Ways {
    /// Of [`SHAPES`].
    pub even: Vec<Points>,
    /// Of [`UNEVEN`].
    pub uneven: Vec<Points>,
}

impl Ways {
    /// Works them out for the head of somebody at ease.
    pub fn new(source: &Source, human: &Human) -> Self {
        let free: Vec<f32> = human
            .at
            .iter()
            .map(|point| freedom(&human.joints, *point))
            .collect();
        let still = |mut way: Points| {
            for (by, free) in way.iter_mut().zip(&free) {
                *by = times(*by, *free);
            }
            way
        };
        let both = |target: &str, way: &mut Points, much: f32| {
            if target.contains('%') {
                for side in ["l", "r"] {
                    source.shape(way, &target.replace('%', side), much);
                }
            } else {
                source.shape(way, target, much);
            }
        };
        let none = vec![[0.0; 3]; source.at.len()];
        let even = SHAPES.iter().map(|(name, more, less)| {
            let way = if more.is_empty() {
                whole(source, human, name)
            } else {
                let mut way = none.clone();
                both(more, &mut way, 0.5);
                both(less, &mut way, -0.5);
                way
            };
            still(way)
        });
        let uneven = UNEVEN.iter().map(|target| {
            let mut way = none.clone();
            source.shape(&mut way, &target.replace('%', "l"), 0.5);
            source.shape(&mut way, &target.replace('%', "r"), -0.5);
            still(way)
        });
        Self {
            even: even.collect(),
            uneven: uneven.collect(),
        }
    }
}

/// The difference between two whole people, with their necks at one place.
fn whole(source: &Source, human: &Human, name: &str) -> Points {
    let who = human.who;
    let (from, to) = match name {
        "weight" => (Who { weight: 0.0, ..who }, Who { weight: 1.0, ..who }),
        "age" => (Who { old: 0.0, ..who }, Who { old: 1.0, ..who }),
        "other sex" => (
            who,
            Who {
                female: !who.female,
                ..who
            },
        ),
        _ => (who, who),
    };
    let (from, mut to) = (shape(source, from), shape(source, to));
    let sex = if who.female { "female" } else { "male" };
    let place = match name {
        "africa" => "african",
        "asia" => "asian",
        _ => "",
    };
    if !place.is_empty() {
        for (age, much) in [("young", 1.0 - who.old), ("old", who.old)] {
            let target = |place: &str| format!("macrodetails/{place}-{sex}-{age}");
            source.shape(&mut to, &target(place), much);
            source.shape(&mut to, &target("caucasian"), -much);
        }
    }
    let way: Points = to
        .iter()
        .zip(&from)
        .map(|(to, from)| sub(*to, *from))
        .collect();
    // A whole person is taller, too. The neck stays where it is.
    let moved = middle_at_the_cut(human, &way);
    way.into_iter().map(|by| sub(by, moved)).collect()
}

/// The mean of a way over the skin at the cut of the neck.
fn middle_at_the_cut(human: &Human, way: &Points) -> V3 {
    let near = human.at.iter().zip(way).filter(|(point, _)| {
        super::body::above_the_cut(&human.joints, **point).abs() < 0.02
            && super::maths::long(sub(**point, human.joints[4])) < 0.12
    });
    let (sum, count) = near.fold(([0.0; 3], 0.0), |(sum, count), (_, by)| {
        (add(sum, *by), count + 1.0)
    });
    times(sum, 1.0 / f32::max(count, 1.0))
}

/// Puts the head of one person on the neck of another one: the points of `head` where `onto` has its cut, and their own
/// shape from the chin on.
pub fn head_on(head: &mut Human, onto: &Human) {
    let way: Points = onto
        .at
        .iter()
        .zip(&head.at)
        .map(|(to, from)| sub(*to, *from))
        .collect();
    let moved = middle_at_the_cut(onto, &way);
    for (point, to) in head.at.iter_mut().zip(&onto.at) {
        let own = add(*point, moved);
        let free = freedom(&onto.joints, own);
        *point = [0, 1, 2].map(|n| super::maths::mix(to[n], own[n], free));
    }
    head.joints = onto.joints;
}

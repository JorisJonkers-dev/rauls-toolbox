// SPDX-License-Identifier: GPL-3.0-only

//! Bodies: the shape for a sex, an age and a weight, at ease, with its bones, and the pieces into which it is cut. A head
//! goes down to the pit of the neck and a hand up to the wrist. Both sides of a cut have the same points and normals, so
//! nobody sees it.

use std::collections::BTreeMap;

use super::bones::{self, ARMS, BONES, CHEST, Four, HEAD, NECK};
use super::maths::{V3, dot, long, mix, plus, smooth, sub, unit};
use super::mesh::{Corner, Points, Source, normals};
use crate::kit::{Material, Part, Skin, State, Surface};

/// Who a body is made for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Who {
    /// A woman.
    pub female: bool,
    /// From 0, grown, to 1, old.
    pub old: f32,
    /// From 0, thin, to 1, heavy. The middle is a half.
    pub weight: f32,
}

/// The parts into which a body is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cut {
    /// All but the next three.
    Body,
    /// With the neck.
    Head,
    /// Of the left side.
    LeftHand,
    /// Of the right side.
    RightHand,
}

/// A human with a shape, at ease.
#[derive(Debug, Clone)]
pub struct Human {
    /// Who it is.
    pub who: Who,
    /// Its points. Those of the eyes, the teeth and the lashes are among them.
    pub at: Points,
    /// Where each looks, one long.
    pub normals: Vec<V3>,
    /// What moves each.
    pub weights: Vec<Four>,
    /// Where the bones begin.
    pub joints: [V3; BONES],
    /// The faces of the skin by the part that they belong to.
    pub cuts: BTreeMap<Cut, Vec<[Corner; 4]>>,
}

/// Which groups of the model are in the head besides the skin.
pub const INNER: [&str; 9] = [
    "helper-l-eye",
    "helper-r-eye",
    "helper-upper-teeth",
    "helper-lower-teeth",
    "helper-tongue",
    "helper-l-eyelashes-1",
    "helper-l-eyelashes-2",
    "helper-r-eyelashes-1",
    "helper-r-eyelashes-2",
];

/// The shape of a person as the model stands: arms away from the body.
pub fn shape(source: &Source, who: Who) -> Points {
    let mut points = source.at.clone();
    let sex = if who.female { "female" } else { "male" };
    for (age, much) in [("young", 1.0 - who.old), ("old", who.old)] {
        if much <= 0.0 {
            continue;
        }
        source.shape(
            &mut points,
            &format!("macrodetails/caucasian-{sex}-{age}"),
            much,
        );
        // The ends of the scale are people who can hardly walk, so nobody goes all the way.
        let away = (who.weight - 0.5) * 2.0;
        let end = if away < 0.0 { "min" } else { "max" };
        let far = away.abs() * if away < 0.0 { 0.75 } else { 0.55 };
        for (weight, share) in [("average", 1.0 - far), (end, far)] {
            let name = format!("macrodetails/universal-{sex}-{age}-averagemuscle-{weight}weight");
            source.shape(&mut points, &name, much * share);
        }
    }
    // The lips of the model are full. Here most people have thin and dry ones; a shape of the face makes them full again.
    source.shape(&mut points, "mouth/mouth-upperlip-volume-decr", 0.45);
    source.shape(&mut points, "mouth/mouth-lowerlip-volume-decr", 0.60);
    // The eyes of the model are wide open. The lid of somebody at ease covers the top of the iris.
    for side in ["l", "r"] {
        source.shape(&mut points, &format!("eyes/{side}-eye-height2-decr"), 0.75);
    }
    points
}

/// The lines between neighbours of these faces, each once.
pub fn lines<'a>(faces: impl IntoIterator<Item = &'a [Corner; 4]>) -> Vec<[u32; 2]> {
    let mut lines: Vec<[u32; 2]> = Vec::new();
    for face in faces {
        for side in 0..4 {
            let [a, b] = [face[side][0], face[(side + 1) % 4][0]];
            lines.push([a.min(b), a.max(b)]);
        }
    }
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// The neighbours of each of so many points.
pub fn neighbours(points: usize, lines: &[[u32; 2]]) -> Vec<Vec<u32>> {
    let mut around = vec![Vec::new(); points];
    for [a, b] in lines {
        around[*a as usize].push(*b);
        around[*b as usize].push(*a);
    }
    around
}

/// How high a point is above the cut through the neck, in metres.
pub fn above_the_cut(joints: &[V3; BONES], point: V3) -> f32 {
    // The cut goes down to the front, which is -Z: from the nape to the pit of the neck.
    dot(sub(point, joints[NECK]), unit([0.0, 1.0, -0.62])) + 0.012
}

impl Human {
    /// Gives a body its shape, brings it to ease, and cuts it.
    pub fn new(source: &Source, who: Who) -> Self {
        let mut at = shape(source, who);
        let skin = source.group("body");
        let lines = lines(skin);
        let moved = source.points_of("body");
        let mut weights = bones::weights(source, &at, &moved, &lines);
        let mut joints = bones::joints(source, &at);
        // What is in the head goes with it.
        let head = u8::try_from(HEAD).unwrap_or(0);
        for point in INNER.iter().flat_map(|name| source.points_of(name)) {
            weights[point as usize] = [(head, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)];
        }
        let places = bones::places(&joints, &bones::at_ease(&joints), [0.0; 3]);
        for (point, four) in at.iter_mut().zip(&weights) {
            *point = bones::moved(&places, four, *point);
        }
        joints = std::array::from_fn(|bone| places[bone].point(joints[bone]));
        // The feet stand a little higher now that they are nearer to each other.
        let sole = moved.iter().map(|point| at[*point as usize][1]);
        let sole = sole.fold(f32::MAX, f32::min);
        for point in at.iter_mut().chain(&mut joints[1..]) {
            point[1] -= sole;
        }
        joints[0] = [0.0; 3];
        relax_armpits(&mut at, &weights, &moved, &lines);
        let normals = normals(&at, skin).into_iter().map(unit).collect();
        let cuts = cut(&at, &weights, &joints, skin);
        Self {
            who,
            at,
            normals,
            weights,
            joints,
            cuts,
        }
    }

    /// The same person with another weight, on the same bones: every face, every cut and every joint stays, so clothes for
    /// one weight fit the others when their points move as those of the skin do.
    pub fn with_weight(&self, source: &Source, weight: f32) -> Self {
        let mut other = Self::new(source, Who { weight, ..self.who });
        let skin = source.group("body");
        for (point, at) in other.at.iter_mut().enumerate() {
            // The joints of a heavier body lie elsewhere. What hangs on a joint goes along to that of this body.
            let moved = other.weights[point]
                .iter()
                .fold([0.0; 3], |sum, (bone, much)| {
                    let bone = usize::from(*bone);
                    plus(sum, sub(self.joints[bone], other.joints[bone]), *much)
                });
            let own = plus(*at, moved, 1.0);
            // At the neck and the wrists all weights meet.
            let neck = smooth(0.045, 0.012, above_the_cut(&self.joints, own).abs());
            let wrist = ARMS.map(|arm| {
                let way = unit(sub(self.joints[arm + 3], self.joints[arm + 2]));
                let from = sub(own, self.joints[arm + 3]);
                let far = if long(from) < 0.12 {
                    dot(from, way).abs()
                } else {
                    1.0
                };
                smooth(0.05, 0.012, far)
            });
            let near = if long(sub(own, self.joints[NECK])) < 0.16 {
                neck
            } else {
                0.0
            };
            let same = near.max(wrist[0]).max(wrist[1]);
            *at = [0, 1, 2].map(|n| mix(own[n], self.at[point][n], same));
        }
        other.normals = normals(&other.at, skin).into_iter().map(unit).collect();
        other.weights.clone_from(&self.weights);
        other.joints = self.joints;
        other.cuts.clone_from(&self.cuts);
        other
    }

    /// A part of some faces, and the number in the model of each of its points. `picture` moves the places in the picture
    /// of the model to those of the sheet of this part.
    pub fn faces(
        &self,
        source: &Source,
        faces: &[[Corner; 4]],
        picture: impl Fn([f32; 2]) -> [f32; 2],
    ) -> (Part, Vec<u32>) {
        let mut part = Part::new(Surface::new(Material::Leather, State::Kept).colour(SKIN));
        let mut from = Vec::new();
        let mut numbers: BTreeMap<Corner, u32> = BTreeMap::new();
        let mut four = Vec::new();
        for face in faces {
            let corners = face.map(|corner| {
                *numbers.entry(corner).or_insert_with(|| {
                    let point = corner[0] as usize;
                    part.at.push(self.at[point]);
                    part.normals.push(self.normals[point]);
                    part.uv.push(picture(source.uv[corner[1] as usize]));
                    four.push(self.weights[point]);
                    from.push(corner[0]);
                    u32::try_from(part.at.len() - 1).unwrap_or(0)
                })
            });
            let [a, b, c, d] = corners;
            part.triangles.extend([[a, b, c], [a, c, d]]);
        }
        part.skin = Some(Skin {
            bones: bones::names(),
            weights: four,
        });
        (part, from)
    }
}

/// The colour of skin where no sheet is at hand.
pub const SKIN: [u8; 3] = [186, 141, 114];

/// Under an arm that came down the skin lies in folds. The points there move towards the middle of their neighbours.
fn relax_armpits(at: &mut Points, weights: &[Four], moved: &[u32], lines: &[[u32; 2]]) {
    let around = neighbours(at.len(), lines);
    // How much a point is between an arm and the rest: 1 where both have a half of it.
    let between = |point: u32| {
        let of = |test: &dyn Fn(usize) -> bool| -> f32 {
            let four = weights[point as usize].iter();
            four.filter(|(bone, _)| test(usize::from(*bone)))
                .map(|(_, weight)| weight)
                .sum()
        };
        let arm = of(&|bone| ARMS.iter().any(|arm| bone == arm + 1));
        (arm * of(&|bone| bone <= CHEST) * 4.0).min(1.0)
    };
    let soft: Vec<(usize, f32)> = moved
        .iter()
        .map(|point| (*point as usize, between(*point)))
        .filter(|(point, much)| *much > 0.02 && !around[*point].is_empty())
        .collect();
    for _ in 0..8 {
        let before = at.clone();
        for (point, much) in &soft {
            let near = &around[*point];
            let sum = near.iter().fold([0.0; 3], |sum, other| {
                plus(sum, before[*other as usize], 1.0)
            });
            #[allow(clippy::cast_precision_loss, reason = "a point has few neighbours")]
            let middle = sum.map(|n| n / near.len() as f32);
            at[*point] = [0, 1, 2].map(|n| mix(before[*point][n], middle[n], much * 0.5));
        }
    }
}

fn cut(
    at: &Points,
    weights: &[Four],
    joints: &[V3; BONES],
    faces: &[[Corner; 4]],
) -> BTreeMap<Cut, Vec<[Corner; 4]>> {
    let mut cuts: BTreeMap<Cut, Vec<[Corner; 4]>> = BTreeMap::new();
    let beyond = |arm: usize, point: u32| {
        // A hand hangs beside a thigh, which is no part of it.
        let own = weights[point as usize]
            .iter()
            .filter(|(bone, _)| (arm + 2..arm + 19).contains(&usize::from(*bone)));
        if own.map(|(_, weight)| weight).sum::<f32>() < 0.5 {
            return false;
        }
        let point = at[point as usize];
        let wrist = joints[arm + 3];
        let way = unit(sub(wrist, joints[arm + 2]));
        dot(sub(point, wrist), way) > -0.012 && long(sub(point, wrist)) < 0.25
    };
    for face in faces {
        let all = |test: &dyn Fn(u32) -> bool| face.iter().all(|[point, _]| test(*point));
        let cut = if all(&|point| above_the_cut(joints, at[point as usize]) > 0.0) {
            Cut::Head
        } else if all(&|point| beyond(ARMS[0], point)) {
            Cut::LeftHand
        } else if all(&|point| beyond(ARMS[1], point)) {
            Cut::RightHand
        } else {
            Cut::Body
        };
        // A face is split along its shorter way, from its first corner to its third one, so that a bent one stays round.
        let far = |a: usize, b: usize| long(sub(at[face[a][0] as usize], at[face[b][0] as usize]));
        let [a, b, c, d] = *face;
        let face = if far(0, 2) <= far(1, 3) {
            [a, b, c, d]
        } else {
            [b, c, d, a]
        };
        cuts.entry(cut).or_default().push(face);
    }
    cuts
}

/// How free a point of the neck is: 0 at the cut, where every body meets every head, and 1 from the chin on.
pub fn freedom(joints: &[V3; BONES], point: V3) -> f32 {
    smooth(0.012, 0.075, above_the_cut(joints, point))
}

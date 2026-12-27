// SPDX-License-Identifier: GPL-3.0-only

//! The bones of a person, and what each of them moves. The names are our own; where they are comes from the marks for the
//! joints that the model has. The weights are worked out here: each point begins with the nearest bone, and then the weights
//! flow over the skin until a bend is round.

use super::maths::{Place, Quat, V3, add, dot, long, plus, smooth, sub, unit};
use super::mesh::{Points, Source};
use crate::kit::Bone;

/// A bone: its name, the one that it hangs on, the mark at its joint, and the mark at its end.
struct Made {
    name: &'static str,
    on: usize,
    joint: &'static str,
    end: &'static str,
    /// How thick what it moves is.
    thick: f32,
}

const fn made(
    name: &'static str,
    on: usize,
    joint: &'static str,
    end: &'static str,
    thick: f32,
) -> Made {
    Made {
        name,
        on,
        joint,
        end,
        thick,
    }
}

/// How many bones there are.
pub const BONES: usize = 52;
pub const HIP: usize = 1;
pub const SPINE: usize = 2;
pub const CHEST: usize = 3;
pub const NECK: usize = 4;
pub const HEAD: usize = 5;
/// The first bone of the left arm and of the right one: shoulder, arm, elbow, hand, and then five fingers of three bones.
pub const ARMS: [usize; 2] = [6, 25];
/// The first bone of the left leg and of the right one: leg, knee, foot, toes.
pub const LEGS: [usize; 2] = [44, 48];

macro_rules! limb {
    ($side:literal, $s:literal, $arm:expr) => {
        [
            made(concat!($side, " Shoulder"), CHEST, concat!("joint-", $s, "-clavicle"), concat!("joint-", $s, "-shoulder"), 0.055),
            made(concat!($side, " Arm"), $arm, concat!("joint-", $s, "-shoulder"), concat!("joint-", $s, "-elbow"), 0.052),
            made(concat!($side, " Elbow"), $arm + 1, concat!("joint-", $s, "-elbow"), concat!("joint-", $s, "-hand"), 0.04),
            made(concat!($side, " Hand"), $arm + 2, concat!("joint-", $s, "-hand"), concat!("joint-", $s, "-finger-3-1"), 0.036),
            limb!(finger $side, $s, "Thumb", "1", $arm + 3, 1),
            limb!(finger $side, $s, "Thumb", "1", $arm + 4, 2),
            limb!(finger $side, $s, "Thumb", "1", $arm + 5, 3),
            limb!(finger $side, $s, "Index", "2", $arm + 3, 1),
            limb!(finger $side, $s, "Index", "2", $arm + 7, 2),
            limb!(finger $side, $s, "Index", "2", $arm + 8, 3),
            limb!(finger $side, $s, "Middle", "3", $arm + 3, 1),
            limb!(finger $side, $s, "Middle", "3", $arm + 10, 2),
            limb!(finger $side, $s, "Middle", "3", $arm + 11, 3),
            limb!(finger $side, $s, "Ring", "4", $arm + 3, 1),
            limb!(finger $side, $s, "Ring", "4", $arm + 13, 2),
            limb!(finger $side, $s, "Ring", "4", $arm + 14, 3),
            limb!(finger $side, $s, "Little", "5", $arm + 3, 1),
            limb!(finger $side, $s, "Little", "5", $arm + 16, 2),
            limb!(finger $side, $s, "Little", "5", $arm + 17, 3),
        ]
    };
    (finger $side:literal, $s:literal, $name:literal, $n:literal, $on:expr, 1) => {
        made(concat!($side, " Hand ", $name, " 1"), $on, concat!("joint-", $s, "-finger-", $n, "-1"), concat!("joint-", $s, "-finger-", $n, "-2"), 0.0105)
    };
    (finger $side:literal, $s:literal, $name:literal, $n:literal, $on:expr, 2) => {
        made(concat!($side, " Hand ", $name, " 2"), $on, concat!("joint-", $s, "-finger-", $n, "-2"), concat!("joint-", $s, "-finger-", $n, "-3"), 0.01)
    };
    (finger $side:literal, $s:literal, $name:literal, $n:literal, $on:expr, 3) => {
        made(concat!($side, " Hand ", $name, " 3"), $on, concat!("joint-", $s, "-finger-", $n, "-3"), concat!("joint-", $s, "-finger-", $n, "-4"), 0.009)
    };
    (leg $side:literal, $s:literal, $leg:expr) => {
        [
            made(concat!($side, " Leg"), HIP, concat!("joint-", $s, "-upper-leg"), concat!("joint-", $s, "-knee"), 0.085),
            made(concat!($side, " Knee"), $leg, concat!("joint-", $s, "-knee"), concat!("joint-", $s, "-ankle"), 0.06),
            made(concat!($side, " Foot"), $leg + 1, concat!("joint-", $s, "-ankle"), concat!("joint-", $s, "-foot-1"), 0.045),
            made(concat!($side, " Toes"), $leg + 2, concat!("joint-", $s, "-foot-1"), concat!("joint-", $s, "-foot-2"), 0.035),
        ]
    };
}

/// The middle of the body, from the ground up.
const MIDDLE: [Made; 6] = [
    made("Root", 0, "joint-ground", "joint-ground", 0.0),
    made("Hip", 0, "joint-pelvis", "joint-spine-4", 0.15),
    made("Spine", HIP, "joint-spine-3", "joint-spine-1", 0.14),
    made("Chest", SPINE, "joint-spine-1", "joint-neck", 0.155),
    made("Neck", CHEST, "joint-neck", "joint-head", 0.06),
    made("Head", NECK, "joint-head", "joint-head-2", 0.085),
];
const LEFT_ARM: [Made; 19] = limb!("Left", "l", ARMS[0]);
const RIGHT_ARM: [Made; 19] = limb!("Right", "r", ARMS[1]);
const LEFT_LEG: [Made; 4] = limb!(leg "Left", "l", LEGS[0]);
const RIGHT_LEG: [Made; 4] = limb!(leg "Right", "r", LEGS[1]);

fn all() -> impl Iterator<Item = &'static Made> {
    let arms = LEFT_ARM.iter().chain(&RIGHT_ARM);
    MIDDLE.iter().chain(arms).chain(&LEFT_LEG).chain(&RIGHT_LEG)
}

/// The names of the bones, in their order.
pub fn names() -> Vec<&'static str> {
    all().map(|bone| bone.name).collect()
}

/// The number of the bone that each one hangs on. The first one hangs on itself.
pub fn parents() -> [usize; BONES] {
    let mut parents = [0; BONES];
    for (parent, bone) in parents.iter_mut().zip(all()) {
        *parent = bone.on;
    }
    parents
}

/// Where the joints of a body are.
pub fn joints(source: &Source, points: &Points) -> [V3; BONES] {
    let mut joints = [[0.0; 3]; BONES];
    for (joint, bone) in joints.iter_mut().zip(all()) {
        *joint = source.middle(points, bone.joint);
    }
    joints[0] = [0.0, joints[0][1], 0.0];
    joints
}

/// The bones at rest as a [`Body`](crate::kit::Body) has them.
pub fn as_kit(joints: &[V3; BONES]) -> Vec<Bone> {
    let bones = all().zip(joints).enumerate();
    bones
        .map(|(number, (bone, at))| Bone {
            name: bone.name,
            on: (number > 0).then(|| u8::try_from(bone.on).unwrap_or(0)),
            at: *at,
        })
        .collect()
}

/// Four bones with their weights, which are 1 together.
pub type Four = [(u8, f32); 4];

/// The weights of these points, which are joined by these lines.
pub fn weights(source: &Source, points: &Points, moved: &[u32], lines: &[[u32; 2]]) -> Vec<Four> {
    let ways: Vec<(V3, V3, f32)> = all()
        .map(|bone| {
            let ends = [bone.joint, bone.end].map(|mark| source.middle(points, mark));
            (ends[0], ends[1], bone.thick)
        })
        .collect();
    let mut all = vec![[0.0_f32; BONES]; points.len()];
    // How often the weights flow on at each point: little at the fingers, where the points are close.
    let mut flows = vec![0_u32; points.len()];
    for point in moved {
        let bone = nearest(points[*point as usize], &ways);
        all[*point as usize][bone] = 1.0;
        let hand = ARMS.iter().any(|arm| (arm + 3..arm + 19).contains(&bone));
        flows[*point as usize] = match bone {
            _ if hand => 4,
            HEAD | NECK => 10,
            _ => 14,
        };
    }
    let mut around = vec![Vec::new(); points.len()];
    for [a, b] in lines {
        around[*a as usize].push(*b);
        around[*b as usize].push(*a);
    }
    for turn in 0..14 {
        let before = all.clone();
        for point in moved.iter().map(|point| *point as usize) {
            if flows[point] <= turn || around[point].is_empty() {
                continue;
            }
            #[allow(clippy::cast_precision_loss, reason = "a point has few neighbours")]
            let share = 0.5 / around[point].len() as f32;
            for bone in 0..BONES {
                let near: f32 = around[point]
                    .iter()
                    .map(|other| before[*other as usize][bone])
                    .sum();
                all[point][bone] = before[point][bone] * 0.5 + near * share;
            }
        }
    }
    // A skull does not bend: all above a plane from the nape to below the chin goes with the head alone.
    let head = source.middle(points, "joint-head");
    let chin = add(
        source.middle(points, "helper-lower-teeth"),
        [0.0, -0.055, 0.0],
    );
    let nape = add(head, [0.0, -0.010, 0.095]);
    let way = sub(nape, chin);
    let up = unit([0.0, way[2], -way[1]]);
    for point in moved.iter().map(|point| *point as usize) {
        let much = smooth(-0.018, 0.022, dot(sub(points[point], chin), up));
        for weight in &mut all[point] {
            *weight *= 1.0 - much;
        }
        all[point][HEAD] += much;
    }
    all.iter().map(strongest).collect()
}

fn nearest(point: V3, ways: &[(V3, V3, f32)]) -> usize {
    let far = |(from, to, thick): &(V3, V3, f32)| {
        let way = sub(*to, *from);
        let along = (dot(sub(point, *from), way) / dot(way, way).max(1e-9)).clamp(0.0, 1.0);
        long(sub(point, plus(*from, way, along))) / thick
    };
    let bones = ways.iter().enumerate().skip(1);
    let best = bones.map(|(number, way)| (number, far(way)));
    best.fold((0, f32::MAX), |a, b| if b.1 < a.1 { b } else { a })
        .0
}

fn strongest(weights: &[f32; BONES]) -> Four {
    let mut four: Four = [(0, 0.0); 4];
    for (bone, weight) in weights.iter().enumerate() {
        if *weight > four[3].1 {
            four[3] = (u8::try_from(bone).unwrap_or(0), *weight);
            four.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
    }
    let sum: f32 = four.iter().map(|(_, weight)| weight).sum();
    if sum > 0.0 {
        four.map(|(bone, weight)| (bone, weight / sum))
    } else {
        [(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]
    }
}

/// How each bone is turned about its joint, beside the one that it hangs on.
pub type Pose = [Quat; BONES];

/// From where each point is at rest to where a pose puts it, for each bone.
pub fn places(joints: &[V3; BONES], pose: &Pose, hip: V3) -> [Place; BONES] {
    let parents = parents();
    let mut places = [Place {
        turn: Quat::NONE,
        at: [0.0; 3],
    }; BONES];
    for bone in 0..BONES {
        let (above, joint) = if bone == 0 {
            (places[0], joints[0])
        } else {
            let above = places[parents[bone]];
            let moved = if bone == HIP { hip } else { [0.0; 3] };
            (above, add(above.point(joints[bone]), moved))
        };
        let turn = above.turn.after(pose[bone]);
        places[bone] = Place {
            turn,
            at: sub(joint, turn.turn(joints[bone])),
        };
    }
    places
}

/// Where a pose puts a point with these weights.
pub fn moved(places: &[Place; BONES], four: &Four, point: V3) -> V3 {
    four.iter().fold([0.0; 3], |sum, (bone, weight)| {
        plus(sum, places[usize::from(*bone)].point(point), *weight)
    })
}

/// How a pose turns a direction there.
#[cfg(test)]
pub fn turned(places: &[Place; BONES], four: &Four, way: V3) -> V3 {
    let sum = four.iter().fold([0.0; 3], |sum, (bone, weight)| {
        plus(sum, places[usize::from(*bone)].turn.turn(way), *weight)
    });
    unit(sum)
}

/// The pose that brings the arms of the model down to the sides and the feet nearer to each other, so that clothes and
/// movements begin from somebody who stands at ease.
pub fn at_ease(joints: &[V3; BONES]) -> Pose {
    let mut pose = [Quat::NONE; BONES];
    for (side, arm) in [(-1.0, ARMS[0]), (1.0, ARMS[1])] {
        let way = |from: usize| unit(sub(joints[from + 1], joints[from]));
        let down = [0.17 * side, -0.98, 0.04];
        let upper = Quat::between(way(arm + 1), down);
        pose[arm + 1] = upper;
        // The forearm hangs a little to the front.
        let fore = Quat::between(upper.turn(way(arm + 2)), [0.10 * side, -0.965, -0.24]);
        pose[arm + 2] = upper.back().after(fore).after(upper);
        // The model spreads its fingers. Of somebody at ease they lie beside each other.
        let middle = way(arm + 10);
        for (finger, much) in [
            (arm + 4, 0.45),
            (arm + 7, 0.93),
            (arm + 13, 0.95),
            (arm + 16, 0.95),
        ] {
            pose[finger] = Quat::NONE.mix(Quat::between(way(finger), middle), much);
        }
    }
    for (side, leg) in [(-1.0, LEGS[0]), (1.0, LEGS[1])] {
        let inwards = Quat::about([0.0, 0.0, 1.0], -3.2 * side);
        pose[leg] = inwards;
        pose[leg + 2] = inwards.back();
    }
    pose
}

// SPDX-License-Identifier: GPL-3.0-only
//! Counts how the bodies on the bones of a skeleton hold together. The request is `specs/observations/skeleton-joints.md`, and
//! the claims are those of `specs/nif/joints.md`. Then everybody falls, by the rules of `docs/design/bodies-that-fall.md`.

use std::sync::Arc;

use nvdata_land::heights::CellHeights;
use nvdata_nif::figure::Figure;
use nvdata_nif::joints::{BoneJoint, JointedBones, Turns};
use nvdata_resolve::FormId;
use nvsim_physics::limp::{Begins, Fallen, Hit, Limbs, Stands, fall_on};
use nvsim_physics::{CellKey, Contents, Rules, Solids, seconds_per_tick};

use super::readers::Parts;

const JOINT: &str = "a joint of a skeleton";
const POINTS: &str = "the points of a joint of a skeleton (C10)";
const HINGE: &str = "a hinge of a skeleton at rest (C5)";
const FIRST: &str = "the first bone of a joint (C3)";
const TREE: &str = "the joints of a skeleton (C3)";
const ENERGY: &str = "the energy of a skeleton that falls";
const END: &str = "the end of a fall of a skeleton";

/// Whether a file is a skeleton, by its name. Every other model that is solid has a body on a node too, and nobody dies in it.
fn is_a_skeleton(name: &str) -> bool {
    name.to_ascii_lowercase().contains("skeleton")
}

/// Counts the joints of a skeleton. A file without bodies on its bones has none, and any other model is not looked at.
pub fn count(name: &str, bones: &JointedBones, figure: &Figure, all: &mut Parts) {
    if bones.bones.is_empty() || !is_a_skeleton(name) {
        return;
    }
    let mut add = |what, which| *all.entry((what, which)).or_insert(0) += 1;
    add(
        TREE,
        if is_a_tree(bones) {
            "one tree"
        } else {
            "no tree"
        },
    );
    for joint in &bones.joints {
        add(JOINT, joint.kind.block());
        add(POINTS, points(joint));
        add(FIRST, first(bones, figure, joint));
        if let Turns::Hinge(range) = joint.turns {
            add(HINGE, at_rest(joint, range));
        }
    }
    let Some(limbs) = Limbs::of(bones, 1.0) else {
        add(END, "it does not fall, because nothing can move it");
        return;
    };
    // Only let go, pushed over, and thrown away, each by so much for every kilogram.
    for push in [[0.0; 3], [0.0, 150.0, 0.0], [100.0, 200.0, 250.0]] {
        let [energy, end] = falls(&limbs, push);
        add(ENERGY, energy);
        add(END, end);
    }
}

/// Lets it fall on flat land. Says whether it got energy from nowhere, and when it lay still.
fn falls(limbs: &Limbs, push: [f32; 3]) -> [&'static str; 2] {
    /// So many units may its energy lift it at most without a push.
    const LIFTED: f32 = 1.0;
    let key = CellKey {
        space: FormId::MAX,
        grid: Some([0, 0]),
    };
    let land = Some(Arc::new(CellHeights::flat(0.0)));
    let contents = Contents {
        land,
        ..Contents::default()
    };
    let solids = [Arc::new(Solids::of(key, contents))];
    let weight = limbs.weight();
    let hit = Hit {
        push: push.map(|push| push * weight),
        place: Some([2000.0, 1990.0, 60.0]),
    };
    let mut fallen = Fallen {
        begins: Some(Begins {
            hit,
            ..Begins::default()
        }),
        ..Fallen::default()
    };
    let (stands, rules) = (Stands::turned([2000.0, 2000.0, 0.0], 0.0), Rules::default());
    fallen.begin(limbs, &stands);
    fallen.finds_room(limbs, &stands, &solids);
    let (mut least, mut gained, mut ticks) = (f32::MAX, 0.0_f32, 0);
    while !fallen.rests && ticks < 1200 {
        fall_on(&mut fallen, limbs, &rules, seconds_per_tick(), &solids);
        ticks += 1;
        let energy = fallen.energy(limbs, &rules);
        least = least.min(energy);
        gained = gained.max(energy - least);
    }
    [
        if gained <= LIFTED {
            "none from nowhere"
        } else {
            "more than a unit from nowhere"
        },
        match ticks {
            0..=360 => "at rest within 6 seconds",
            361..=720 => "at rest within 12 seconds",
            721..=1199 => "at rest within 20 seconds",
            _ => "not at rest after 20 seconds",
        },
    ]
}

/// Whether every body holds on to all others in one way.
fn is_a_tree(bones: &JointedBones) -> bool {
    let mut group: Vec<usize> = (0..bones.bones.len()).collect();
    for joint in &bones.joints {
        let [one, other] = joint.ends.map(|end| group[end.bone]);
        if one == other {
            return false;
        }
        for own in &mut group {
            if *own == one {
                *own = other;
            }
        }
    }
    group.iter().all(|own| *own == group[0])
}

fn points(joint: &BoneJoint) -> &'static str {
    let [one, other] = joint.ends.map(|end| end.point);
    let square = one
        .iter()
        .zip(other)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f32>();
    match square.sqrt() {
        near if near < 0.1 => "less than a tenth of a unit from each other",
        near if near < 1.0 => "less than a unit from each other",
        near if near < 5.0 => "less than 5 units from each other",
        _ => "farther from each other",
    }
}

/// Which of the two bones hangs on the other one.
fn first(bones: &JointedBones, figure: &Figure, joint: &BoneJoint) -> &'static str {
    let node = |end: usize| {
        let name = &bones.bones[joint.ends[end].bone].bone;
        figure.nodes.iter().position(|node| node.name == *name)
    };
    let [Some(first), Some(second)] = [node(0), node(1)] else {
        return "it has no node";
    };
    let hangs_on = |low: usize, high: usize| {
        let up = |at: &usize| figure.nodes.get(*at).and_then(|node| node.parent);
        // No more steps than nodes, whatever the file says.
        let way = std::iter::successors(Some(low), up).take(figure.nodes.len());
        way.skip(1).any(|at| at == high)
    };
    match (hangs_on(first, second), hangs_on(second, first)) {
        (true, _) => "it hangs on the second one",
        (_, true) => "the second one hangs on it",
        _ => "neither hangs on the other",
    }
}

/// With which sign the angle that a hinge has in the file is in its range.
fn at_rest(joint: &BoneJoint, [low, high]: [f32; 2]) -> &'static str {
    let [first, second] = joint.ends;
    let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    let (along, across) = (second.along, second.across);
    let side = [(1, 2), (2, 0), (0, 1)]
        .map(|(one, other)| along[one] * across[other] - along[other] * across[one]);
    let angle = dot(side, first.across).atan2(dot(second.across, first.across));
    // What is lost in the digits of a file.
    let is_in = |angle: f32| angle >= low - 0.02 && angle <= high + 0.02;
    match (is_in(angle), is_in(-angle)) {
        (true, true) => "in its range with either sign",
        (true, false) => "in its range from the second bone to the first",
        (false, true) => "in its range from the first bone to the second",
        (false, false) => "out of its range",
    }
}

#[test]
fn the_joints_of_a_made_up_skeleton_are_counted() {
    use nvdata_nif::figure::Node;
    use nvdata_nif::joints::{BoneBody, BoneEnd};
    use nvdata_nif::solid::JointKind;

    let node = |name: &str, parent| Node {
        name: name.to_owned(),
        parent,
        ..Node::default()
    };
    let figure = Figure {
        nodes: vec![
            node("hip", None),
            node("thigh", Some(0)),
            node("calf", Some(1)),
        ],
        ..Figure::default()
    };
    let body = |bone: &str| BoneBody {
        bone: bone.to_owned(),
        mass: 1.0,
        ..BoneBody::default()
    };
    let end = |bone, x, turned: f32| BoneEnd {
        bone,
        point: [x, 0.0, 0.0],
        along: [0.0, 0.0, 1.0],
        across: [turned.cos(), turned.sin(), 0.0],
    };
    let joint = |kind, ends, turns| BoneJoint {
        kind,
        ends,
        turns,
        friction: 0.0,
    };
    let bend = Turns::Hinge([0.0, 2.0]);
    let mut bones = JointedBones {
        bones: ["hip", "thigh", "calf"].map(body).into(),
        joints: vec![
            joint(
                JointKind::LimitedHinge,
                [end(2, 0.0, 1.0), end(1, 0.5, 0.0)],
                bend,
            ),
            joint(
                JointKind::Ball,
                [end(0, 0.0, 0.0), end(1, 9.0, 0.0)],
                Turns::Free,
            ),
        ],
        left_out: Vec::new(),
    };
    let mut all = Parts::new();
    let name = "Skeleton.nif";
    count("barrel.nif", &bones, &figure, &mut all);
    assert!(all.is_empty());
    count(name, &bones, &figure, &mut all);
    let hinge = JointKind::LimitedHinge.block();
    let expected = [
        ((TREE, "one tree"), 1),
        ((JOINT, hinge), 1),
        ((JOINT, JointKind::Ball.block()), 1),
        ((POINTS, "less than a unit from each other"), 1),
        ((POINTS, "farther from each other"), 1),
        ((FIRST, "it hangs on the second one"), 1),
        ((FIRST, "the second one hangs on it"), 1),
        ((HINGE, "in its range from the second bone to the first"), 1),
        ((ENERGY, "none from nowhere"), 3),
        ((END, "at rest within 6 seconds"), 3),
    ];
    assert_eq!(all, Parts::from(expected));

    // A ring, and somebody without bodies.
    bones.joints.push(joint(
        JointKind::Ball,
        [end(0, 0.0, 0.0), end(2, 0.0, 0.0)],
        Turns::Free,
    ));
    all.clear();
    count(name, &bones, &figure, &mut all);
    assert_eq!(all.get(&(TREE, "no tree")), Some(&1));
    // One that nothing can move.
    for bone in &mut bones.bones {
        bone.mass = 0.0;
    }
    all.clear();
    count(name, &bones, &figure, &mut all);
    let stays = "it does not fall, because nothing can move it";
    assert_eq!(all.get(&(END, stays)), Some(&1));
    assert!(all.keys().all(|(what, _)| *what != ENERGY));
    all.clear();
    count(name, &JointedBones::default(), &figure, &mut all);
    assert!(all.is_empty());
}

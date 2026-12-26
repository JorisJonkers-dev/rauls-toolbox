// SPDX-License-Identifier: GPL-3.0-only
//! Counts what the rule of `nvsim-scenery` says of the models that swing in the wind, by which sign, and what its guesses
//! rest on. The request is `specs/observations/wind-model-counts.md`.

use nvdata_nif::NifFile;
use nvdata_nif::motion::Motion;
use nvdata_nif::solid::{Joint, JointKind, SolidBody, SolidModel};
use nvsim_scenery::moving::{Facts, Marks, Reason, Record, can_be_pushed, what_moves};

use super::readers::Parts;

/// Counts one more.
fn add(all: &mut Parts, what: &'static str, which: &'static str) {
    *all.entry((what, which)).or_insert(0) += 1;
}

/// Counts what moves in a model, and what its solids say of the wind. `name` is that of its file, of which nothing but a word
/// of our own list comes out.
pub fn count(
    name: &str,
    file: &NifFile,
    solid: Option<&SolidModel>,
    motion: Option<&Motion>,
    all: &mut Parts,
) {
    for body in solid.iter().flat_map(|solid| &solid.bodies) {
        count_body(body, all);
    }
    let Ok(figure) = nvdata_nif::figure::Figure::of(file) else {
        return;
    };
    let facts = Facts::new(&figure, solid, motion);
    for mover in facts.movers() {
        add(all, "a movement of its own", mover);
    }
    // Which records name a model is not looked up here, so none is grass.
    let answer = what_moves(name, Record::Other, &facts, &Marks::default());
    add(all, "what moves in the wind", answer.moves.word());
    add(all, "why it does or does not", answer.reason.words());
    if let Reason::Word(word) = answer.reason {
        add(all, "a word in a name", word);
    }
}

fn count_body(body: &SolidBody, all: &mut Parts) {
    let free = can_be_pushed(body);
    let cloth = |shape: &nvdata_nif::solid::SolidShape| shape.material.name() == Some("cloth");
    if body.shapes.iter().any(cloth) {
        let which = if free { "it can be pushed" } else { "it stays" };
        add(all, "a solid part of cloth", which);
    }
    let wind = match (body.wind.moves(), free) {
        (Some(false), _) => "0",
        (Some(true), true) => "1, and the body can be pushed",
        (Some(true), false) => "1, and the body stays",
        (None, _) => "another number",
    };
    add(all, "the wind number of a body (C44)", wind);
    for joint in &body.joints {
        add(all, "a joint", joint.kind.block());
        if let Some(which) = points(joint) {
            add(all, "the points of a joint (C43)", which);
        }
    }
}

/// Whether both bodies have the joint at one place, but for a spring, which has a length.
fn points(joint: &Joint) -> Option<&'static str> {
    let [Some(one), Some(other)] = joint.ends else {
        return None;
    };
    let apart = one
        .point
        .iter()
        .zip(other.point)
        .map(|(a, b)| (a - b).powi(2));
    let which = match apart.sum::<f32>().sqrt() {
        _ if joint.kind == JointKind::Spring => return None,
        near if near < 1.0 => "less than a unit from each other",
        _ => "farther from each other",
    };
    Some(which)
}

#[test]
fn the_solids_of_a_model_are_counted_by_what_they_say_of_the_wind() {
    use nvdata_nif::solid::{Form, JointEnd, Material, SolidShape, WindFlags};

    let end = |body, x| {
        let point = [x, 0.0, 0.0];
        Some(JointEnd { body, point })
    };
    let joint = |kind, ends| Joint {
        kind,
        ends,
        axis: None,
    };
    let of_cloth = SolidShape {
        place: nvdata_nif::model::Transform::default(),
        material: Material(1),
        filter: None,
        form: Form::Ball { radius: 5.0 },
    };
    let stays = SolidBody {
        motion: 7,
        shapes: vec![of_cloth.clone()],
        ..SolidBody::default()
    };
    let hangs = SolidBody {
        motion: 3,
        mass: 2.0,
        wind: WindFlags::MOVES,
        shapes: vec![of_cloth.clone(), of_cloth],
        joints: vec![
            joint(JointKind::Ball, [end(1, 0.0), end(0, 0.5)]),
            joint(JointKind::Ragdoll, [end(1, 0.0), end(0, 2.0)]),
            joint(JointKind::Spring, [end(1, 0.0), end(0, 50.0)]),
            joint(JointKind::Ball, [end(1, 0.0), None]),
        ],
        ..SolidBody::default()
    };
    let odd = SolidBody {
        wind: WindFlags(6),
        ..SolidBody::default()
    };
    let mut all = Parts::new();
    for body in [&stays, &hangs, &odd] {
        count_body(body, &mut all);
    }
    let ball = JointKind::Ball.block();
    let expected = [
        (("a solid part of cloth", "it stays"), 1),
        (("a solid part of cloth", "it can be pushed"), 1),
        (("the wind number of a body (C44)", "0"), 1),
        (
            (
                "the wind number of a body (C44)",
                "1, and the body can be pushed",
            ),
            1,
        ),
        (("the wind number of a body (C44)", "another number"), 1),
        (("a joint", ball), 2),
        (("a joint", JointKind::Ragdoll.block()), 1),
        (("a joint", JointKind::Spring.block()), 1),
        (
            (
                "the points of a joint (C43)",
                "less than a unit from each other",
            ),
            1,
        ),
        (
            ("the points of a joint (C43)", "farther from each other"),
            1,
        ),
    ];
    assert_eq!(all, Parts::from(expected));
}

// SPDX-License-Identifier: GPL-3.0-only

//! Where a thing is held, for shapes whose places are worked out by hand.

use super::*;

fn held(made: &Made) -> Option<Fastened> {
    made.answer().fastened
}

/// A sheet from 0 to 80 along X and from 100 to 150 up, with other parts.
fn sheet_with(rest: &[[[f32; 3]; 2]]) -> Made {
    let made = Made::default().part("Made Flag", sheet([0.0, 80.0], [100.0, 150.0]));
    rest.iter()
        .fold(made, |made, one| made.part("", cuboid(*one)))
}

/// A post beside the sheet, from the ground to above it.
const fn post(x: f32) -> [[f32; 3]; 2] {
    [[x - 2.0, -2.0, 0.0], [x + 2.0, 2.0, 200.0]]
}

const ROD: [[f32; 3]; 2] = [[-10.0, -2.0, 150.0], [90.0, 2.0, 154.0]];

#[test]
fn a_cloth_is_held_where_the_rest_of_the_model_touches_it() {
    let wall = [[-100.0, 1.0, 0.0], [200.0, 10.0, 300.0]];
    let ground = [[-100.0, -50.0, 90.0], [200.0, 50.0, 100.0]];
    let far = [[200.0, -2.0, 0.0], [204.0, 2.0, 200.0]];
    let clip = |x: f32| [[x, -1.0, 148.0], [x + 25.0, 1.0, 152.0]];
    let cases: [(&[[[f32; 3]; 2]], Fastened); 10] = [
        (&[post(-2.0)], Fastened::Left),
        (&[post(82.0)], Fastened::Right),
        (&[post(-2.0), post(82.0)], Fastened::Corners),
        (&[ROD], Fastened::Top),
        (&[ROD, post(-2.0)], Fastened::Top),
        // A wall behind it is at every edge, and so is nothing at all.
        (&[wall], Fastened::Top),
        (&[], Fastened::Top),
        // What only stands near, or below, does not hold it.
        (&[far], Fastened::Top),
        (&[ground], Fastened::Top),
        // Two clips hold enough of the upper edge, against a post at the side.
        (&[clip(0.0), clip(50.0), post(-2.0)], Fastened::Top),
    ];
    for (at, (rest, expected)) in cases.into_iter().enumerate() {
        assert_eq!(held(&sheet_with(rest)), Some(expected), "case {at}");
    }
    // The same along Y.
    let turned = [
        [0.0, 0.0, 100.0],
        [0.0, 80.0, 100.0],
        [0.0, 80.0, 150.0],
        [0.0, 0.0, 150.0],
    ];
    let turned = Made::default().part("Made Flag", cards(&[turned]));
    let turned = turned.part("", cuboid([[-2.0, 80.0, 0.0], [2.0, 84.0, 200.0]]));
    assert_eq!(held(&turned), Some(Fastened::Right));
}

#[test]
fn a_cloth_that_lies_like_a_roof_is_held_at_its_corners() {
    let roof = [
        [0.0, 0.0, 100.0],
        [80.0, 0.0, 100.0],
        [80.0, 60.0, 130.0],
        [0.0, 60.0, 130.0],
    ];
    let made = Made::default().part("Made Tarp", cards(&[roof]));
    assert_eq!(held(&made), Some(Fastened::Corners));
}

#[test]
fn a_thing_hangs_from_the_joints_to_what_stays() {
    let point = |at, about| Some(Fastened::Point { at, about });
    let hinge = beam_and_board().joint(JointKind::Hinge, 0, [5.0, 0.0, 198.0], LEVEL);
    assert_eq!(held(&hinge), point([5.0, 0.0, 198.0], LEVEL));
    let ball = beam_and_board().joint(JointKind::Ball, 0, [5.0, 0.0, 198.0], None);
    assert_eq!(held(&ball), point([5.0, 0.0, 198.0], None));
    // Two chains: the middle between them, and the line from one to the other.
    let two = beam_and_board()
        .joint(JointKind::Ball, 0, [-30.0, 0.0, 200.0], None)
        .joint(JointKind::Ball, 0, [30.0, 0.0, 200.0], None);
    assert_eq!(held(&two), point([0.0, 0.0, 200.0], Some([60.0, 0.0, 0.0])));
    // The second link of a chain does not count.
    let lamp = [[-5.0, -5.0, 100.0], [5.0, 5.0, 120.0]];
    let chain = ball
        .part("Made Lamp", cuboid(lamp))
        .body("Made Lamp", METAL, lamp)
        .free()
        .joint(JointKind::Ball, 1, [0.0, 0.0, 150.0], None);
    assert_eq!(held(&chain), point([5.0, 0.0, 198.0], None));
    // Without a joint it is the middle of what is uppermost: here the end of a roof.
    let ridge = [
        [0.0, -20.0, 50.0],
        [10.0, -20.0, 50.0],
        [10.0, 4.0, 90.0],
        [0.0, 4.0, 90.0],
    ];
    let chime = Made::default().part("Made Chime", cards(&[ridge]));
    assert_eq!(held(&chime), point([5.0, 4.0, 90.0], None));
}

#[test]
fn plants_stand_on_their_foot_and_lines_hang_between_two_ends() {
    let bush = Made::default().part("Made Bush", crossed_cards());
    assert_eq!(held(&bush), Some(Fastened::Bottom));
    let rope = Made::default().part("Made Rope", cuboid([[0.0, 0.0, 90.0], [400.0, 2.0, 95.0]]));
    assert_eq!(held(&rope), Some(Fastened::Ends));
    let stone = Made::default().part("", cuboid(BLOCK));
    assert_eq!(held(&stone), None);
    assert_eq!(held(&bush.controller("NiTransformController")), None);
}

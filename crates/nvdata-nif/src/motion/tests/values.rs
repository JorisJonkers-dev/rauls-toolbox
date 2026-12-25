// SPDX-License-Identifier: GPL-3.0-only
//! The value of a track at, between, before and after its keys, against numbers worked out by hand.

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use super::*;
use crate::model::Transform;

fn number(curve: Curve<1>) -> impl Fn(f32) -> f32 {
    let channel = Channel {
        rest: None,
        curve: Some(curve),
    };
    move |time| channel.at(time).unwrap()[0]
}

fn turn(curve: Turning) -> impl Fn(f32) -> [f32; 4] {
    let rotation = Rotation {
        rest: None,
        curve: Some(curve),
    };
    move |time| rotation.at(time).unwrap()
}

#[track_caller]
fn close<const N: usize>(a: [f32; N], b: [f32; N]) {
    let far = a.iter().zip(&b).any(|(a, b)| (a - b).abs() > 1e-6);
    assert!(!far, "{a:?} and {b:?}");
}

/// The value at, between, before and after the keys.
#[track_caller]
fn check(value: impl Fn(f32) -> f32, expected: &[(f32, f32)]) {
    for (time, expected) in expected {
        let value = value(*time);
        assert!(
            (value - expected).abs() < 1e-6,
            "at {time}: {value}, not {expected}"
        );
    }
}

fn spline<const N: usize>(points: Points<N>) -> Spline<N> {
    Spline {
        start: 1.0,
        stop: 3.0,
        points,
    }
}

#[test]
fn a_straight_track_goes_from_key_to_key_and_stays_at_its_ends() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let value = number(Curve::Linear(vec![
        key(1.0, [10.0]),
        key(3.0, [20.0]),
        key(4.0, [-20.0]),
    ]));
    check(
        value,
        &[
            (-9.0, 10.0),
            (1.0, 10.0),
            (1.5, 12.5),
            (3.0, 20.0),
            (3.75, -10.0),
            (4.0, -20.0),
            (99.0, -20.0),
        ],
    );
}

#[test]
fn a_track_in_steps_keeps_each_value_until_the_next_key() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let value = number(Curve::Step(vec![key(1.0, [10.0]), key(3.0, [20.0])]));
    check(
        value,
        &[
            (0.0, 10.0),
            (1.0, 10.0),
            (2.9, 10.0),
            (3.0, 20.0),
            (4.0, 20.0),
        ],
    );

    let switch = Switch {
        rest: Some(true),
        keys: vec![(1.0, false), (2.0, true)],
    };
    let at = [0.0, 1.0, 1.9, 2.0, 3.0].map(|time| switch.at(time).unwrap());
    assert_eq!(at, [false, false, false, true, true]);
}

#[test]
fn of_two_keys_at_one_time_the_second_counts_from_there_on() {
    let value = number(Curve::Linear(vec![
        key(0.0, [0.0]),
        key(1.0, [4.0]),
        key(1.0, [8.0]),
        key(2.0, [9.0]),
    ]));
    check(value, &[(0.5, 2.0), (1.0, 8.0), (1.5, 8.5)]);
}

#[test]
fn a_track_with_tangents_is_a_curve_of_hermite() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let key = |time, value, forward, backward| TangentKey {
        time,
        value: [value],
        forward: [forward],
        backward: [backward],
    };
    // The tangents at the far sides of the two keys do not count.
    let value = number(Curve::Hermite(vec![
        key(0.0, 0.0, 4.0, 77.0),
        key(2.0, 8.0, 77.0, -4.0),
    ]));
    // At the middle: 8 · ½ + ¼ · (4 · ½ + 4 · ½). At a quarter: 8 · 1/16 · 2½ + 3/16 · (4 · ¾ + 4 · ¼).
    check(
        value,
        &[
            (-1.0, 0.0),
            (0.0, 0.0),
            (0.5, 2.0),
            (1.0, 5.0),
            (2.0, 8.0),
            (3.0, 8.0),
        ],
    );
}

#[test]
fn a_track_with_tension_bias_and_continuity_is_a_curve_of_kochanek_and_bartels() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let keys = |middle: [f32; 3]| {
        let ends = [0.0; 3];
        Curve::Tbc(vec![
            tbc_key(0.0, [0.0], ends),
            tbc_key(1.0, [2.0], middle),
            tbc_key(2.0, [8.0], ends),
        ])
    };
    // The tangents: 2 at the first key, 4 on both sides of the second, 6 at the third. In the middle of a piece that is
    // half of the way, and an eighth of the first tangent less the second: 1 + (2 - 4) / 8 and 2 + 3 + (4 - 6) / 8.
    check(
        number(keys([0.0; 3])),
        &[
            (-1.0, 0.0),
            (0.0, 0.0),
            (0.5, 0.75),
            (1.0, 2.0),
            (1.5, 4.75),
            (2.0, 8.0),
            (9.0, 8.0),
        ],
    );
    // Tension 1 makes both of the second key 0.
    check(
        number(keys([1.0, 0.0, 0.0])),
        &[(0.5, 1.25), (1.0, 2.0), (1.5, 4.25)],
    );
    // Bias 1 makes both the way before the key, 2 · 2 · ½.
    check(number(keys([0.0, 1.0, 0.0])), &[(0.5, 1.0), (1.5, 4.5)]);
    // Continuity 1 gives the piece before the key the way after it, and the piece after it the way before it.
    check(number(keys([0.0, 0.0, 1.0])), &[(0.5, 0.5), (1.5, 4.5)]);
}

#[test]
fn an_even_speed_stays_even_when_the_keys_stand_at_uneven_times() {
    let none = [0.0; 3];
    let keys = [(0.0, 0.0), (1.0, 3.0), (3.0, 9.0), (3.5, 10.5)];
    let keys = keys.map(|(time, value)| tbc_key(time, [value], none));
    let value = number(Curve::Tbc(keys.to_vec()));
    check(value, &[(0.5, 1.5), (1.5, 4.5), (2.0, 6.0), (3.25, 9.75)]);
}

#[test]
fn a_turn_goes_the_shorter_way_at_an_even_speed() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let quarter = about_z(90.0);
    let keys = vec![
        key(1.0, [2.0, 0.0, 0.0, 0.0]),
        key(4.0, quarter),
        key(5.0, about_z(-90.0)),
    ];
    for curve in [
        Turning::Linear(keys.clone()),
        Turning::Quadratic(keys.clone()),
    ] {
        let at = turn(curve);
        // The numbers of a key need not have length 1.
        close(at(0.0), [1.0, 0.0, 0.0, 0.0]);
        close(at(2.0), about_z(30.0));
        close(at(3.0), about_z(60.0));
        close(at(4.0), quarter);
        close(at(4.5), [1.0, 0.0, 0.0, 0.0]);
        close(at(6.0), about_z(-90.0));
    }
    let at = turn(Turning::Step(keys));
    close(at(3.9), [1.0, 0.0, 0.0, 0.0]);

    // The same turn with the other sign, and two that are nearly the same.
    let at = turn(Turning::Linear(vec![
        key(0.0, about_z(0.0)),
        key(1.0, quarter.map(|n| -n)),
    ]));
    close(at(0.5), about_z(45.0));
    let at = turn(Turning::Linear(vec![
        key(0.0, about_z(0.0)),
        key(1.0, [1.0, 0.0, 0.0, 1e-12]),
    ]));
    close(at(0.5), about_z(0.0));
    // Four zeros are no turn.
    let at = turn(Turning::Linear(vec![key(0.0, [0.0; 4]), key(1.0, quarter)]));
    close(at(0.5), about_z(45.0));
}

#[test]
fn a_turn_with_tension_bias_and_continuity_goes_through_its_keys() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let none = [0.0; 3];
    let two = vec![
        tbc_key(0.0, about_z(0.0), none),
        tbc_key(1.0, about_z(90.0).map(|n| -n), none),
    ];
    let at = turn(Turning::Tbc(two.clone()));
    // Two keys give the straight way, whose middle is the middle of the turn.
    close(at(0.5), about_z(45.0));
    let mut three = two;
    three.push(tbc_key(2.0, about_z(180.0), none));
    let at = turn(Turning::Tbc(three));
    close(at(1.0), about_z(90.0).map(|n| -n));
    close(at(7.0), about_z(180.0));
    // The way before the middle key is as the way after it.
    let [w, _, _, z] = at(0.4);
    let [w2, _, _, z2] = at(1.6);
    let angle = |w: f32, z: f32| (2.0 * z.atan2(w)).rem_euclid(2.0 * std::f32::consts::PI);
    let sum = angle(w, z) + angle(-w2, -z2);
    assert!((sum - std::f32::consts::PI).abs() < 1e-5, "{sum}");
}

#[test]
fn three_angles_turn_about_x_then_y_then_z() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let axis = |degrees: f32| {
        let keys = vec![key(0.0, [0.0]), key(1.0, [degrees.to_radians()])];
        Some(Curve::Linear(keys))
    };
    let at = turn(Turning::Angles([None, None, axis(90.0)]));
    close(at(0.0), about_z(0.0));
    close(at(0.5), about_z(45.0));
    close(at(2.0), about_z(90.0));

    let turned = |axes, point| {
        let rotation = Some(turn(Turning::Angles(axes))(1.0));
        let pose = Pose {
            rotation,
            ..Pose::default()
        };
        pose.over(&Transform::default()).point(point)
    };
    // About X, Y goes to Z, which then stays. The other way round it would go to -X.
    close(
        turned([axis(90.0), None, axis(90.0)], [0.0, 1.0, 0.0]),
        [0.0, 0.0, 1.0],
    );
    // About X, Z goes to -Y, and then about Z to X.
    close(
        turned([axis(90.0), None, axis(90.0)], [0.0, 0.0, 1.0]),
        [1.0, 0.0, 0.0],
    );
    // About Y, Z goes to X, and then about Z to Y.
    close(
        turned([None, axis(90.0), axis(90.0)], [0.0, 0.0, 1.0]),
        [0.0, 1.0, 0.0],
    );
}

#[test]
fn a_spline_begins_at_its_first_point_and_ends_at_its_last() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let whole = |points: &[f32]| {
        let points = points.iter().map(|point| [*point]).collect();
        number(Curve::Spline(spline(Points::Whole(points))))
    };
    // Four points are one piece, a curve of Bézier: at its middle (0 + 3 · 0 + 3 · 8 + 8) / 8.
    check(
        whole(&[0.0, 0.0, 8.0, 8.0]),
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.5, 1.25),
            (2.0, 4.0),
            (3.0, 8.0),
            (4.0, 8.0),
        ],
    );
    // Five are two pieces, which meet at a quarter, a half and a quarter of the three in the middle.
    check(
        whole(&[1.0, 4.0, 8.0, 0.0, 2.0]),
        &[(1.0, 1.0), (2.0, 5.0), (3.0, 2.0)],
    );
    // Seven are four pieces. Far from the ends the shares are 1, 4 and 1 of 6.
    check(
        whole(&[0.0, 0.0, 6.0, 12.0, 0.0, 0.0, 9.0]),
        &[(2.0, 9.0), (3.0, 9.0)],
    );
}

#[test]
fn a_packed_number_stands_for_a_part_of_a_range() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let points = Points::Packed {
        offset: 10.0,
        half_range: 5.0,
        points: vec![[-32_767], [0], [0], [32_767]],
    };
    // At the middle (5 + 3 · 10 + 3 · 10 + 15) / 8.
    check(
        number(Curve::Spline(spline(points))),
        &[(1.0, 5.0), (2.0, 10.0), (3.0, 15.0)],
    );

    // The four numbers of a turn come out with length 1.
    let mut quarter = [[23_170, 0, 0, 23_170]; 4];
    quarter[0] = [32_767, 0, 0, 0];
    let points = Points::Packed {
        offset: 0.0,
        half_range: 1.0,
        points: quarter.to_vec(),
    };
    let at = turn(Turning::Spline(spline(points)));
    close(at(1.0), [1.0, 0.0, 0.0, 0.0]);
    close(at(9.0), [FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2]);
    let length: f32 = at(1.7).iter().map(|n| n * n).sum();
    assert!((length - 1.0).abs() < 1e-6);
}

#[test]
fn a_time_that_is_none_and_a_curve_without_a_length_have_a_value() {
    let points = Points::Whole(vec![[1.0], [2.0], [3.0], [4.0]]);
    let short = Spline {
        start: 2.0,
        stop: 2.0,
        points,
    };
    check(number(Curve::Spline(short)), &[(0.0, 1.0), (2.0, 1.0)]);
    let keys = vec![key(0.0, [5.0]), key(1.0, [6.0])];
    let value = number(Curve::Linear(keys));
    check(
        &value,
        &[
            (f32::NAN, 5.0),
            (f32::NEG_INFINITY, 5.0),
            (f32::INFINITY, 6.0),
        ],
    );
    // An empty list, or a spline with too few points, is no curve.
    let rest = Some([7.0]);
    for curve in [
        Curve::Linear(vec![]),
        Curve::Spline(spline(Points::Whole(vec![[1.0]; 3]))),
    ] {
        let channel = Channel {
            rest,
            curve: Some(curve),
        };
        assert_eq!(channel.at(0.5), rest);
    }
}

#[test]
fn what_a_track_does_not_say_stays_as_the_node_has_it() {
    let own = Transform {
        scale: 3.0,
        translation: [1.0, 2.0, 3.0],
        ..Transform::default()
    };
    assert_eq!(TransformTrack::default().at(1.0).over(&own), own);
    let track = TransformTrack {
        translation: Channel {
            rest: Some([4.0, 5.0, 6.0]),
            curve: None,
        },
        rotation: Rotation {
            rest: Some([0.0, 0.0, 0.0, 9.0]),
            curve: None,
        },
        scale: Channel {
            rest: Some([9.0]),
            curve: Some(Curve::Linear(vec![key(0.0, [2.0])])),
        },
    };
    let place = track.at(1.0).over(&own);
    // Half a turn about Z, twice as large, then the move. A curve goes before the value without one.
    close(place.point([1.0, 0.0, 1.0]), [2.0, 5.0, 8.0]);

    // Three groups of angles without any key say as much as no curve.
    let empty = Rotation {
        curve: Some(Turning::Angles([None, None, None])),
        ..track.rotation.clone()
    };
    assert_eq!(empty.at(1.0), track.rotation.at(1.0));
}

#[test]
fn the_same_track_gives_these_bits_on_every_system() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let angles = [0.4_f32, -1.1, 2.3].map(|end| {
        Some(Curve::Tbc(vec![
            tbc_key(0.0, [0.1], [0.2, 0.3, -0.4]),
            tbc_key(0.7, [end], [-0.1, 0.5, 0.6]),
            tbc_key(1.9, [0.3], [0.0; 3]),
        ]))
    });
    let keys = vec![
        key(0.0, [0.9, 0.1, -0.2, 0.3]),
        key(1.3, [-0.2, 0.5, 0.6, 0.1]),
    ];
    let points = Points::Packed {
        offset: 0.13,
        half_range: 7.7,
        points: vec![
            [12, -3000, 77],
            [500, 9000, -12_345],
            [1, 2, 3],
            [30_000, 4, 5],
            [6, 7, 8],
        ],
    };
    let spline = Channel {
        rest: None,
        curve: Some(Curve::Spline(Spline {
            start: 0.0,
            stop: 1.7,
            points,
        })),
    };
    let mut bits = Vec::new();
    bits.extend(turn(Turning::Angles(angles))(0.9).map(f32::to_bits));
    bits.extend(turn(Turning::Linear(keys))(0.9).map(f32::to_bits));
    bits.extend(spline.at(0.9).unwrap().map(f32::to_bits));
    // Reckoned a second time with the usual functions of another language, they agree to the last digits.
    let expected = [
        0x3dba_94f4,
        0x3f17_fa9f,
        0x3cb0_2798,
        0x3f4c_9b76,
        0x3f12_296e,
        0xbeea_4d64,
        0xbf2e_62d8,
        0x3cc4_c3d3,
        0x400f_9b4a,
        0x3f12_4205,
        0xbef2_a8dd,
    ];
    assert_eq!(bits, expected, "{bits:#x?}");
}

#[test]
fn the_largest_numbers_of_a_track_give_a_value_that_is_a_number() {
    let most = [LARGEST, -LARGEST, LARGEST];
    let keys = [
        (0.0, LARGEST),
        (1.0, -LARGEST),
        (1.0, LARGEST),
        (2.0, -LARGEST),
    ];
    let tbc = keys.map(|(time, value)| tbc_key(time, [value], most));
    let hermite = keys.map(|(time, value)| TangentKey {
        time,
        value: [value],
        forward: [LARGEST],
        backward: [-LARGEST],
    });
    let angles = tbc.map(|key| TbcKey {
        value: [FRAC_PI_2],
        ..key
    });
    for step in 0_u8..=40 {
        let time = f32::from(step) / 20.0;
        for curve in [Curve::Tbc(tbc.to_vec()), Curve::Hermite(hermite.to_vec())] {
            assert!(number(curve)(time).is_finite());
        }
        let turning = Turning::Angles([
            Some(Curve::Tbc(tbc.to_vec())),
            None,
            Some(Curve::Tbc(angles.to_vec())),
        ]);
        assert!(turn(turning)(time).iter().all(|n| n.is_finite()));
    }
}

/// The numbers that the observation request `nif-turn-between-keys` expects.
#[test]
fn a_turn_of_the_third_kind_bends_at_a_key_where_its_speed_changes() {
    covers(&[ids::formats::meshes_and_images::NIF_TRACK_VALUES]);
    let keys = [(0.0, 0.0), (1.0, 60.0), (3.0, 90.0)];
    let keys = keys.map(|(time, degrees)| tbc_key(time, about_z(degrees), [0.0; 3]));
    let at = turn(Turning::Tbc(keys.to_vec()));
    // Only w and z move. From key to key they go by (-0.1340, 0.5) and by (-0.1589, 0.2071). In the middle of the two
    // pieces they are (1 - 0.0670 - 0.0045, 0.25 + 0.0330), and (0.8660 - 0.0795 - 0.0045, 0.5 + 0.1036 + 0.0330).
    for (time, w, z) in [(0.5, 0.928_470, 0.283_037), (2.0, 0.782_023, 0.636_591)] {
        let length = f32::hypot(w, z);
        close(at(time), [w / length, 0.0, 0.0, z / length]);
    }
}

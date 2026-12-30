// SPDX-License-Identifier: GPL-3.0-only

//! Somebody begins to fall who does not stand.

use super::*;

/// How far two places may be from each other, for what is lost in the digits.
const NEAR: f32 = 1e-3;

/// A bone at this place, turned about X so that what points up points along -Y then, and what points along Y points up.
fn on_the_back(at: [f32; 3]) -> Transform {
    let [x, y, z] = at;
    Transform {
        rotation: [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
        translation: [x, -z, y],
        ..Transform::default()
    }
}

/// Where a bone is at rest, and where it is of somebody who lies on his back so high over his place.
fn lies(name: &str, high: f32) -> Option<[Transform; 2]> {
    let (_, at) = UPRIGHT.iter().find(|(bone, _)| *bone == name)?;
    let rest = Transform {
        translation: *at,
        ..Transform::default()
    };
    let mut now = on_the_back(*at);
    now.translation[2] += high;
    Some([rest, now])
}

fn begun_in(limbs: &Limbs, posture: Option<&Posture>, at: [f32; 3]) -> Fallen {
    let mut fallen = Fallen::default();
    fallen.begin_in(limbs, &Stands::turned(at, 0.0), posture);
    fallen
}

#[test]
fn a_fall_begins_where_the_bones_are() {
    for size in [1.0, 2.0] {
        let limbs = Limbs::of(&nvsim_testkit::limbs(&UPRIGHT), size).unwrap();
        let posture = Posture::of(&limbs, size, |name| lies(name, 20.0)).unwrap();
        let at = [500.0, 300.0, 40.0];
        let [stood, lay] = [None, Some(&posture)].map(|posture| begun_in(&limbs, posture, at));
        let turn = parry3d::math::Rotation::from_rotation_x(std::f32::consts::FRAC_PI_2);
        for (stood, lay) in stood.parts.iter().zip(&lay.parts) {
            let [x, y, z] = stood.at;
            // Both count from the place where the person is.
            let wanted = Vector::new(x, -z, y + 20.0 * size);
            assert!(
                Vector::from_array(lay.at).distance(wanted) < NEAR,
                "{lay:?}"
            );
            let wanted = turn * parry3d::math::Rotation::from_array(stood.turn);
            let turned = parry3d::math::Rotation::from_array(lay.turn);
            assert!(turned.dot(wanted).abs() > 0.99999);
        }
    }
}

#[test]
fn who_stands_in_the_ground_in_the_file_is_no_higher_in_a_posture() {
    // The feet of this person are 9 units lower than the place, so the body is put up when it stands.
    let sunk = UPRIGHT.map(|(name, [x, y, z])| (name, [x, y, z - 9.0]));
    let limbs = Limbs::of(&limbs(&sunk), 1.0).unwrap();
    let stands = begun_in(&limbs, None, [0.0; 3]);
    let of = |high: f32| {
        let bone = |name: &str| {
            let rest = sunk.iter().find(|(bone, _)| *bone == name)?.1;
            let at = |translation| Transform {
                translation,
                ..Transform::default()
            };
            let [x, y, z] = rest;
            Some([at(rest), at([x, y, z + high])])
        };
        let posture = Posture::of(&limbs, 1.0, bone).unwrap();
        begun_in(&limbs, Some(&posture), [0.0; 3]).parts[0].at[2] - stands.parts[0].at[2]
    };
    // The same bones give the same place. On something high nothing is put up, and what hangs deeper stays there.
    assert!(of(0.0).abs() < NEAR);
    assert!((of(30.0) - (30.0 - limbs.sunk)).abs() < NEAR);
    assert!((of(-20.0) + 20.0).abs() < NEAR);
}

#[test]
fn a_bone_that_is_not_there_gives_no_posture() {
    let limbs = person();
    let without = |name: &str| (name != "Made Head").then(|| lies(name, 0.0)).flatten();
    assert_eq!(Posture::of(&limbs, 1.0, without), None);
    let nowhere = |name: &str| {
        let [rest, mut now] = lies(name, 0.0)?;
        now.translation[0] = f32::INFINITY;
        Some([rest, now])
    };
    assert_eq!(Posture::of(&limbs, 1.0, nowhere), None);
}

// SPDX-License-Identifier: GPL-3.0-only

//! Nothing but the fall itself and a push gives a body energy: what is put right after a step is no way that a part went.

use super::*;

/// Lets a body fall in every way and to every side, and says where it got energy.
fn falls(limbs: &Limbs, grounds: &[&str]) {
    let mut wrong = Vec::new();
    for (ground, world, at) in self::grounds() {
        if !(grounds.is_empty() || grounds.contains(&ground)) {
            continue;
        }
        let at = world
            .ground(at)
            .map_or(at, |z| [at[0], at[1], at[2].max(z)]);
        for (way, speed, hit) in ways() {
            for side in 0..4_u8 {
                let around = f32::from(side) * 1.6 + 0.3;
                let (sin, cos) = around.sin_cos();
                let turn = |[x, y, z]: [f32; 3]| [x * cos - y * sin, x * sin + y * cos, z];
                let push = turn(hit.push);
                let begins = Begins {
                    speed: turn(speed),
                    hit: Hit { push, ..hit },
                };
                let mut fallen = Fallen {
                    begins: Some(begins),
                    ..Fallen::default()
                };
                let stands = Stands::turned(at, around * 1.7);
                fallen.begin(limbs, &stands);
                fallen.finds_room(limbs, &stands, &world.solids(fallen.origin));
                let (_, worst) = fall(&world, limbs, &mut fallen, LONG);
                if worst.gained > LIFTED || worst.rose > ROSE {
                    wrong.push(format!("{way} on {ground}, side {side}: {worst:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_fall_of_a_person_gets_energy_from_nowhere() {
    falls(&person(), &["flat land", "a slope", "a table", "bumps"]);
}

#[test]
fn no_fall_of_a_person_between_blocks_gets_energy_from_nowhere() {
    falls(&person(), &["stairs", "a corner", "a floor of triangles"]);
}

#[test]
fn no_fall_of_a_hound_gets_energy_from_nowhere() {
    let hound = Limbs::of(&hound_limbs(), 1.0).unwrap();
    falls(&hound, &["flat land", "a slope", "stairs", "a corner"]);
}

#[test]
fn no_fall_of_a_robot_gets_energy_from_nowhere() {
    falls(&many_legs::robot(), &["flat land", "a slope", "a table"]);
}

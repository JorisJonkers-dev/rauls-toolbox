// SPDX-License-Identifier: GPL-3.0-only

//! A made-up person falls on made-up ground.

use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::joints::JointedBones;
use nvdata_nif::model::Transform;
use nvsim_testkit::{UPRIGHT, hound_limbs, limbs};

use super::limbs::{Limits, Range, Seen, cone_of, hinge, plane_of, twist_of};
use super::*;
use crate::testing::{World, block, crate_of_triangles, hull, land, shaped, shapes};
use crate::{Thing, seconds_per_tick};

mod energy;
mod game;
mod many_legs;
mod off;
mod posture;

/// By how much a joint may be out of its limits, as a sine: 17 degrees, for the moment of a hard hit.
const TURNED: f32 = 0.3;
/// How far the two parts of a joint may be from each other: 18 millimetres.
const OFF: f32 = 1.25;
/// How deep a ball may be in something. The person of these tests is 128 units tall.
const DEEP: f32 = 0.75;
/// How high all the energy that a body got from nowhere in a fall may lift it, in units: 14 millimetres. The rounds of a step
/// are exact only as long as a part turns by little in it, and a part that is put out of the ground is a little higher after it.
const LIFTED: f32 = 1.0;
/// The same for one tick.
const ROSE: f32 = 0.5;
/// Seven seconds. Most falls take three to five.
const LONG: usize = 420;

fn person() -> Limbs {
    Limbs::of(&limbs(&UPRIGHT), 1.0).unwrap()
}

fn begun(limbs: &Limbs, at: [f32; 3], speed: [f32; 3], hit: Hit) -> Fallen {
    let mut fallen = Fallen {
        begins: Some(Begins { speed, hit }),
        ..Fallen::default()
    };
    let stands = Stands::turned(at, 0.0);
    fallen.begin(limbs, &stands);
    fallen
}

#[test]
fn who_looks_at_a_place_is_turned_like_who_is_turned_by_the_angle() {
    let at = [500.0, -300.0, 20.0];
    for steps in -8_i16..=8 {
        let around = f32::from(steps) * std::f32::consts::FRAC_PI_8;
        let to = [
            at[0] + around.sin() * 90.0,
            at[1] + around.cos() * 90.0,
            400.0,
        ];
        let [turned, looks] = [Stands::turned(at, around), Stands::looking(at, to)]
            .map(|stands| parry3d::math::Rotation::from_array(stands.turn));
        assert!(
            turned.dot(looks).abs() > 0.99999,
            "{around}: {turned} {looks}"
        );
    }
    assert_eq!(
        Stands::looking(at, [500.0, -300.0, 90.0]),
        Stands::turned(at, 0.0)
    );
}

/// What is wrong with a body at its worst.
#[derive(Debug, Default, Clone, Copy)]
struct Worst {
    off: f32,
    turned: f32,
    deep: f32,
    /// How high the energy that the body got from nowhere would lift all of it: since its energy was the least, and within one
    /// tick.
    gained: f32,
    rose: f32,
}

impl Worst {
    fn see(&mut self, world: &World, limbs: &Limbs, fallen: &Fallen) {
        let place = |part: usize, at: Vector| {
            let part = &fallen.parts[part];
            let turn = parry3d::math::Rotation::from_array(part.turn);
            (Vector::from_array(part.at) + turn * at, turn)
        };
        for joint in &limbs.joints {
            let [one, other] = joint.ends.map(|end| place(end.part, end.at));
            self.off = self.off.max(one.0.distance(other.0));
            let [first, second] =
                [(one.1, joint.ends[0]), (other.1, joint.ends[1])].map(|(turn, end)| Seen {
                    along: turn * end.along,
                    across: turn * end.across,
                });
            let beyond = |range: &Range, at| range.beyond(at).abs();
            let turned = match &joint.limits {
                Limits::Free => 0.0,
                Limits::Hinge(range) => {
                    let askew = first.along.cross(second.along).length();
                    let range = range.as_ref();
                    askew.max(range.map_or(0.0, |range| beyond(range, hinge(&first, &second))))
                }
                Limits::Ragdoll { cone, plane, twist } => beyond(cone, cone_of(&first, &second))
                    .max(beyond(plane, plane_of(&first, &second)))
                    .max(beyond(twist, twist_of(&first, &second))),
            };
            self.turned = self.turned.max(turned);
        }
        let solids = world.solids(fallen.origin);
        for (number, limb) in limbs.parts.iter().enumerate() {
            for ball in &limb.balls {
                let (at, _) = place(number, ball.at);
                let mut pieces = Vec::new();
                let reach = Vector::splat(100.0);
                let area = parry3d::bounding_volume::Aabb::new(at - reach, at + reach);
                for solids in &solids {
                    solids.near(fallen.origin, &area, &mut pieces);
                }
                for piece in &pieces {
                    let face = touch::Face::of(piece);
                    let beside = touch::Beside::of(piece, &face, at);
                    if let Some(touch) = beside.touch(at, at, ball.radius) {
                        self.deep = self.deep.max(touch.deep);
                    }
                }
            }
        }
    }
}

/// Lets a body fall for so many ticks or until it rests, and says after how many it did and what was the worst on the way.
fn fall(world: &World, limbs: &Limbs, fallen: &mut Fallen, ticks: usize) -> (usize, Worst) {
    let mut worst = Worst::default();
    let [mut least, mut before] = [f32::MAX; 2];
    for tick in 1..=ticks {
        let solids = world.solids(fallen.origin);
        fall_on(fallen, limbs, &world.rules, seconds_per_tick(), &solids);
        worst.see(world, limbs, fallen);
        let now = fallen.energy(limbs, &world.rules);
        least = least.min(now);
        worst.gained = worst.gained.max(now - least);
        worst.rose = worst.rose.max(now - before);
        before = now;
        if fallen.rests {
            return (tick, worst);
        }
    }
    (ticks, worst)
}

/// Where the parts are in the world.
fn places(fallen: &Fallen) -> Vec<Vector> {
    let origin = Vector::from_array(fallen.origin);
    let parts = fallen.parts.iter();
    parts
        .map(|part| origin + Vector::from_array(part.at))
        .collect()
}

fn is_sound(worst: &Worst) -> bool {
    let whole = worst.off <= OFF && worst.turned <= TURNED && worst.deep <= DEEP;
    whole && worst.gained <= LIFTED && worst.rose <= ROSE
}

/// The grounds of these tests, with the place where somebody stands on each.
fn grounds() -> Vec<(&'static str, World, [f32; 3])> {
    let stairs = |step: u16| {
        let [low, high] = [step, step + 1].map(|step| f32::from(step) * 16.0);
        block(
            1 + u32::from(step),
            [1000.0, 1000.0 + low * 1.5, 0.0],
            [1200.0, 1024.0 + low * 1.5, 256.0 - high],
        )
    };
    let corner = [
        block(1, [1030.0, 900.0, 0.0], [1050.0, 1200.0, 200.0]),
        block(2, [900.0, 1030.0, 0.0], [1200.0, 1050.0, 200.0]),
    ];
    let floor = shapes(&[crate_of_triangles(
        [-800.0, -800.0, -10.0],
        [800.0, 800.0, 0.0],
    )]);
    let table = shapes(&[hull([-40.0, -25.0, 0.0], [40.0, 25.0, 35.0])]);
    vec![
        ("flat land", World::flat(&[]), [1000.0, 1000.0, 0.0]),
        (
            "a slope",
            // 27 degrees.
            World::new(Some(land(|x, _| f32::from(x) * 64.0)), &[]),
            [2048.0, 2000.0, 0.0],
        ),
        (
            "stairs",
            World::flat(&(0..15).map(stairs).collect::<Vec<Thing>>()),
            [1100.0, 1012.0, 240.0],
        ),
        ("a corner", World::flat(&corner), [1010.0, 1010.0, 0.0]),
        (
            "a floor of triangles",
            World::new(
                None,
                &[shaped(1, [1000.0, 1000.0, 50.0], [0.0, 1.0], &floor)],
            ),
            [1000.0, 1000.0, 50.0],
        ),
        (
            "a table",
            World::flat(&[shaped(1, [1000.0, 1050.0, 0.0], [0.3, 1.0], &table)]),
            [1000.0, 1000.0, 0.0],
        ),
        (
            "bumps",
            World::new(
                Some(land(|x, y| f32::from((x * 7 + y * 5) % 4) * 24.0)),
                &[],
            ),
            [1990.0, 2040.0, 0.0],
        ),
    ]
}

/// How somebody falls: how fast they were, and what hits them.
fn ways() -> [(&'static str, [f32; 3], Hit); 4] {
    let hit = |push, place| Hit { push, place };
    [
        ("lets go", [0.0; 3], Hit::default()),
        ("runs", [0.0, 350.0, 0.0], Hit::default()),
        (
            "is hit in the chest",
            [0.0; 3],
            hit([0.0, -12_000.0, 0.0], Some([1000.0, 1010.0, 90.0])),
        ),
        (
            "is thrown",
            [100.0, 0.0, 0.0],
            hit([8000.0, 16_000.0, 20_000.0], None),
        ),
    ]
}

/// Lets a body fall in every way on these grounds. It lies in the end, so nothing of it is as high as `high` over its lowest
/// part.
fn rests(limbs: &Limbs, high: f32, grounds: &[&str]) {
    let mut wrong = Vec::new();
    let chosen = |ground: &str| grounds.is_empty() || grounds.contains(&ground);
    for (ground, world, at) in self::grounds()
        .into_iter()
        .filter(|(name, ..)| chosen(name))
    {
        let at = world
            .ground(at)
            .map_or(at, |z| [at[0], at[1], at[2].max(z)]);
        for (way, speed, hit) in ways() {
            let mut fallen = begun(limbs, at, speed, hit);
            let solids = world.solids(fallen.origin);
            fallen.finds_room(limbs, &Stands::turned(at, 0.0), &solids);
            let (ticks, worst) = fall(&world, limbs, &mut fallen, 2 * LONG);
            assert!(fallen.rests, "{way} on {ground}: {fallen:?}");
            if !is_sound(&worst) || ticks > LONG {
                wrong.push(format!("{way} on {ground} for {ticks} ticks: {worst:?}"));
            }
            // It lies. On stairs and on a slope that is not level.
            let up = |fallen: &Fallen| {
                let places = places(fallen);
                let up = places.iter().map(|at| at.z);
                let [low, high] = [
                    up.clone().fold(f32::MAX, f32::min),
                    up.fold(f32::MIN, f32::max),
                ];
                high - low
            };
            assert!(up(&fallen) < high, "{way} on {ground}: {}", up(&fallen));
            let before = fallen.clone();
            fall(&world, limbs, &mut fallen, LONG);
            assert_eq!(fallen, before, "{way} on {ground}");
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_person_comes_to_rest_everywhere_and_stays_in_one_piece() {
    rests(&person(), 75.0, &[]);
}

#[test]
fn a_hound_comes_to_rest_everywhere_and_stays_in_one_piece() {
    let hound = Limbs::of(&hound_limbs(), 1.0).unwrap();
    rests(
        &hound,
        45.0,
        &["flat land", "a slope", "stairs", "a corner"],
    );
}

/// A hound is longer than the post that it is for the mover, so its head can be in a wall, or through a thin one.
#[test]
fn a_body_that_begins_in_a_wall_is_put_beside_it() {
    let hound = Limbs::of(&hound_limbs(), 1.0).unwrap();
    let at = [1000.0, 1000.0, 0.0];
    let thin = shapes(&[crate_of_triangles([-200.0, 0.0, 0.0], [200.0, 1.0, 200.0])]);
    for wall in [
        block(1, [800.0, 1019.0, 0.0], [1200.0, 1100.0, 200.0]),
        shaped(1, [1000.0, 1019.0, 0.0], [0.0, 1.0], &thin),
    ] {
        let world = World::flat(&[wall]);
        let mut fallen = begun(&hound, at, [0.0; 3], Hit::default());
        let highest = |fallen: &Fallen| {
            let north = places(fallen).into_iter().map(|at| at.y);
            north.fold(f32::MIN, f32::max)
        };
        assert!(highest(&fallen) > 1025.0);
        let solids = world.solids(fallen.origin);
        fallen.finds_room(&hound, &Stands::turned(at, 0.0), &solids);
        assert!(highest(&fallen) < 1016.0, "{}", highest(&fallen));
        let (_, worst) = fall(&world, &hound, &mut fallen, LONG);
        assert!(fallen.rests && is_sound(&worst), "{worst:?}");
        assert!(highest(&fallen) < 1016.0, "{}", highest(&fallen));
    }
}

/// Some skeletons have their feet under the place where they stand. Such a body begins higher, and nothing shoots it up.
#[test]
fn whoever_has_the_feet_in_the_ground_is_not_shot_up() {
    let sunk = UPRIGHT.map(|(name, [x, y, z])| (name, [x, y, z - 9.0]));
    let limbs = Limbs::of(&limbs(&sunk), 1.0).unwrap();
    let world = World::flat(&[]);
    let mut fallen = begun(&limbs, [1000.0, 1000.0, 0.0], [0.0; 3], Hit::default());
    let highest = |fallen: &Fallen| {
        let up = places(fallen).into_iter().map(|at| at.z);
        up.fold(f32::MIN, f32::max)
    };
    let stood = highest(&fallen);
    for _ in 0..LONG {
        let (_, worst) = fall(&world, &limbs, &mut fallen, 1);
        assert!(worst.deep <= DEEP, "{worst:?}");
        let highest = highest(&fallen);
        assert!(highest < stood + 2.0, "{highest} {stood}");
    }
    assert!(fallen.rests);
}

/// A skeleton whose file has no bodies: all of it is one box, and that tips over.
#[test]
fn whoever_has_only_one_body_tips_over_and_lies() {
    let figure = Figure {
        nodes: UPRIGHT
            .iter()
            .map(|(name, at)| Node {
                name: (*name).to_owned(),
                parent: None,
                transform: Transform {
                    translation: *at,
                    ..Transform::default()
                },
                hidden: false,
            })
            .collect(),
        ..Figure::default()
    };
    let stiff = Limbs::of(&JointedBones::default().or_one_for_all(&figure), 1.0).unwrap();
    assert_eq!(stiff.parts.len(), 1);
    let world = World::flat(&[]);
    let mut fallen = begun(&stiff, [1000.0, 1000.0, 0.0], [0.0; 3], Hit::default());
    let stood = places(&fallen)[0].z;
    let (ticks, worst) = fall(&world, &stiff, &mut fallen, LONG);
    assert!(fallen.rests && is_sound(&worst), "{ticks} {worst:?}");
    let lies = places(&fallen)[0].z;
    assert!(stood > 50.0 && lies < 15.0, "{stood} {lies}");
}

/// Nothing is known of how large its parts are, so each of them is a small ball. They fall and lie like all others.
#[test]
fn a_body_without_shapes_falls_too() {
    let mut bones = limbs(&UPRIGHT);
    for bone in &mut bones.bones {
        bone.shapes.clear();
    }
    let bare = Limbs::of(&bones, 1.0).unwrap();
    assert!(bare.parts.iter().all(|part| part.balls.len() == 1));
    let world = World::flat(&[]);
    let mut fallen = begun(&bare, [1000.0, 1000.0, 0.0], [0.0; 3], Hit::default());
    let (ticks, worst) = fall(&world, &bare, &mut fallen, LONG);
    assert!(fallen.rests && is_sound(&worst), "{ticks} {worst:?}");
}

/// Nothing can move a body of 0 kilograms, so a skeleton of nothing else has no limbs. One among others falls with them.
#[test]
fn a_skeleton_that_nothing_can_move_has_no_limbs() {
    let mut bones = limbs(&UPRIGHT);
    let parts = bones.bones.len();
    bones.bones[0].mass = 0.0;
    assert_eq!(Limbs::of(&bones, 1.0).unwrap().parts.len(), parts);
    for bone in &mut bones.bones {
        bone.mass = 0.0;
    }
    assert_eq!(Limbs::of(&bones, 1.0), None);
}

/// The chest is hit from the front: it goes back before the feet do, and the whole body gets no more than the push.
#[test]
fn a_push_moves_the_part_that_it_hits_the_most() {
    let (limbs, world) = (person(), World::flat(&[]));
    let push = [0.0, -12_000.0, 0.0];
    let whole = |fallen: &Fallen| {
        let parts = fallen.parts.iter().zip(&limbs.parts);
        parts
            .map(|(part, limb)| part.speed[1] / limb.light)
            .sum::<f32>()
    };
    let hit = |place, times| {
        let hit = Hit { push, place };
        let mut fallen = begun(&limbs, [1000.0, 1000.0, 400.0], [0.0; 3], hit);
        let begins = fallen.begins.take().unwrap();
        super::push(&mut fallen, &limbs, &begins.hit, times);
        fallen
    };
    let nearest = |fallen: &Fallen| {
        let slowest = fallen.parts.iter().enumerate();
        slowest
            .min_by(|(_, one), (_, other)| one.speed[1].total_cmp(&other.speed[1]))
            .unwrap()
            .0
    };
    let chest = hit(Some([1000.0, 1010.0, 490.0]), 1.0);
    assert_eq!(nearest(&chest), 2);
    assert!((whole(&chest) + 12_000.0).abs() < 1.0, "{}", whole(&chest));
    let foot = hit(Some([992.0, 1010.0, 405.0]), 1.0);
    assert!(places(&foot)[nearest(&foot)].z < 420.0);
    assert!((whole(&foot) + 12_000.0).abs() < 1.0, "{}", whole(&foot));
    // The number of the rules makes every push harder.
    let harder = hit(Some([992.0, 1010.0, 405.0]), 2.5);
    assert!(
        (whole(&harder) + 30_000.0).abs() < 2.0,
        "{}",
        whole(&harder)
    );
    let all = hit(None, 1.0);
    let bits = |part: &Part| part.speed.map(f32::to_bits);
    assert!(
        all.parts
            .iter()
            .all(|part| bits(part) == bits(&all.parts[0]))
    );

    // The chest is ahead of the feet a quarter of a second later, by half the length of a leg.
    let mut fallen = begun(
        &limbs,
        [1000.0, 1000.0, 400.0],
        [0.0; 3],
        Hit {
            push,
            place: Some([1000.0, 1010.0, 490.0]),
        },
    );
    fall(&world, &limbs, &mut fallen, 15);
    let places = places(&fallen);
    let feet = places
        .iter()
        .map(|at| (at.z, at.y))
        .min_by(|one, other| one.0.total_cmp(&other.0))
        .unwrap()
        .1;
    assert!(places[2].y < feet - 20.0, "{places:?}");
}

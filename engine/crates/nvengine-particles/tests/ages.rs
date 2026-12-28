// SPDX-License-Identifier: GPL-3.0-only

//! A camp fire at five ages, without a graphics card, and that the way to an age does not matter.

#[allow(dead_code, reason = "each test uses some of them")]
mod effects;

use std::sync::Arc;

use nvdata_nif::motion::{Channel, Curve, Key, Movement};
use nvdata_nif::particles::{
    Controller, Driven, Drives, EmitterShape, ModifierKind, Particles, Spawn, SystemKind,
};
use nvdata_nif::surface::Timing;
use nvengine_particles::{Particle, Rule, Run, bounds};

fn run(particles: &Particles, number: usize, seed: u64) -> Run {
    Run::new(Arc::new(Rule::of(particles, number).unwrap()), seed)
}

fn seen(run: &mut Run) -> Vec<Particle> {
    let mut all = Vec::new();
    run.particles([0.0; 3], &mut all);
    all
}

/// The particles of a system at an age, with nothing known of any other.
fn at(particles: &Particles, number: usize, seed: u64, age: f64, share: f32) -> Vec<Particle> {
    let mut run = run(particles, number, seed);
    run.go(age, share);
    seen(&mut run)
}

/// How many particles there are at an age, and the box around them.
struct Expected(f64, usize, [[f32; 3]; 2]);

fn compare(number: usize, expected: &[Expected]) {
    let fire = effects::camp_fire();
    assert_eq!(at(&fire, number, 7, 0.0, 1.0), []);
    for Expected(age, count, corners) in expected {
        let all = at(&fire, number, 7, *age, 1.0);
        assert_eq!(all.len(), *count, "at {age}");
        let bounds = bounds(&all).unwrap();
        for (is, expected) in bounds.iter().flatten().zip(corners.iter().flatten()) {
            assert!((is - expected).abs() < 0.01, "at {age}: {bounds:?}");
        }
    }
}

#[test]
fn the_flames_of_a_camp_fire_stay_over_the_hearth() {
    compare(
        0,
        &[
            Expected(0.5, 27, [[-34.50, -36.38, -11.13], [40.02, 41.75, 64.51]]),
            Expected(2.0, 40, [[-36.00, -34.78, -9.77], [33.42, 40.09, 76.28]]),
            Expected(8.0, 42, [[-34.64, -39.85, -12.68], [38.25, 30.67, 105.06]]),
            Expected(
                3600.0,
                40,
                [[-31.07, -38.94, -12.72], [42.44, 32.06, 95.03]],
            ),
        ],
    );
}

#[test]
fn its_smoke_rises_and_gets_wider() {
    compare(
        1,
        &[
            Expected(0.5, 4, [[-22.46, -22.24, 47.93], [15.88, 16.33, 97.36]]),
            Expected(2.0, 18, [[-38.33, -45.61, 50.30], [36.09, 44.77, 191.40]]),
            Expected(
                8.0,
                60,
                [[-141.97, -193.43, 48.21], [100.35, 203.98, 596.08]],
            ),
            Expected(
                3600.0,
                55,
                [[-151.01, -107.41, 48.97], [137.83, 109.97, 513.51]],
            ),
        ],
    );
}

/// Every system of the camp fire with something more: one whose rate rises and falls, and one that begins anew.
fn many() -> Particles {
    let mut fire = effects::camp_fire();
    let key = |time, value| Key {
        time,
        value: [value],
    };
    let rising = Movement::Number(Channel {
        rest: None,
        curve: Some(Curve::Linear(vec![
            key(0.0, 0.0),
            key(1.0, 60.0),
            key(3.0, 5.0),
        ])),
    });
    let timing = Timing {
        start: Some(0.0),
        stop: Some(3.0),
        ..Timing::default()
    };
    if let Drives::Births { rate, .. } = &mut fire.systems[0].controllers[0].drives {
        *rate = Some(rising);
    }
    fire.systems[0].controllers[0].timing = timing;
    fire.systems[2].controllers.push(Controller {
        timing: Timing {
            stop: Some(5.0),
            ..timing
        },
        drives: Drives::Reset,
    });
    // Each puff of smoke leaves two smaller ones.
    let spawn = Spawn {
        generations: 2,
        share: 0.5,
        least: 1,
        most: 2,
        speed_variation: 0.5,
        direction_variation: 0.5,
        life: 1.0,
        life_variation: 0.5,
    };
    let smoke = &mut fire.systems[1];
    let modifiers = &mut smoke.modifiers;
    let mut last = modifiers[0].clone();
    modifiers[0].kind = ModifierKind::AgeAndDeath {
        spawns: true,
        spawner: Some(modifiers.len()),
    };
    "Spawn".clone_into(&mut last.name);
    last.kind = ModifierKind::Spawn(spawn);
    modifiers.push(last);
    smoke.listed = modifiers.len();
    fire
}

#[test]
fn whoever_looks_at_every_frame_sees_what_one_sees_who_comes_late() {
    let all = many();
    for number in 0..all.systems.len() {
        let mut watched = run(&all, number, 5);
        let mut age = 0.0;
        for frame in 0_u32..700 {
            // Frames of different lengths, and one long stop.
            age += [0.016, 0.033, 0.007, 0.0][frame as usize % 4];
            age += if frame == 350 { 20.0 } else { 0.0 };
            watched.go(age, 1.0);
            if frame % 70 == 69 {
                let seen = seen(&mut watched);
                assert!(!seen.is_empty(), "system {number} at {age}");
                assert_eq!(
                    seen,
                    at(&all, number, 5, age, 1.0),
                    "system {number} at {age}"
                );
            }
        }
        // Back to an age that is over.
        watched.go(3.0, 1.0);
        assert_eq!(seen(&mut watched), at(&all, number, 5, 3.0, 1.0));
    }
}

#[test]
fn no_particle_is_larger_than_the_rule_says() {
    let all = many();
    for number in 0..all.systems.len() {
        let rule = Rule::of(&all, number).unwrap();
        let ages = (1..40).map(|age| f64::from(age) * 0.25);
        let sizes = ages.flat_map(|age| at(&all, number, 5, age, 1.0));
        let seen = sizes.map(|one| one.size).fold(0.0, f32::max);
        let largest = rule.largest();
        assert!(seen > 0.0 && seen <= largest, "{number}: {seen}, {largest}");
        // And it says not much more, but for one with a trail.
        assert!(
            largest <= seen * 1.5 || largest.is_infinite(),
            "{number}: {seen}, {largest}"
        );
    }
    // How large a controller makes it is not known for every moment, so there is no limit then.
    let mut driven = all;
    let mut emitters = driven.systems[0].modifiers.iter();
    let emitter = emitters.find(|one| matches!(one.kind, ModifierKind::Emitter(_)));
    let modifier = emitter.unwrap().name.clone();
    driven.systems[0].controllers.push(Controller {
        timing: Timing {
            flags: 1 << 3,
            ..Timing::default()
        },
        drives: Drives::Number {
            modifier,
            number: Driven::Radius,
            movement: Some(Movement::Number(Channel {
                rest: Some([1.0]),
                curve: None,
            })),
        },
    });
    assert!(Rule::of(&driven, 0).unwrap().largest().is_infinite());
}

#[test]
fn a_smaller_share_has_some_of_the_same_particles() {
    let all = many();
    for number in 0..all.systems.len() {
        let whole = at(&all, number, 5, 9.0, 1.0);
        let half = at(&all, number, 5, 9.0, 0.5);
        assert!(half.iter().all(|one| whole.contains(one)));
        let expected = whole.len() / 4..=whole.len() * 3 / 4;
        assert!(
            expected.contains(&half.len()),
            "{} of {}",
            half.len(),
            whole.len()
        );
        assert_eq!(at(&all, number, 5, 9.0, 0.0), []);
        // The share goes down and up again while somebody looks.
        let mut watched = run(&all, number, 5);
        for (age, share) in [(8.0, 1.0), (8.5, 0.25), (8.8, 0.25), (9.0, 0.5)] {
            watched.go(age, share);
        }
        assert_eq!(seen(&mut watched), half, "system {number}");
    }
}

#[test]
fn two_fires_burn_differently_and_the_same_one_alike() {
    let fire = effects::camp_fire();
    let at = |seed| at(&fire, 0, seed, 4.0, 1.0);
    assert_eq!(at(1), at(1));
    assert_ne!(at(1), at(2));
}

#[test]
fn there_are_never_more_than_the_file_allows() {
    let mut fire = many();
    for (number, most) in [(0, 9), (1, 12), (2, 5)] {
        fire.systems[number].data.as_mut().unwrap().most = most;
        let rule = Rule::of(&fire, number).unwrap();
        assert!(rule.most() <= u32::from(most));
        let mut run = Run::new(Arc::new(rule), 3);
        let mut largest = 0;
        for tenth in 0..400 {
            run.go(f64::from(tenth) * 0.1, 1.0);
            largest = largest.max(seen(&mut run).len());
        }
        assert!(
            (1..=usize::from(most)).contains(&largest),
            "system {number}: {largest}"
        );
    }
}

#[test]
fn the_wind_takes_the_smoke_and_not_the_flames() {
    let fire = effects::camp_fire();
    let middle = |number: usize, wind: [f32; 3]| {
        let mut run = run(&fire, number, 7);
        run.go(8.0, 1.0);
        let mut all = Vec::new();
        run.particles(wind, &mut all);
        let [from, to] = bounds(&all).unwrap();
        f32::midpoint(from[0], to[0])
    };
    let wind = [100.0, 0.0, 0.0];
    assert_eq!(middle(0, wind), middle(0, [0.0; 3]));
    assert!(middle(1, wind) > middle(1, [0.0; 3]) + 50.0);
}

#[test]
fn sparks_have_a_trail_behind_them_and_flames_have_a_picture() {
    let fire = effects::camp_fire();
    let rule = Rule::of(&fire, 2).unwrap();
    assert_eq!(rule.kind(), SystemKind::Strips);
    let sparks = at(&fire, 2, 7, 2.0, 1.0);
    assert!(sparks.iter().any(|one| one.trail[2] < -5.0));
    let rule = Rule::of(&fire, 0).unwrap();
    assert_eq!(rule.pictures()[3], [0.5, 0.5, 0.5, 0.5]);
    let flames = at(&fire, 0, 7, 2.0, 1.0);
    for picture in 0..4 {
        assert!(flames.iter().any(|one| one.picture == picture), "{picture}");
    }
}

#[test]
fn a_file_that_makes_no_sense_makes_no_trouble() {
    let bad = [
        f32::NAN,
        f32::INFINITY,
        f32::MAX,
        -f32::MAX,
        -1.0,
        0.0,
        1e30,
    ];
    for number in bad {
        let mut fire = many();
        let system = &mut fire.systems[1];
        system.scale_everything(number);
        for age in [0.0, 1.0, 1e9, f64::NAN, f64::INFINITY] {
            let all = at(&fire, 1, 1, age, 1.0);
            assert!(all.len() <= 200);
            let is_sound = |one: &Particle| one.size.is_finite() && one.place[0].is_finite();
            assert!(all.iter().all(is_sound), "{number} at {age}");
        }
    }
    assert_eq!(Rule::of(&effects::camp_fire(), 9), None);
}

trait Broken {
    /// Puts this number everywhere where a file has one.
    fn scale_everything(&mut self, number: f32);
}

impl Broken for nvdata_nif::particles::System {
    fn scale_everything(&mut self, number: f32) {
        for modifier in &mut self.modifiers {
            match &mut modifier.kind {
                ModifierKind::Emitter(emitter) => {
                    emitter.life = number;
                    emitter.speed = number;
                    emitter.radius = number;
                    emitter.declination = number;
                    emitter.shape = EmitterShape::Ball {
                        object: None,
                        radius: number,
                    };
                }
                ModifierKind::Gravity {
                    strength, decay, ..
                } => (*strength, *decay) = (number, number),
                ModifierKind::Scale { scales } => scales.fill(number),
                ModifierKind::Spawn(spawn) => {
                    (spawn.life, spawn.most, spawn.generations) = (number, u16::MAX, u16::MAX);
                }
                _ => {}
            }
        }
        self.controllers[0].timing.frequency = number;
    }
}

/// The box of a system has its particles, also those of seeds and ages that nobody looked at for it.
#[test]
fn the_box_of_a_system_has_its_particles_at_every_age() {
    let few = effects::file(&[(effects::dust([300.0, 200.0, 100.0], 0.5), 0.0)]);
    let fire = effects::camp_fire();
    let systems = [(&fire, 0), (&fire, 1), (&fire, 2), (&few, 0)];
    for (file, number) in systems {
        let rule = Arc::new(Rule::of(file, number).unwrap());
        let [from, to] = rule.reach().unwrap();
        let (mut all, mut outside) = (0, 0);
        for seed in 1..20 {
            let mut run = Run::new(Arc::clone(&rule), seed);
            for age in [0.3, 1.7, 9.0, 120.0, 3600.5] {
                run.go(age, 1.0);
                for one in seen(&mut run) {
                    let is_in =
                        (0..3).all(|axis| (from[axis]..to[axis]).contains(&one.place[axis]));
                    all += 1;
                    outside += i32::from(!is_in);
                }
            }
        }
        assert!(
            all > 30 && outside * 200 <= all,
            "{number}: {outside} of {all}"
        );
        // It is no larger than it has to be.
        let mut run = Run::new(Arc::clone(&rule), 1);
        run.go(120.0, 1.0);
        let now = bounds(&seen(&mut run)).unwrap();
        let sides =
            |[from, to]: [[f32; 3]; 2]| (0..3).map(|axis| to[axis] - from[axis]).sum::<f32>();
        if number != 0 || all > 1000 {
            assert!(
                sides([from, to]) < 3.0 * sides(now),
                "{number}: {from:?} {to:?}"
            );
        }
    }
}

/// What the wind takes along at most is known without looking at a particle.
#[test]
fn the_wind_takes_nothing_farther_than_it_is_said_to() {
    let fire = effects::camp_fire();
    let rule = Arc::new(Rule::of(&fire, 1).unwrap());
    let wind = [300.0, -100.0, 0.0];
    let way = rule.carried(wind);
    let mut run = Run::new(Arc::clone(&rule), 5);
    run.go(60.0, 1.0);
    let still = seen(&mut run);
    let mut blown = Vec::new();
    run.particles(wind, &mut blown);
    let mut farthest = 0.0_f32;
    for (still, blown) in still.iter().zip(&blown) {
        for axis in 0..3 {
            let went = blown.place[axis] - still.place[axis];
            assert!(went.abs() <= way[axis].abs() + 0.01, "{went} of {way:?}");
        }
        farthest = farthest.max(blown.place[0] - still.place[0]);
    }
    assert!(farthest > way[0] * 0.5, "{farthest} of {way:?}");
}

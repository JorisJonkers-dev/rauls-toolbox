// SPDX-License-Identifier: GPL-3.0-only

//! What somebody fell off holds them and never pushes them.

use nvsim_core::DomainSection as _;
use nvsim_save::{SaveError, SaveFile, SaveHeader, SaveSection as _, Section, SessionKeys};
use nvsim_testkit::Plugins;

use super::game::{Game, told};
use super::*;
use crate::stores::fallen::{FALLEN, fall as fall_down};
use crate::testing::{id, stores};

/// The number of the seat in these tests, and how high it is.
const SEAT: u32 = 2;
const HIGH: f32 = 30.0;
/// How far the feet are in it at first.
const IN_IT: f32 = 4.0;

/// Somebody who stands in the seat, and falls off this thing.
fn stands_in_the_seat(thing: Option<u32>) -> (World, Limbs, Fallen) {
    let seat = block(SEAT, [900.0, 900.0, 0.0], [1100.0, 1100.0, HIGH]);
    let limbs = person();
    let at = [1000.0, 1000.0, HIGH - IN_IT];
    let mut fallen = begun(&limbs, at, [0.0; 3], Hit::default());
    fallen.off = thing.map(id);
    (World::flat(&[seat]), limbs, fallen)
}

/// How high the lowest point of a body is.
fn low(limbs: &Limbs, fallen: &Fallen) -> f32 {
    let parts = places(fallen).into_iter().zip(&fallen.parts);
    let bottoms = parts.zip(&limbs.parts).flat_map(|((at, part), limb)| {
        let turn = parry3d::math::Rotation::from_array(part.turn);
        let bottom = move |ball: &limbs::Ball| (at + turn * ball.at).z - ball.radius;
        limb.balls.iter().map(bottom)
    });
    bottoms.fold(f32::MAX, f32::min)
}

#[test]
fn what_somebody_falls_off_holds_them_and_never_pushes_them() {
    let (world, limbs, mut fallen) = stands_in_the_seat(Some(SEAT));
    let tick = |fallen: &mut Fallen| {
        let solids = world.solids(fallen.origin);
        fall_on(
            fallen,
            &limbs,
            &Rules::default(),
            seconds_per_tick(),
            &solids,
        );
    };
    let begins = (low(&limbs, &fallen), places(&fallen)[0].z);
    for number in 0..LONG {
        tick(&mut fallen);
        let hip = places(&fallen)[0].z;
        assert!(hip < begins.1 + 0.01, "{number}: the hip is at {hip}");
        // It is held where it touches the seat, but for what the solver leaves over.
        let low = low(&limbs, &fallen);
        assert!(
            low > begins.0 - DEEP,
            "{number}: {low}, and it was {}",
            begins.0
        );
    }
    assert!(fallen.rests && fallen.off == Some(id(SEAT)));

    // Any other thing brings a body out at once.
    let (_, _, mut other) = stands_in_the_seat(None);
    for _ in 0..5 {
        tick(&mut other);
    }
    assert!(low(&limbs, &other) > begins.0 + 3.0);
}

#[test]
fn only_the_thing_that_somebody_fell_off_is_another_one() {
    let [plain, other] = [None, Some(SEAT + 1)].map(|thing| {
        let (world, limbs, mut fallen) = stands_in_the_seat(thing);
        for _ in 0..60 {
            let solids = world.solids(fallen.origin);
            fall_on(
                &mut fallen,
                &limbs,
                &Rules::default(),
                seconds_per_tick(),
                &solids,
            );
        }
        fallen
    });
    assert_eq!(plain.parts, other.parts);
}

/// The section of a save with these bodies, read with these plugins.
fn read(version: u32, bytes: &[u8], keys: SessionKeys<'_>) -> Result<FallenSection, SaveError> {
    let mut file = SaveFile::new(SaveHeader::new(Vec::new(), 7));
    file.insert(Section::new(FallenSection::ID, version, bytes.to_vec()));
    file.get::<FallenSection>(&keys).map(Option::unwrap)
}

#[test]
fn a_save_knows_what_somebody_fell_off_and_an_older_one_does_not() {
    let (world, _, _) = stands_in_the_seat(None);
    let mut told = told(world, [1000.0, 1000.0, HIGH - IN_IT]);
    told.on = Some(On {
        thing: id(SEAT),
        posture: None,
    });
    let mut game = Game::new(&told);
    game.change(|change| fall_down(change, id(1), Hit::default()))
        .unwrap();
    game.go(10);
    assert_eq!(game.body().off, Some(id(SEAT)));
    let plugins = Plugins::new(&[("Base.esm", &[][..], &[][..])]);
    let keys = SessionKeys::new(plugins.order());
    let bytes = |game: &Game<'_>| {
        let section = FallenSection::of(&game.stores, &keys, FallenSection::default()).unwrap();
        let mut file = SaveFile::new(SaveHeader::new(Vec::new(), 7));
        file.put::<FallenSection>(&section, &keys).unwrap();
        file.section(&FallenSection::ID).unwrap().body().to_vec()
    };
    let loaded = |version, bytes: &[u8]| {
        let mut loaded = Game::new(&told);
        let section = read(version, bytes, keys).unwrap();
        let asleep = section.restore(&mut loaded.stores, &keys);
        assert_eq!(asleep, FallenSection::default());
        loaded.tick = game.tick;
        loaded
    };
    let mut same = loaded(FallenSection::VERSION, &bytes(&game));
    assert_eq!(same.body(), game.body());

    // Without that thing the body ends with a "no", and version 1 did not even have that.
    let mut without = Game::new(&told);
    without.stores = stores();
    let body = Fallen {
        off: None,
        ..game.body().clone()
    };
    without.change(|change| change.write(FALLEN).insert(id(1), body));
    let new = bytes(&without);
    let (no, old) = new.split_last().unwrap();
    assert_eq!(*no, 0);
    assert_eq!(loaded(1, old).body(), without.body());
    assert!(read(1, &new, keys).is_err() && read(FallenSection::VERSION, old, keys).is_err());

    game.go(400);
    same.go(400);
    assert!(game.body().rests);
    assert_eq!(same.body(), game.body());
}

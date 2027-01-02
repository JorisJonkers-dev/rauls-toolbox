// SPDX-License-Identifier: GPL-3.0-only

//! Whoever dies falls down limp, with the skeleton that their record has.

use std::f32::consts::FRAC_PI_2;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::change_value;
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorCommand, ActorValue};
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::{Fallen, Hit};
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_testkit::looks::{CreatureSpec, creature};
use nvsim_testkit::records::healthy;
use nvsim_testkit::{UPRIGHT, limbs};

use crate::place::{Played, of};
use crate::street::{comes, stands, street};

const BEN: u32 = 0x40;
const PERSON: u32 = 0x5a;
/// Somebody of whom no record says a health.
const STATUE: u32 = 0x41;
const SHAPE: u32 = 0x5b;
/// Somebody whose skeleton has no bodies, somebody whose skeleton is no file, and somebody whom nothing can move, because the
/// bodies weigh nothing.
const STIFF: [u32; 2] = [0x43, 0x5c];
const LOST: [u32; 2] = [0x44, 0x5d];
const ROOTED: [u32; 2] = [0x45, 0x5e];
/// A creature with the bones of a person, which is twice as large.
const BEAST: [u32; 2] = [0x46, 0x5f];
/// As far from the player as nothing is that is near.
const FAR: u32 = 0x42;

/// A new game of the street, before anybody plays.
fn fresh() -> Played {
    let put = |local, base, at| {
        let mut put = stands(local, base, at, FRAC_PI_2);
        put.sig = *b"ACHR";
        put
    };
    let mut beast = put(BEAST[0], BEAST[1], [1400.0, 1300.0, 0.0]);
    beast.sig = *b"ACRE";
    let people = vec![
        put(BEN, PERSON, [1200.0, 1000.0, 0.0]),
        put(STATUE, SHAPE, [1000.0, 1300.0, 0.0]),
        put(FAR, PERSON, [100_000.0, 1000.0, 0.0]),
        put(STIFF[0], STIFF[1], [1200.0, 1300.0, 0.0]),
        put(LOST[0], LOST[1], [1200.0, 700.0, 0.0]),
        put(ROOTED[0], ROOTED[1], [1400.0, 700.0, 0.0]),
        beast,
    ];
    let with = |local, skeleton: &[u8]| {
        healthy(RecordSpec::new(b"NPC_", local), 100).sub(b"MODL", skeleton)
    };
    let objects = [
        healthy(RecordSpec::new(b"NPC_", PERSON), 100),
        RecordSpec::new(b"NPC_", SHAPE),
        with(STIFF[1], b"bare.nif\0"),
        with(LOST[1], b"lost.nif\0"),
        with(ROOTED[1], b"rooted.nif\0"),
        creature(
            BEAST[1],
            &CreatureSpec {
                skeleton: "characters\\_male\\skeleton.nif".to_owned(),
                size: 2.0,
                ..CreatureSpec::default()
            },
        ),
    ];
    street(people, Vec::new(), &objects)
}

fn game() -> Played {
    let mut game = fresh();
    game.lab(comes(0, [1000.0, 1000.0, 0.0]));
    game
}

fn hurts(game: &mut Played, person: nvdata_resolve::FormId, by: f32) {
    game.lab(ActorCommand::from(change_value::Command {
        person,
        value: ActorValue::HEALTH.code(),
        what: ValueChange::Damage(by),
        by: None,
    }));
}

/// The last health goes by a command, which `Players` applies also while the world rests. No tick is made here.
fn dies(game: &mut Played, person: u32) {
    game.send(nvsim_core::CommandSource::Lab, {
        ActorCommand::from(change_value::Command {
            person: of(person),
            value: ActorValue::HEALTH.code(),
            what: ValueChange::Damage(1000.0),
            by: None,
        })
    });
}

fn fallen(game: &Played, local: u32) -> Option<&Fallen> {
    game.stores().get(FALLEN).get(of(local))
}

#[test]
fn who_loses_the_last_health_falls_once() {
    let mut game = game();
    hurts(&mut game, of(BEN), 40.0);
    game.ticks(30);
    assert_eq!(fallen(&game, BEN), None, "they are only hurt");
    hurts(&mut game, of(BEN), 1000.0);
    game.ticks(2);
    let falls = fallen(&game, BEN).unwrap();
    assert_eq!(falls.parts.len(), limbs(&UPRIGHT).bones.len());
    // The hip of the skeleton is in the middle, so it is right above the feet, and the body lies on the ground later.
    let [x, y, z] = [0, 1, 2].map(|axis| falls.origin[axis] + falls.parts[0].at[axis]);
    assert!((x - 1200.0).abs() < 2.0 && (y - 1000.0).abs() < 2.0 && z > 50.0);
    // The plugin has them look east. The player in the west is near, so they look there, and their left arm is in the south.
    let left = limbs(&UPRIGHT)
        .bones
        .iter()
        .position(|body| body.bone == "Made Left Arm");
    let left = falls.origin[1] + falls.parts[left.unwrap()].at[1];
    assert!((left - 985.6).abs() < 2.0, "{left}");
    // The save is made in the middle of the fall.
    game.ticks(20);
    let mut loaded = game.loaded(self::game());
    for game in [&mut game, &mut loaded] {
        game.ticks(420);
        let lies = fallen(game, BEN).unwrap();
        assert!(lies.rests);
        let highest = lies.parts.iter().map(|part| lies.origin[2] + part.at[2]);
        assert!(highest.fold(0.0, f32::max) < 40.0);
    }
    assert_eq!(game.digests(), loaded.digests());

    let before = fallen(&game, BEN).cloned();
    hurts(&mut game, of(BEN), 5.0);
    game.ticks(90);
    assert_eq!(fallen(&game, BEN).cloned(), before, "nobody dies twice");
}

#[test]
fn whose_skeleton_has_no_bodies_falls_over_in_one_piece() {
    let mut game = game();
    for [person, _] in [STIFF, LOST, ROOTED] {
        hurts(&mut game, of(person), 1000.0);
    }
    game.ticks(2);
    assert_eq!(fallen(&game, STIFF[0]).unwrap().parts.len(), 1);
    game.ticks(400);
    let lies = fallen(&game, STIFF[0]).unwrap();
    let middle = lies.origin[2] + lies.parts[0].at[2];
    assert!(lies.rests && middle < 20.0, "{lies:?}");
    // Nothing is known of the second one, and nothing can move the third one. Both stay as they stand, and nobody asks again.
    for [person, _] in [LOST, ROOTED] {
        let stays = fallen(&game, person).unwrap();
        assert!(stays.rests && stays.parts.is_empty(), "{stays:?}");
    }
}

#[test]
fn a_creature_falls_with_its_own_bones_in_its_own_size() {
    let mut game = game();
    for body in [BEN, BEAST[0]].map(of) {
        let hit = Hit::default();
        game.lab(PhysicsCommand::from(fall::Command { body, hit }));
    }
    game.ticks(2);
    let hip = |local| {
        let falls = fallen(&game, local).unwrap();
        assert_eq!(falls.parts.len(), limbs(&UPRIGHT).bones.len());
        falls.origin[2] + falls.parts[0].at[2]
    };
    let (person, beast) = (hip(BEN), hip(BEAST[0]));
    assert!((beast / person - 2.0).abs() < 0.05, "{person} {beast}");
}

#[test]
fn neither_a_player_nor_somebody_without_health_falls() {
    let mut game = game();
    let player = game.body(0).unwrap();
    for person in [player, of(STATUE)] {
        hurts(&mut game, person, 1000.0);
        game.ticks(5);
        assert_eq!(game.stores().get(FALLEN).get(person), None);
    }
    // Whoever dies far from every player is noted, and falls when somebody comes near.
    hurts(&mut game, of(FAR), 1000.0);
    game.ticks(60);
    let waits = fallen(&game, FAR).unwrap();
    assert!(waits.parts.is_empty(), "{waits:?}");
}

/// Whoever dies while the world rests is marked then and falls when it goes on. The neighbours stand still then:
/// `physics.move` and `physics.fall` are in `Moves`, which rests, so a body is only marked in a rest. A command can take
/// the last health all the same, because `Players` goes on. A rest of 70 ticks is longer than a store remembers.
#[test]
fn whoever_dies_during_a_rest_falls_when_it_ends() {
    let pause = |on| nvsim_time::TimeCommand::from(nvsim_time::commands::pause::Command { on });
    for rests in [3, 70] {
        let mut game = game();
        // A first hurt, so that the values of this one are in the store at all.
        hurts(&mut game, of(BEN), 40.0);
        game.ticks(2);
        assert_eq!(fallen(&game, BEN), None, "they are only hurt");
        game.lab(pause(true));
        dies(&mut game, BEN);
        game.ticks(rests);
        // Marked, but the fall itself has not begun: `Moves` rests.
        let waits = fallen(&game, BEN)
            .unwrap_or_else(|| panic!("in a rest of {rests} ticks nobody is marked"));
        assert!(waits.parts.is_empty(), "{waits:?}");
        game.lab(pause(false));
        game.ticks(2);
        let falls = fallen(&game, BEN)
            .unwrap_or_else(|| panic!("after a rest of {rests} ticks nobody fell"));
        assert!(!falls.parts.is_empty(), "{falls:?}");
    }
}

/// A death in a pause is in the save: a new game that loads it before the world goes on lets the body fall all the same,
/// and both games stay equal. The mark travels with the state; without it the new game would look at its own tick only
/// and leave the body standing, which is a world of its own.
#[test]
fn a_death_in_a_pause_survives_a_save_and_a_load() {
    let pause = |on| nvsim_time::TimeCommand::from(nvsim_time::commands::pause::Command { on });
    for rests in [3, 70] {
        let mut game = game();
        hurts(&mut game, of(BEN), 40.0);
        game.ticks(2);
        game.lab(pause(true));
        dies(&mut game, BEN);
        game.ticks(rests);
        // The world still rests. A new game, which has made no tick, loads the save before it goes on. Whoever loads has no
        // menu: the load closes it, so that world goes on at once. The menu is closed here for the same tick.
        let mut loaded = game.loaded(fresh());
        game.lab(pause(false));
        loaded.ticks(1);
        assert_eq!(loaded.digests(), game.digests(), "a rest of {rests} ticks");
        for _ in 0..5 {
            game.ticks(1);
            loaded.ticks(1);
            assert_eq!(loaded.digests(), game.digests(), "a rest of {rests} ticks");
        }
        let falls = fallen(&loaded, BEN).expect("the loaded game let them stand");
        assert!(!falls.parts.is_empty(), "{falls:?}");
        // Nobody falls twice: when the body lies, another hurt changes nothing of it.
        game.ticks(440);
        loaded.ticks(440);
        assert!(
            fallen(&game, BEN).is_some_and(|falls| falls.rests),
            "{rests}"
        );
        let before = fallen(&game, BEN).cloned();
        hurts(&mut game, of(BEN), 5.0);
        hurts(&mut loaded, of(BEN), 5.0);
        game.ticks(90);
        loaded.ticks(90);
        assert_eq!(fallen(&game, BEN).cloned(), before, "nobody dies twice");
        assert_eq!(fallen(&loaded, BEN).cloned(), before, "nobody dies twice");
        assert_eq!(loaded.digests(), game.digests(), "a rest of {rests} ticks");
    }
}

/// The same for a machine that joins with a save of the resting world, before it goes on: both play on the same, and the
/// body falls on both. The patterns are those of `rest.rs` and `loaded.rs`, which compare two games by their digests.
#[test]
fn a_death_in_a_pause_is_the_same_for_a_machine_that_joins() {
    let pause = |on| nvsim_time::TimeCommand::from(nvsim_time::commands::pause::Command { on });
    for rests in [3, 70] {
        let mut game = game();
        hurts(&mut game, of(BEN), 40.0);
        game.ticks(2);
        game.lab(pause(true));
        dies(&mut game, BEN);
        game.ticks(rests);
        // A second machine joins with a save of the resting world, before it goes on.
        let save = game.game.save().unwrap();
        let mut joined = fresh();
        joined.game.join(save).unwrap();
        joined.seq = game.seq;
        game.ticks(2);
        joined.ticks(2);
        assert_eq!(joined.digests(), game.digests(), "a rest of {rests} ticks");
        game.lab(pause(false));
        joined.lab(pause(false));
        assert_eq!(joined.digests(), game.digests(), "a rest of {rests} ticks");
        for _ in 0..5 {
            game.ticks(1);
            joined.ticks(1);
            assert_eq!(joined.digests(), game.digests(), "a rest of {rests} ticks");
        }
        let falls = fallen(&joined, BEN).expect("the machine that joined let them stand");
        assert!(!falls.parts.is_empty(), "{falls:?}");
        // Nobody falls twice: when the body lies, another hurt changes nothing of it.
        game.ticks(440);
        joined.ticks(440);
        assert!(
            fallen(&game, BEN).is_some_and(|falls| falls.rests),
            "{rests}"
        );
        let before = fallen(&game, BEN).cloned();
        hurts(&mut game, of(BEN), 5.0);
        hurts(&mut joined, of(BEN), 5.0);
        game.ticks(90);
        joined.ticks(90);
        assert_eq!(fallen(&game, BEN).cloned(), before, "nobody dies twice");
        assert_eq!(fallen(&joined, BEN).cloned(), before, "nobody dies twice");
        assert_eq!(joined.digests(), game.digests(), "a rest of {rests} ticks");
    }
}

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

fn game() -> Played {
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
    let mut game = street(people, Vec::new(), &objects);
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

/// Whoever dies while the world rests falls when it goes on. The system that sees it stands still then, and a command can
/// take the last health all the same, because `Players` goes on.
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
        // The last health goes during the rest, by a command, which `Players` applies.
        game.send(nvsim_core::CommandSource::Lab, {
            ActorCommand::from(change_value::Command {
                person: of(BEN),
                value: ActorValue::HEALTH.code(),
                what: ValueChange::Damage(1000.0),
                by: None,
            })
        });
        game.ticks(rests);
        assert_eq!(fallen(&game, BEN), None, "nobody falls during a rest");
        game.lab(pause(false));
        game.ticks(2);
        assert!(
            fallen(&game, BEN).is_some(),
            "after a rest of {rests} ticks nobody fell"
        );
    }
}

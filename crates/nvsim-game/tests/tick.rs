// SPDX-License-Identifier: GPL-3.0-only

//! A tick with players in it: who plays, where they walk, and what is near them.
//!
//! Each of these needs the systems of several domains one after the other, so no lower level can show it.

mod place;

use std::collections::BTreeSet;

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::{leave, steer};
use nvsim_actors::stores::persons::PERSONS;
use nvsim_actors::{ActorCommand, Look, Velocity, Walk};
use nvsim_core::{CommandSource, PeerId};
use nvsim_dialogue::DialogueCommand;
use nvsim_dialogue::commands::{start, stop};
use nvsim_items::stores::held::HELD;
use nvsim_physics::stores::motion::MOTION;
use nvsim_quests::stores::players::{PLAYERS, everyone};
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::script::{Script, a_global, global, num, op, scripted, set_global};
use nvsim_testkit::{Plugins, placed};
use nvsim_time::TimeCommand;
use nvsim_time::commands::{pass, set_scale};
use nvsim_time::stores::cells::CELLS;
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;
use nvsim_world::stores::attended::ATTENDED;

use nvsim_testkit::records::{
    FIELDS, Topic, ground, holder, joins, line, players, quest, topics, world,
};
use place::{Played, of};

/// Who the players are, and who somebody else is.
const WANDERER: u32 = 0x50;
const COIN: u32 = 0x41;
const SMITH: u32 = 0x60;
/// A chest that is filled again, in the first field.
const CHEST: u32 = 0x61;
const GREETING: u32 = 0x100;
/// How many fields there are, in a row to the east.
const COUNT: u32 = 9;

/// A world with every kind of thing that has a system.
fn plugins() -> Plugins {
    let greeting = Topic::new(GREETING, "GREETING", [line(GREETING + 1, 0x40, 0, &[])]);
    let hour = a_global(0x30, b'f', 8.0).sub(b"EDID", b"GameHour\0");
    let turns = a_global(0x31, b'f', 0.0);
    let one_more = [global(0x31), num("1"), op("+")];
    let mill = Script::new().block(GAME_MODE, [set_global(0x31, one_more)]);
    // After how many hours a chest is filled again.
    let hours = RecordSpec::new(b"GMST", 0x32)
        .sub(b"EDID", b"iHoursToRespawnCell\0")
        .sub(b"DATA", &72_i32.to_le_bytes());
    let records = [
        hours,
        quest(0x40, true),
        // Something that nobody has to do.
        RecordSpec::new(b"PACK", 0x42)
            .sub(b"PKDT", &[0; 12])
            .sub(b"PSDT", &[255, 255, 0, 255, 0, 0, 0, 0]),
        RecordSpec::new(b"MISC", COIN),
        hour,
        turns,
        mill.record(0x20),
        scripted(7, 0x20),
        holder(*b"NPC_", WANDERER, COIN, 2),
        holder(*b"NPC_", 9, COIN, 1),
        // The mark says that it is filled again.
        holder(*b"CONT", 8, COIN, 5).sub(b"DATA", &[2, 0, 0, 0, 0]),
    ];
    let mut fields = vec![Vec::new(); usize::try_from(COUNT).unwrap()];
    fields[0] = vec![
        placed(0x62, 7, [100.0, 100.0, 50.0]),
        placed(SMITH, 9, [1000.0, 1100.0, 200.0]),
        placed(CHEST, 8, [900.0, 1100.0, 200.0]),
    ];
    let others = records
        .into_iter()
        .fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let file = PluginFile::new()
        .group(others)
        .group(topics([greeting]))
        .group(world(fields));
    Plugins::from_files(&[("Base.esm", file)])
}

/// The game with this many players on the land, side by side.
fn game(count: u16) -> Played {
    let mut game = Played::start(&plugins(), nvsim_script::built_in());
    for player in 0..count {
        let (x, y) = (1000.0 + 100.0 * f32::from(player), 1000.0);
        game.lab(joins(player, WANDERER, [x, y, ground([x, y, 0.0])]));
    }
    game
}

/// A player wants to walk to the east, and to jump.
fn east(jump: bool) -> ActorCommand {
    let ahead = Walk {
        direction: 0,
        share: 255,
    };
    let command = steer::Command {
        walk: ahead,
        around: 1 << 14,
        up: 0,
        jump,
    };
    command.into()
}

/// Everybody walks to the east for this long, and says so as often as it is needed.
fn walk(game: &mut Played, count: u16, ticks: u32) {
    for tick in 0..ticks {
        if tick % 20 == 0 {
            for player in players(count) {
                game.send(player, east(false));
            }
        }
        game.ticks(1);
    }
}

#[test]
fn the_systems_run_in_the_order_of_the_design() {
    let game = game(1);
    let order = game.game.sim().world().schedule().order();
    let order: Vec<_> = order.map(|system| system.0).collect();
    // The table "One tick" in docs/design/first-playable.md.
    let expected = [
        "game.players",
        "time.advance",
        "world.attend",
        "time.cells",
        "weather.change",
        "world.discover",
        "ai.decide",
        "script.game_mode",
        "physics.move",
        "physics.fall",
        "world.doors",
        "quests.results",
        "dialogue.talks",
        "items.refill",
        "actors.show-values",
        // `game.dies` looks in every tick, also while the world rests, so it is in `End` and not in `Moves`.
        "game.dies",
        "game.halt",
        "actors.show",
        "light.near",
        "time.globals",
        "world.who-is-where",
    ];
    assert_eq!(order, expected);
}

#[test]
fn a_player_walks_over_the_land_and_the_cells_near_them_follow() {
    let mut game = game(1);
    let near = |game: &Played| -> BTreeSet<u32> {
        let cells = game.stores().get(ATTENDED).iter();
        cells.map(|(cell, _)| cell.local().get() - FIELDS).collect()
    };
    let visited = |game: &Played| -> BTreeSet<u32> {
        let visits = game.stores().get(CELLS).iter();
        let inside = visits.filter(|(_, visit)| visit.inside == 1);
        inside
            .map(|(cell, _)| cell.local().get() - FIELDS)
            .collect()
    };
    // Two cells to each side, and nothing is west of the first.
    assert_eq!(near(&game), BTreeSet::from([0, 1, 2]));
    assert_eq!(visited(&game), near(&game));
    // 350 units in a second.
    walk(&mut game, 1, 720);
    let at = game.at(0);
    assert!((at[0] - 5200.0).abs() < 20.0, "{at:?}");
    assert!((at[2] - ground(at)).abs() < 1.0, "{at:?}");
    let row = *game
        .stores()
        .get(PERSONS)
        .get(game.body(0).unwrap())
        .unwrap();
    assert!(row.on_ground && row.velocity.xyz()[0] > 300.0, "{row:?}");
    assert_eq!(near(&game), BTreeSet::from([0, 1, 2, 3]));
    assert_eq!(visited(&game), near(&game));

    // A game that goes on from a save walks the same way.
    let mut loaded = game.loaded(Played::start(&plugins(), nvsim_script::built_in()));
    for game in [&mut game, &mut loaded] {
        walk(game, 1, 60);
    }
    assert_eq!(game.digests(), loaded.digests());
}

#[test]
fn nobody_moves_while_somebody_talks_and_nobody_walks_on_afterwards() {
    for count in [1, 4] {
        let mut game = game(count);
        walk(&mut game, count, 30);
        // The first of them is in the air when it begins.
        game.send(players(count)[0].clone(), east(true));
        game.ticks(10);
        let (speaker, player) = (of(SMITH), Some(game.body(0).unwrap()));
        let begins = start::Command {
            speaker,
            player,
            topic: None,
        };
        game.lab(DialogueCommand::from(begins));
        let height = |game: &Played| game.at(0)[2] - ground(game.at(0));
        assert!(height(&game) > 20.0);
        let places: Vec<_> = (0..count).map(|player| game.at(player)).collect();
        let here = |game: &Played| -> Vec<_> { (0..count).map(|it| game.at(it)).collect() };
        for tick in 0..100 {
            for player in players(count) {
                // They look about, and want to run off.
                let mut wants = east(tick % 7 == 0);
                if let ActorCommand::Steer(wants) = &mut wants {
                    wants.around = tick;
                }
                game.send(player, wants);
            }
            game.ticks(1);
            assert_eq!(here(&game), places);
            let rows = game.stores().get(PERSONS).iter();
            let rows: Vec<_> = rows.map(|(_, row)| *row).collect();
            assert!(rows.iter().all(|row| row.velocity == Velocity::default()));
            assert!(rows.iter().all(|row| row.look == Look::level(tick)));
            assert!(!rows[0].on_ground);
        }
        let ends = stop::Command { speaker, player };
        game.lab(DialogueCommand::from(ends));
        game.ticks(60);
        // Whoever was in the air has come down, and nobody else has gone anywhere.
        assert!(height(&game).abs() < 1.0);
        assert_eq!(here(&game)[1..], places[1..]);
    }
}

#[test]
fn who_has_a_character_plays_and_has_things_and_who_leaves_does_not_play() {
    let mut game = game(2);
    let [first, second] = [0, 1].map(|player| game.body(player).unwrap());
    let plays = |game: &Played| everyone(game.stores().get(PLAYERS));
    assert_eq!(plays(&game), [first, second]);
    // What somebody has is known from the first tick, so a condition about it has an answer.
    let coins = |body| {
        let held = game.stores().get(HELD).get(body)?;
        Some(held.count_of(&of(COIN)))
    };
    assert_eq!([first, second].map(coins), [Some(2), Some(2)]);

    let leaves = leave::Command { player: PeerId(1) };
    game.lab(ActorCommand::from(leaves));
    assert_eq!(plays(&game), [first]);
    assert_eq!(game.stores().get(MOTION).len(), 1);
    // Another player goes on with that character, whose things are still there.
    let mut comes = joins(2, WANDERER, [0.0; 3]);
    if let ActorCommand::Join(comes) = &mut comes {
        comes.character = nvsim_actors::CharacterId(1);
    }
    game.lab(comes);
    assert_eq!(game.body(2), Some(second));
    assert_eq!(plays(&game), [first, second]);
    let mut loaded = game.loaded(Played::start(&plugins(), nvsim_script::built_in()));
    for game in [&mut game, &mut loaded] {
        game.ticks(1);
    }
    assert_eq!(loaded.digests(), game.digests());
}

#[test]
fn a_chest_is_filled_again_when_a_player_comes_back_after_three_days() {
    let mut game = game(1);
    let (chest, body) = (of(CHEST), game.body(0).unwrap());
    // Nothing but this test lets the hours pass.
    game.lab(TimeCommand::from(set_scale::Command { scale: 0.0 }));
    let look = nvsim_items::commands::look::Command { holder: chest };
    game.lab(nvsim_items::ItemCommand::from(look));
    let is_known = |game: &Played| game.stores().get(HELD).get(chest).is_some();
    let goes = |game: &mut Played, x: f32| {
        let (reference, to) = (body, [x, 1000.0, ground([x, 1000.0, 0.0])]);
        game.lab(WorldCommand::from(move_::Command { reference, to }));
    };
    let far = 30_000.0;
    for (hours, is_filled) in [(71.0, false), (72.0, true)] {
        goes(&mut game, far);
        game.lab(TimeCommand::from(pass::Command { hours }));
        assert!(is_known(&game));
        goes(&mut game, 1000.0);
        assert_eq!(!is_known(&game), is_filled, "{hours}");
    }
}

#[test]
fn a_save_that_is_older_than_a_wish_in_it_is_refused() {
    let mut game = game(1);
    game.send(CommandSource::Input, east(false));
    game.ticks(1);
    let save = game.game.save().unwrap();
    let mut older = save.clone();
    older.header.tick -= 1;
    let refused = game.game.load(older).unwrap_err().to_string();
    assert!(refused.contains("somebody wants something"), "{refused}");
    game.game.load(save).unwrap();
}

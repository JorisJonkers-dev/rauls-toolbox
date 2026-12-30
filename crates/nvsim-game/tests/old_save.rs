// SPDX-License-Identifier: GPL-3.0-only

//! A save of an older program is loaded.
//!
//! `tests/golden/save-before-players.hex` was written by the program of 25 December 2026, before the time ran by the rate of
//! the save and before quests, conversations, players and the mover were part of a game. It is of the plugins below: the
//! chest got 2 coins in tick 1, it became 20:00 in tick 2, the chest was moved in tick 3, and 20 more ticks were made. The
//! file is kept as it is and is never written again.

mod place;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::commands::join;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::{ActorCommand, CharacterId};
use nvsim_core::{PeerId, Tick};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_items::stores::held::HELD;
use nvsim_quests::stores::progress::QUESTS;
use nvsim_save::{SaveFile, SectionId};
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::records::{healthy, holder, quest};
use nvsim_testkit::script::{Script, a_global, global, num, op, scripted, set_global};
use nvsim_testkit::{Plugins, one_room, placed};
use nvsim_world::Space;
use nvsim_world::stores::positions::POSITIONS;

use place::{Played, of};

const SAVED: &str = include_str!("golden/save-before-players.hex");
const COIN: u32 = 0x41;
const CHEST: u32 = 0x60;
const TURNS: u32 = 0x31;
const PERSON: u32 = 0x50;
const QUEST: u32 = 0x40;
const ROOM: u32 = 0x80;

fn plugins() -> Plugins {
    let one_more = set_global(TURNS, [global(TURNS), num("1"), op("+")]);
    let records = [
        a_global(0x30, b'f', 8.0).sub(b"EDID", b"GameHour\0"),
        a_global(TURNS, b'f', 0.0),
        Script::new().block(GAME_MODE, [one_more]).record(0x20),
        scripted(7, 0x20),
        holder(*b"CONT", 8, COIN, 3),
        RecordSpec::new(b"MISC", COIN),
        // The older program did not look at these.
        healthy(RecordSpec::new(b"NPC_", PERSON), 100),
        quest(QUEST, true),
    ];
    let held = vec![
        placed(CHEST, 8, [100.0, 0.0, 0.0]),
        placed(0x61, 7, [0.0; 3]),
    ];
    Plugins::from_files(&[("Base.esm", one_room(records, ROOM, held))])
}

fn start() -> Played {
    Played::start(&plugins(), nvsim_script::built_in())
}

#[test]
fn a_save_from_before_the_players_loads_and_goes_on() {
    let digits: Vec<_> = SAVED.bytes().filter(u8::is_ascii_hexdigit).collect();
    let pairs = digits.chunks(2).map(|pair| str::from_utf8(pair).unwrap());
    let bytes: Vec<_> = pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect();

    // The file around the state is of version 1, and the next save of the same state has version 2.
    let file = SaveFile::read(&bytes).unwrap();
    let written = file.to_bytes().unwrap();
    assert_eq!((bytes[8], written[8]), (1, 2));
    assert_eq!(SaveFile::read(&written).unwrap(), file);

    // One program has just started, and in the other one somebody plays, who is not there after it.
    let (fresh, mut used) = (start(), start());
    used.lab(joins());
    used.ticks(5);
    for mut game in [fresh, used] {
        let report = game.game.load(file.clone()).unwrap();
        // Both have another layout since. A section that was not there yet starts as in a new game.
        let brought_up: Vec<_> = report.brought_up.iter().collect();
        let (time, world) = (SectionId::new("time"), SectionId::new("world"));
        assert_eq!(brought_up, [(&time, &1), (&world, &2)]);
        assert_eq!((report.left_out.len(), report.outdated.len()), (0, 0));
        assert_eq!(game.now(), Tick(23));
        // 22 ticks after 20:00, at 30 seconds of the game for one.
        assert!((game.hour() - (20.0 + 11.0 / 3600.0)).abs() < 1e-5);
        assert_eq!(turned(&game), 23.0);
        let chest = of(CHEST);
        let held = game.stores().get(HELD).get(chest).unwrap();
        assert_eq!(held.count_of(&of(COIN)), 5);
        let place = game.stores().get(POSITIONS).get(chest).unwrap();
        assert_eq!(place.xyz(), [200.0, 300.0, 0.0]);
        assert!(game.stores().get(PLAYERS).is_empty() && game.stores().get(TALKS).is_empty());
        assert!(
            game.stores()
                .get(QUESTS)
                .get(of(QUEST))
                .unwrap()
                .is_running()
        );

        // It goes on as every other game: somebody comes, and it is saved and loaded again. The lab had sent 3 commands.
        game.seq = 3;
        game.lab(joins());
        game.ticks(5);
        assert_eq!(turned(&game), 29.0);
        assert!(game.body(0).is_some());
        assert_eq!(game.loaded(start()).digests(), game.digests());
    }
}

/// A player comes into the room.
fn joins() -> ActorCommand {
    let command = join::Command {
        player: PeerId(0),
        character: CharacterId(70),
        base: of(PERSON),
        space: Space::Inside(of(ROOM)),
        at: [0.0; 3],
        around: 0,
    };
    command.into()
}

fn turned(game: &Played) -> f32 {
    *game.stores().get(GLOBALS).get(of(TURNS)).unwrap()
}

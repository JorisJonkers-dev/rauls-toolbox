// SPDX-License-Identifier: GPL-3.0-only

//! A script changes what holds and what is there.

use nvsim_core::CommandSource;
use nvsim_script::ScriptCommand;
use nvsim_script::commands::set_global;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::records::players;
use nvsim_testkit::script::{Line, On, Script, a_global, global, num, op, scripted};
use nvsim_testkit::village::call;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};

use crate::place::{Played, of};
use crate::street::{FENCE, comes, stands, street, walks};

/// The fence stands 100 units to the north of the player.
const RAIL: u32 = 0x30;
/// A lamp that is there as long as the fence is.
const LAMP: u32 = 0x31;
/// The thing whose script switches.
const LEVER: u32 = 0x32;
/// What the lever has to do.
const PULLED: u32 = 0x34;
/// How far the player comes to the north in a second when nothing holds them: past the fence, or up to it.
const PAST: f32 = 1300.0;

fn is_on(game: &Played, reference: u32) -> bool {
    is_enabled(game.stores().get(DISABLED), of(reference))
}

/// The lever does one of these in every tick, by the number of the global, from 1.
fn game(does: &[(u32, &str)]) -> (Played, CommandSource) {
    let numbers = ["1", "2", "3"];
    let lines = numbers.iter().zip(does).flat_map(|(number, (on, name))| {
        let is_pulled = [global(PULLED), num(number), op("==")];
        let does = call(On::Form(*on), name, &[]);
        [Line::If(is_pulled.to_vec()), does, Line::EndIf]
    });
    let script = Script::new().block(GAME_MODE, lines);
    let parent = [&RAIL.to_le_bytes()[..], &[0; 4]].concat();
    let outside = vec![
        stands(RAIL, FENCE, [1000.0, 1100.0, 0.0], 0.0),
        stands(LAMP, FENCE, [1500.0, 1100.0, 0.0], 0.0).sub(b"XESP", &parent),
        stands(LEVER, 0x60, [700.0, 700.0, 0.0], 0.0),
    ];
    let others = [
        script.record(0x61),
        scripted(0x60, 0x61),
        a_global(PULLED, b's', 0.0),
    ];
    let mut game = street(outside, Vec::new(), &others);
    game.lab(comes(0, [1000.0, 1000.0, 0.0]));
    (game, players(1).remove(0))
}

fn pulls(game: &mut Played, number: f64) {
    let global = of(PULLED);
    let command = set_global::Command { global, number };
    game.lab(ScriptCommand::from(command));
}

#[test]
fn a_fence_that_a_script_switches_off_holds_nobody_until_it_is_on_again() {
    let (mut game, player) = game(&[(RAIL, "Disable"), (RAIL, "Enable")]);
    pulls(&mut game, 1.0);
    assert!(!is_on(&game, RAIL) && !is_on(&game, LAMP));
    walks(&mut game, &player, 0, 60);
    assert!(game.at(0)[1] > PAST, "{:?}", game.at(0));

    pulls(&mut game, 2.0);
    assert!(is_on(&game, RAIL) && is_on(&game, LAMP));
    walks(&mut game, &player, 32_768, 90);
    let y = game.at(0)[1];
    assert!(
        (1122.0..1130.0).contains(&y),
        "held from the other side: {y}"
    );
}

#[test]
fn nothing_happens_to_one_that_follows_another() {
    let (mut game, _) = game(&[(LAMP, "Disable"), (RAIL, "Disable")]);
    pulls(&mut game, 1.0);
    assert!(is_on(&game, LAMP) && is_on(&game, RAIL));
    // The script goes on.
    pulls(&mut game, 2.0);
    assert!(!is_on(&game, LAMP));
}

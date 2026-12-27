// SPDX-License-Identifier: GPL-3.0-only

//! What the ticks to come need is made beside them, and no tick comes out differently.

use std::collections::{BTreeMap, VecDeque};
use std::sync::mpsc;
use std::thread;

use nvbase_digest::Sha256;
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::use_;
use nvsim_core::CommandSource;
use nvsim_game::{NeededPiece, NeededSoon};
use nvsim_testkit::records::players;
use nvsim_world::Position;
use nvsim_world::commands::{enable, move_};
use nvsim_world::{CellPlace, WorldCommand};

use crate::place::{Played, of};
use crate::street::{self, FENCE, FLOOR, GATE, HOUSE, comes, door, stands, street, walks};

const RAIL: u32 = 0x30;
const IN: u32 = 0x31;
const BACK: u32 = 0x40;
const NORTH: u16 = 0;
/// The border of the cell is 300 units to the north, which is a second to walk.
const HERE: [f32; 3] = [1000.0, 3796.0, 0.0];

/// A street with a gate, a fence and a door into a house.
fn game() -> Played {
    let into = door(IN, [1060.0, 3800.0, 0.0], BACK, [100.0, 100.0, 60.0], 0.0);
    let outside = vec![
        stands(0x32, GATE, [1000.0, 3900.0, 0.0], 0.0),
        stands(RAIL, FENCE, [1200.0, 3850.0, 0.0], 1.2),
        into,
    ];
    let inside = vec![
        stands(0x41, FLOOR, [0.0, 0.0, 50.0], 0.0),
        door(BACK, [100.0, 60.0, 50.0], IN, HERE, 0.0),
    ];
    let mut game = street(outside, vec![(HOUSE, None, inside)], &[]);
    game.lab(comes(0, HERE));
    game
}

fn player() -> CommandSource {
    players(1).remove(0)
}

fn goes_in(game: &mut Played) {
    let thing = of(IN);
    game.send(player(), ActorCommand::from(use_::Command { thing }));
}

/// Makes everything that is needed soon.
fn make_all(game: &Played) {
    let mut needed = NeededSoon::default();
    let mut made = 0;
    while let Some(piece) = needed.next(&game.game) {
        piece.make();
        made += 1;
        assert!(made < 1000, "the same piece comes again after it was made");
    }
}

#[test]
fn a_tick_makes_nothing_itself_when_all_was_made_before() {
    for through_the_door in [false, true] {
        let mut game = game();
        make_all(&game);
        let before = game.game.made_in_ticks();
        assert!(before > 0, "the first tick was before anybody could ask");
        if through_the_door {
            goes_in(&mut game);
            game.ticks(60);
            assert!((game.at(0)[2] - 50.0).abs() < 0.5, "{:?}", game.at(0));
        } else {
            walks(&mut game, &player(), NORTH, 120);
            assert!(game.at(0)[1] > 4200.0, "{:?}", game.at(0));
        }
        assert_eq!(game.game.made_in_ticks(), before, "{through_the_door}");
    }
}

#[test]
fn a_place_far_away_is_made_ready_before_somebody_goes_there() {
    let far = |cells: f32| [1000.0 + 4096.0 * cells, 3796.0, 0.0];
    // Things all around, most of them nowhere near the way.
    let mut outside: Vec<_> = (1..=9_u16)
        .map(|cells| stands(0x60 + u32::from(cells), FENCE, far(f32::from(cells)), 0.0))
        .collect();
    let there = far(40.0);
    outside.push(stands(0x70, GATE, [there[0], there[1] + 100.0, 0.0], 0.0));
    let mut game = street(outside, Vec::new(), &[]);
    game.lab(comes(0, HERE));
    game.ticks(1);

    let mut needed = NeededSoon::default();
    needed.expect(CellPlace::at(
        street::outside(),
        Position::new(there).unwrap(),
    ));
    assert!(!needed.is_ready(), "nobody has looked yet");
    let mut made = 0;
    while let Some(piece) = needed.next(&game.game)
        && !needed.is_ready()
    {
        piece.make();
        made += 1;
        assert!(
            made < 9,
            "it comes before what is near, and many cells at once"
        );
    }
    assert!(needed.is_ready());

    let before = game.game.made_in_ticks();
    let reference = game.body(0).unwrap();
    game.lab(WorldCommand::from(move_::Command {
        reference,
        to: there,
    }));
    game.ticks(30);
    assert!((game.at(0)[0] - there[0]).abs() < 100.0, "{:?}", game.at(0));
    assert_eq!(game.game.made_in_ticks(), before);

    // Whoever goes elsewhere waits for that place.
    needed.expect(CellPlace::at(
        street::outside(),
        Position::new(far(90.0)).unwrap(),
    ));
    assert!(!needed.is_ready());
    needed.expect(None);
    assert!(!needed.is_ready());
}

/// The digests of every store after each tick of the same play. `between` is asked between two ticks.
fn play(mut between: impl FnMut(&Played)) -> Vec<BTreeMap<&'static str, Sha256>> {
    let mut game = game();
    let mut digests = Vec::new();
    for tick in 0..240_u32 {
        between(&game);
        let reference = of(RAIL);
        match tick {
            40 | 90 => {
                let to = [1000.0, 3950.0 + f32::from(u8::try_from(tick).unwrap()), 0.0];
                game.lab(WorldCommand::from(move_::Command { reference, to }));
            }
            130 => game.lab(WorldCommand::from(enable::Command {
                reference,
                on: false,
            })),
            200 => {
                let reference = game.body(0).unwrap();
                game.lab(WorldCommand::from(move_::Command {
                    reference,
                    to: HERE,
                }));
                goes_in(&mut game);
                game.ticks(1);
            }
            _ => walks(&mut game, &player(), NORTH, 1),
        }
        digests.push(game.digests());
    }
    digests
}

#[test]
fn no_state_depends_on_what_was_made_before() {
    let plain = play(|_| ());
    assert!(play(make_all) == plain, "all is made before each tick");

    // Every piece is made some ticks after it was asked for, when things have moved.
    let (mut needed, mut waiting) = (NeededSoon::default(), VecDeque::<NeededPiece>::new());
    let late = play(|game| {
        waiting.extend(needed.next(&game.game));
        if waiting.len() > 7 {
            waiting.drain(..).for_each(NeededPiece::make);
        }
    });
    assert!(late == plain, "what is made is out of date");

    let (work, pieces) = mpsc::channel::<NeededPiece>();
    let worker = thread::spawn(move || pieces.into_iter().for_each(NeededPiece::make));
    let mut needed = NeededSoon::default();
    let beside = play(|game| {
        if let Some(piece) = needed.next(&game.game) {
            work.send(piece).unwrap();
        }
    });
    assert!(beside == plain, "another thread makes it during the ticks");
    drop(work);
    worker.join().unwrap();
}

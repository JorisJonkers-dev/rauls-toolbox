// SPDX-License-Identifier: GPL-3.0-only

//! Three made-up people go through a made-up world for 25 seconds: over a hill, up a stair, down a ledge, against a slope
//! that is too steep, through a door that somebody opens, and anywhere.

#[path = "game/mod.rs"]
mod game;

use std::sync::Arc;
use std::thread;

use game::{Game, Order, WORLD, World, block, cell, land};
use nvdata_testkit::rng::Rng;
use nvsim_physics::commands::throw;
use nvsim_physics::{
    CellKey, Contents, Rules, Solids, SolidsCache, Thing, Wish, seconds_per_tick, step_body,
};
use nvsim_testkit::id;

const TICKS: u32 = 1500;
/// When the door goes.
const OPENS: u32 = 1100;
/// When the third one is thrown.
const THROWN: u32 = 400;
/// The exact bits of the whole state after the last tick, on every system. It changes with every rule of the mover, and
/// then every session, save and replay needs the new program.
const STATE: &str = "8967ac8b151a868534f7fbb90b1ff92fbc376a94a1000a7b6af4e9b6682e6aa6";

const PEOPLE: [[f32; 3]; 3] = [
    [300.0, 2000.0, 40.0],
    [1500.0, 2700.0, 600.0],
    [2300.0, 1000.0, 300.0],
];
const DOOR: [f32; 3] = [5000.0, 2000.0, 0.0];

/// Two cells of land from the west to the east.
fn world() -> Arc<World> {
    let height = |east: u16, north: u16| {
        // A hill of the slope 1/2 and a flat one over the border of the cells, both a little rough.
        let hills = 8_u16.saturating_sub(east.abs_diff(12)) * 64
            + 6_u16.saturating_sub(east.abs_diff(32)) * 32
            + (east * 5 + north * 3) % 4 * 8;
        // In the north it goes up by 2 for each unit of the way.
        f32::from(hills) + f32::from(north.saturating_sub(24)) * 256.0
    };
    let stairs = (0..5_u8).map(|step| {
        let [west, high] = [f32::from(step) * 64.0, f32::from(step + 1) * 24.0];
        block(
            u32::from(step) + 10,
            [2816.0 + west, 1800.0, -50.0],
            [3500.0, 2200.0, high],
        )
    });
    // Things that stand askew, in the way of whoever goes anywhere.
    let askew = (0..12_u8).map(|number| {
        let at = f32::from(number);
        Thing {
            at: [
                1700.0 + at * 97.0,
                600.0 + at * 331.0 % 900.0,
                at * 29.0 % 200.0,
            ],
            turn: [at / 40.0, 0.1, at / 7.0, 1.0],
            ..block(
                40 + u32::from(number),
                [-60.0, -30.0, -40.0],
                [60.0, 45.0, 40.0],
            )
        }
    });
    let things: Vec<_> = stairs.chain(askew).collect();
    let in_cell = |grid: u16, things: &[Thing]| {
        let land = Some(land(|x, y| height(grid * 32 + x, y)));
        let things = things.into();
        let grid = [i32::from(grid), 0];
        (cell(grid), Contents { land, things })
    };
    Arc::new(World {
        cells: [in_cell(0, &things), in_cell(1, &[])].into(),
        door: [[0.0, -300.0, 0.0], [20.0, 300.0, 400.0]],
    })
}

/// What everybody is told before each tick. It follows from the number of the tick alone.
fn tell(game: &mut Game, tick: u32) {
    let wish = |walk, jump| Wish { walk, jump };
    if tick == 0 {
        game.tell(Order::Wish(id(0, 1), wish([1.0, 0.0], false)));
        game.tell(Order::Wish(id(0, 2), wish([0.5, 0.8], false)));
    }
    if tick == OPENS {
        let [x, y, z] = DOOR;
        game.tell(Order::Door(id(0, 101), [x, y + 700.0, z]));
    }
    if tick == THROWN {
        let (body, speed) = (id(0, 3), [-300.0, 200.0, 900.0]);
        game.tell(Order::Physics(throw::Command { body, speed }.into()));
    }
    if tick.is_multiple_of(20) {
        let mut rng = Rng::new(u64::from(tick) + 1);
        let mut part = || f32::from(u8::try_from(rng.below(65)).unwrap()) / 32.0 - 1.0;
        let walk = [part(), part()];
        game.tell(Order::Wish(id(0, 3), wish(walk, part() > 0.0)));
    }
}

fn new() -> Game {
    Game::new(&world(), &PEOPLE, &[DOOR])
}

/// Makes the whole way. `before` is called before each tick and can put another game in the place of this one.
fn go(mut before: impl FnMut(Game, u32) -> Game, mut after: impl FnMut(&Game, u32)) -> Game {
    let mut game = new();
    for tick in 0..TICKS {
        game = before(game, tick);
        tell(&mut game, tick);
        game.tick();
        after(&game, tick);
    }
    game
}

#[test]
fn a_body_goes_over_hills_and_steps_falls_lands_and_waits_at_a_door() {
    let mut way = Vec::new();
    let mut against_the_slope = Vec::new();
    let game = go(
        |game, _| game,
        |game, _| {
            way.push(game.body(1));
            against_the_slope.push(game.body(2));
        },
    );
    let highest = |from: f32, to: f32| {
        let there = way.iter().filter(|body| (from..to).contains(&body.at[0]));
        there.map(|body| body.at[2]).fold(f32::MIN, f32::max)
    };
    assert!(highest(1000.0, 2000.0) > 500.0, "over the hill");
    assert!(highest(3100.0, 3600.0) > 120.0, "up the stair");
    // It is in the air for a moment at the start and again behind the ledge, and nowhere else.
    let in_the_air = way.iter().filter(|body| !body.motion.on_ground);
    let places: Vec<_> = in_the_air.map(|body| body.at[0]).collect();
    assert!(
        places
            .iter()
            .all(|x| *x < 400.0 || (3500.0..3700.0).contains(x)),
        "{places:?}"
    );
    assert!(places.iter().filter(|x| **x > 3500.0).count() > 10);
    // It stands at the door until that opens, and then it goes on.
    let at_the_door = way[OPENS as usize - 1];
    assert!(
        (at_the_door.at[0] - 4981.875).abs() < 0.1,
        "{at_the_door:?}"
    );
    assert!(at_the_door.motion.speed[0].abs() < 0.1);
    assert!(way[TICKS as usize - 1].at[0] > 6500.0);

    let there: Vec<_> = against_the_slope[60..].iter().collect();
    assert!(
        there
            .iter()
            .all(|body| body.motion.on_ground && body.at[1] < 3080.0)
    );
    assert!(
        there[there.len() - 1].at[0] > 3000.0,
        "it goes along the slope"
    );
    assert!(game.cache.late() > 1, "the tick had to make solids itself");
    assert_eq!(game.hash().to_hex(), STATE);
}

/// All solids are there before anybody comes near, made on another thread.
#[test]
fn solids_that_are_made_beforehand_change_nothing() {
    let warm = |game: Game, tick: u32| {
        // Nobody keeps them for ever, so they come again.
        if tick.is_multiple_of(500) {
            let cells = (-2..=3).flat_map(|x| (-2..=2).map(move |y| cell([x, y])));
            let asked: Vec<_> = cells.map(|cell| (cell, game.contents(cell))).collect();
            let cache = Arc::clone(&game.cache);
            let make = move || {
                for (cell, contents) in asked {
                    cache.warm(Arc::new(Solids::of(cell, contents)));
                }
            };
            thread::spawn(make).join().unwrap();
        }
        game
    };
    let game = go(warm, |_, _| ());
    assert_eq!(game.hash().to_hex(), STATE);
    // Only the door was a surprise.
    assert_eq!(game.cache.late(), 1);
}

/// Somebody hands in solids all the time that are not those of the state any more, or not yet.
#[test]
fn solids_that_are_out_of_date_change_nothing() {
    let disturb = |game: Game, tick: u32| {
        if tick.is_multiple_of(7) {
            let empty = Contents::default();
            let cell = cell([i32::from(tick.is_multiple_of(2)), 0]);
            game.cache.warm(Arc::new(Solids::of(cell, empty)));
        }
        game
    };
    let game = go(disturb, |_, _| ());
    assert_eq!(game.hash().to_hex(), STATE);
    assert!(game.cache.late() > 200);
}

/// While it falls, while it flies and while it stands at the door, the game is saved, and another one goes on.
#[test]
fn a_save_in_the_middle_changes_nothing() {
    let mut fell = false;
    let save = |game: Game, tick: u32| {
        let falls = game.body(1).at[0] > 3400.0 && !game.body(1).motion.on_ground;
        let now = falls && !fell;
        fell |= falls;
        if now || [THROWN + 10, OPENS - 1].contains(&tick) {
            game.saved_and_loaded()
        } else {
            game
        }
    };
    assert_eq!(go(save, |_, _| ()).hash().to_hex(), STATE);
    assert!(fell);
}

/// A guest works out where a body will be with the same function and with solids of his own.
#[test]
fn whoever_asks_the_function_beforehand_gets_what_the_tick_gives() {
    let cache = SolidsCache::new();
    let mut told = [None; 3];
    let ask = |game: &Game, tick: u32| {
        for number in 1..=3 {
            let body = game.body(number);
            let answer = &mut told[number as usize - 1];
            if let Some(answer) = answer.take() {
                assert_eq!(answer, body, "tick {tick}");
            }
            // Of the next tick he knows the wish when nothing new is said.
            let next = tick + 1;
            if !next.is_multiple_of(20) && next != OPENS && next != THROWN {
                let near = CellKey::at(WORLD, false, body.at).unwrap();
                let solids = cache.around(near, |cell| game.contents(cell));
                let (wish, rules) = (game.person(number).wish, Rules::default());
                *answer = Some(step_body(body, wish, &rules, seconds_per_tick(), &solids));
            }
        }
    };
    go(|game, _| game, ask);
}

/// A game in which nothing changes writes nothing, so nobody has to be told of anything.
#[test]
fn a_body_at_rest_is_no_change() {
    let mut game = new();
    for _ in 0..200 {
        game.tick();
    }
    let before = game.sim.world().tick();
    for _ in 0..3 {
        game.tick();
    }
    let stores = game.sim.world().stores();
    let motion = nvsim_physics::stores::motion::MOTION;
    assert_eq!(stores.get(motion).changed_since(before).changed, []);
    let people = stores.get(game::PEOPLE);
    assert_eq!(people.changed_since(before).changed, []);
    assert_eq!(stores.get(motion).len(), 3);
}

// SPDX-License-Identifier: GPL-3.0-only

//! A made-up world to walk in, and a simulation of one body in it that answers when a test wants it to.

use std::cell::Cell;
use std::collections::BTreeMap;

use nvdata_land::heights::decode_vhgt;
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::FormId;
use nvsim_actors::Look;
use nvsim_actors::PersonRow;
use nvsim_actors::stores::wishes::HOLDS;
use nvsim_physics::{Body, CellKey, Contents, Rules, SolidsCache, Thing};
use nvsim_testkit::id;
use nvsim_world::Position;

use super::{Mover, body_of, with};
use crate::wish::Wish;

/// The worldspace. Its cells are the two at the zero of the world and to the east of it.
pub const WORLD: FormId = FormId::MAX;
/// How long a tick is.
pub const TICK: f32 = 1.0 / 60.0;

/// Where a body can start. All of them go to the east from there.
pub const FLAT: [f32; 3] = [500.0, 1500.0, 0.125];
/// A wall across the way, 400 units further on.
pub const TO_THE_WALL: [f32; 3] = [800.0, 1000.0, 0.125];
/// Three steps up and down again.
pub const TO_THE_STEPS: [f32; 3] = [900.0, 2000.0, 0.125];
/// A slope of a quarter of a right angle and more, and a plain above it.
pub const TO_THE_SLOPE: [f32; 3] = [900.0, 3400.0, 0.125];
/// A slope that begins in one cell and ends in the next one.
pub const TO_THE_BORDER: [f32; 3] = [3500.0, 400.0, 0.125];

pub struct World {
    cells: BTreeMap<CellKey, Contents>,
    cache: SolidsCache,
    /// How often somebody asked for solids.
    pub asked: Cell<u32>,
    pub space: FormId,
}

fn block(local: u32, low: [f32; 3], high: [f32; 3]) -> Thing {
    Thing {
        id: id(0, local),
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        size: 1.0,
        low,
        high,
        shapes: None,
    }
}

impl World {
    pub fn new() -> Self {
        let wall = block(1, [1200.0, 900.0, -10.0], [1300.0, 1100.0, 300.0]);
        let steps = (0_u8..5).map(|number| {
            let (from, high) = (
                1100.0 + 60.0 * f32::from(number),
                24.0 * f32::from(3 - number.abs_diff(2)),
            );
            let (low, high) = ([from, 1900.0, -10.0], [from + 60.0, 2100.0, high]);
            block(10 + u32::from(number), low, high)
        });
        let mut things: Vec<_> = steps.chain([wall]).collect();
        // Boxes beside the ways, so that there is something to look through.
        things.extend((0_u8..200).map(|number| {
            let [x, y] = [number % 20, number / 20].map(f32::from);
            let (x, y) = (180.0 * x + 100.0, 2250.0 + 40.0 * y);
            block(
                100 + u32::from(number),
                [x, y, 0.0],
                [x + 30.0, y + 30.0, 90.0],
            )
        }));
        let things = [things, Vec::new()];
        let cells = (0_i16..).zip(things).map(|(number, things)| {
            let height = |x: usize, y: usize| {
                let x = i16::try_from(x).unwrap() + 32 * number;
                let (from, rise) = if y >= 24 { (10, 64) } else { (28, 32) };
                f32::from((x - from).clamp(0, 8) * rise)
            };
            let heights = encode_vhgt(&Heights::from_fn(height));
            let contents = Contents {
                land: Some(decode_vhgt(&heights).unwrap().into()),
                things: things.into(),
            };
            let grid = Some([i32::from(number), 0]);
            (CellKey { space: WORLD, grid }, contents)
        });
        Self {
            cells: cells.collect(),
            cache: SolidsCache::new(),
            asked: Cell::new(0),
            space: WORLD,
        }
    }

    pub fn mover(&self) -> Mover<'_> {
        let contents = |cell: CellKey| {
            let cell = CellKey {
                space: WORLD,
                ..cell
            };
            self.cells.get(&cell).cloned().unwrap_or_default()
        };
        Mover {
            space: self.space,
            room: false,
            rules: Rules::default(),
            seconds: TICK,
            solids: Box::new(move |cell| {
                self.asked.set(self.asked.get() + 1);
                self.cache.around(cell, contents)
            }),
        }
    }
}

/// Somebody who stands there on something.
pub fn stands(at: [f32; 3]) -> PersonRow {
    PersonRow::standing(Position::new(at).unwrap(), Look::level(EAST))
}

/// Whoever looks there looks to the east.
pub const EAST: u16 = 16_384;

pub const STAND: Wish = Wish {
    direction: 0,
    share: 0,
    look: match Look::new(EAST, 0) {
        Ok(look) => look,
        Err(_) => panic!("it is a look"),
    },
    jump: false,
};
/// To the east at full speed.
pub const RUN: Wish = Wish {
    share: 255,
    ..STAND
};

/// What a simulation knows of the player: the body, and what it wants. It takes the commands of a tick as `nvsim-actors`
/// does.
#[derive(Clone)]
pub struct Simulated {
    pub row: PersonRow,
    wish: Wish,
    /// How many ticks ago that came.
    age: u64,
    /// The world rests: nobody moves, and nobody wants anything afterwards.
    pub rests: bool,
}

impl Simulated {
    pub fn new(row: PersonRow) -> Self {
        Self {
            row,
            wish: STAND,
            age: 0,
            rests: false,
        }
    }

    /// Makes a tick with these wishes of the player, and gives the row after it.
    pub fn tick(&mut self, world: &World, wishes: &[Wish]) -> PersonRow {
        self.age += 1;
        if let Some(last) = wishes.last() {
            (self.wish, self.age) = (*last, 0);
            // The last wish counts, and no jump is lost.
            self.wish.jump = wishes.iter().any(|wish| wish.jump);
        }
        if self.age >= HOLDS {
            self.wish.share = 0;
        }
        self.row.look = self.wish.look;
        let mut body = body_of(&self.row);
        if self.rests {
            self.wish = Wish {
                look: self.wish.look,
                ..STAND
            };
            body.motion.speed = [0.0; 3];
        } else {
            body = step(world, body, self.wish);
        }
        self.wish.jump = false;
        self.row = with(&self.row, body);
        self.row
    }
}

/// One tick of a body.
pub fn step(world: &World, body: Body, wish: Wish) -> Body {
    world.mover().step(body, wish, &mut BTreeMap::new())
}

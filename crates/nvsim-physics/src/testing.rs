// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a made-up world, and a body that goes through it.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_land::heights::{CellHeights, decode_vhgt};
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::FormId;
use nvsim_core::{FormKinds, FormTable, Start, Stores};
use nvsim_testkit::{Plugins, schema};

use crate::cell::CellKey;
use crate::mover::{Body, Wish, step_body};
use crate::rules::Rules;
use crate::solids::{Contents, Solids, Thing};
use crate::{SolidsCache, seconds_per_tick};

/// The worldspace of these tests.
pub const WORLD: FormId = FormId::MAX;

pub fn id(local: u32) -> FormId {
    nvsim_testkit::id(0, local)
}

/// The stores of this domain, empty.
pub fn stores() -> Stores {
    let plugins = Plugins::new(&[]);
    let open = |plugin: &_| plugins.open(plugin);
    let kinds = FormKinds::new();
    let table = FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open);
    let table = Arc::new(table.unwrap().0);
    let mut start = Start::new(&table);
    crate::stores::register(&mut start);
    start.finish().unwrap()
}

/// Land whose heights a function gives, by the points from the west and from the south. They are rounded to 8 units.
pub fn land(height: impl Fn(u16, u16) -> f32) -> Arc<CellHeights> {
    let point = |number: usize| u16::try_from(number).unwrap();
    let heights = Heights::from_fn(|x, y| height(point(x), point(y)));
    decode_vhgt(&encode_vhgt(&heights)).unwrap().into()
}

/// A box between two corners, along the axes of the world.
pub fn block(local: u32, low: [f32; 3], high: [f32; 3]) -> Thing {
    Thing {
        id: id(local),
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        low,
        high,
    }
}

/// What is in the cells of a world.
#[derive(Default)]
pub struct World {
    pub cells: BTreeMap<CellKey, Contents>,
    pub rules: Rules,
}

impl World {
    /// One cell with this land and these things, whose corner is at zero.
    pub fn new(land: Option<Arc<CellHeights>>, things: &[Thing]) -> Self {
        Self::default().with([0, 0], land, things)
    }

    /// Flat land at the height 0 with these things on it.
    pub fn flat(things: &[Thing]) -> Self {
        Self::new(Some(land(|_, _| 0.0)), things)
    }

    pub fn with(
        mut self,
        grid: [i32; 2],
        land: Option<Arc<CellHeights>>,
        things: &[Thing],
    ) -> Self {
        let things = things.into();
        self.cells.insert(at(grid), Contents { land, things });
        self
    }

    pub fn solids(&self, at: [f32; 3]) -> Vec<Arc<Solids>> {
        let cell = CellKey::at(WORLD, false, at).unwrap();
        let contents = |cell| self.cells.get(&cell).cloned().unwrap_or_default();
        SolidsCache::new().around(cell, contents)
    }

    /// The height of the ground.
    pub fn ground(&self, at: [f32; 3]) -> Option<f32> {
        let solids = self.solids(at);
        solids.iter().find_map(|solids| solids.ground_below(at))
    }

    pub fn step(&self, body: Body, wish: Wish) -> Body {
        let solids = self.solids(body.at);
        step_body(body, wish, &self.rules, seconds_per_tick(), &solids)
    }

    /// Every place of a body that goes one way for so many ticks.
    pub fn go(&self, body: Body, walk: [f32; 2], ticks: usize) -> Vec<Body> {
        let jump = false;
        let wish = Wish { walk, jump };
        let steps = std::iter::successors(Some(body), |body| Some(self.step(*body, wish)));
        steps.skip(1).take(ticks).collect()
    }

    /// Where a body is after that.
    pub fn after(&self, body: Body, walk: [f32; 2], ticks: usize) -> Body {
        *self.go(body, walk, ticks).last().unwrap()
    }

    /// A body that was put here and has come to rest.
    pub fn resting(&self, at: [f32; 3]) -> Body {
        let motion = crate::Motion::default();
        let body = self.after(Body { at, motion }, [0.0; 2], 300);
        assert!(body.motion.on_ground, "{body:?}");
        body
    }
}

pub fn at(grid: [i32; 2]) -> CellKey {
    let (space, grid) = (WORLD, Some(grid));
    CellKey { space, grid }
}

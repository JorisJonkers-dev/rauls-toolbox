// SPDX-License-Identifier: GPL-3.0-only

//! [`NeededSoon`]: what the ticks to come need and nobody has made yet.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use nvsim_physics::{CellKey, Contents, Solids, SolidsCache};
use nvsim_world::CellPlace;
use nvsim_world::stores::attended::{CENTRES, SIDE, side};

use crate::Simulation;
use crate::ground::key_of;
use crate::models::Models;
use crate::skeletons::{Bodies, Falls};

/// How many rings of cells are made ready around those in which bodies move. What holds a body is also in the cells beside
/// its own, which is the first ring. The second is for who walks on: at the speed of somebody who runs it is there for more
/// than ten seconds before it is the first one.
const BEYOND: i32 = 2;
/// How many cells of an expected place are in one piece. Somebody waits for all of them, and asks only once in a frame.
const AT_ONCE: usize = 16;

/// What the ticks to come need and nobody has made yet: the models of the things around every player, what is solid in the
/// cells there, and what the people there need to fall down.
///
/// A tick makes for itself what is not there, so no result depends on this. It only says how long the tick takes. Whoever
/// runs a simulation keeps one of these, asks it between two ticks, and makes what it gives on another thread.
#[derive(Debug, Default)]
pub struct NeededSoon {
    /// Around which cells of players `cells` lie, and how far.
    around: (Vec<CellPlace>, i32),
    /// The nearest first.
    cells: Vec<CellKey>,
    /// Somebody goes there soon.
    expected: Option<CellPlace>,
    /// The cells that hold a body there, and the cells beside those.
    first: Vec<CellKey>,
    is_ready: bool,
}

/// A piece of what is needed soon, to be made on any thread.
pub struct NeededPiece(Vec<Work>);

enum Work {
    Models(Arc<Models>, BTreeSet<Arc<str>>),
    Solids(Arc<SolidsCache>, CellKey, Contents),
    Bodies(Arc<Bodies>, Vec<Falls>),
}

impl fmt::Debug for NeededPiece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut pieces = f.debug_list();
        for work in &self.0 {
            match work {
                Work::Models(_, paths) => pieces.entry(&format_args!("{} models", paths.len())),
                Work::Solids(_, cell, _) => {
                    pieces.entry(&format_args!("what is solid in {cell:?}"))
                }
                Work::Bodies(_, falls) => pieces.entry(&format_args!("{} bodies", falls.len())),
            };
        }
        pieces.finish()
    }
}

impl NeededPiece {
    /// Makes it. The simulation it is from can make ticks meanwhile, or be gone.
    pub fn make(self) {
        for work in self.0 {
            match work {
                Work::Models(models, paths) => paths.iter().for_each(|path| models.warm(path)),
                Work::Solids(cache, cell, contents) => {
                    cache.warm(Arc::new(Solids::of(cell, contents)));
                }
                Work::Bodies(bodies, falls) => falls.into_iter().for_each(|it| bodies.warm(it)),
            }
        }
    }
}

impl NeededSoon {
    /// Somebody goes to this cell soon by a way that nobody can see here, such as a fast journey. What is needed there comes
    /// before all else, until something else is expected.
    pub fn expect(&mut self, cell: Option<CellPlace>) {
        if self.expected == cell {
            return;
        }
        self.expected = cell;
        self.is_ready = false;
        self.first.clear();
    }

    /// Whether the last [`next`](Self::next) found all there that a tick needs which brings somebody to the expected cell.
    #[must_use]
    pub const fn is_ready(&self) -> bool {
        self.is_ready
    }

    /// The piece that is needed next. Nothing when all is there. The same piece comes again until it is made.
    pub fn next(&mut self, simulation: &Simulation) -> Option<NeededPiece> {
        let (world, ground) = (simulation.sim.world(), &simulation.ground);
        ground.look(world);
        self.follow(simulation);
        let work = |cell: &CellKey| {
            let unread = ground.unread(world, *cell);
            if !unread.is_empty() {
                return Some(Work::Models(Arc::clone(ground.models()), unread));
            }
            let contents = ground.contents(world, *cell);
            let cache = ground.cache();
            if !cache.keeps(*cell, &contents) {
                return Some(Work::Solids(Arc::clone(cache), *cell, contents));
            }
            // Somebody can die in any tick, and more seldom than a body moves.
            let falls = ground.unmade(world, *cell);
            (!falls.is_empty()).then(|| Work::Bodies(Arc::clone(ground.bodies()), falls))
        };
        let first: Vec<_> = self.first.iter().filter_map(work).take(AT_ONCE).collect();
        self.is_ready = self.expected.is_some() && first.is_empty();
        if !first.is_empty() {
            return Some(NeededPiece(first));
        }
        let next = self.cells.iter().find_map(work)?;
        Some(NeededPiece(vec![next]))
    }

    /// Works out anew which cells count, when a player is in another cell: those around the players, and then those into
    /// which a door near a player leads.
    fn follow(&mut self, simulation: &Simulation) {
        let (world, ground) = (simulation.sim.world(), &simulation.ground);
        let stores = world.stores();
        let centres = stores.get(CENTRES).iter().map(|(_, centre)| *centre);
        let reach = i32::from(side(stores.get(SIDE)).cells() / 2);
        if let Some(expected) = self.expected.filter(|_| self.first.is_empty()) {
            let mut first: Vec<_> = rings(key_of(expected), reach + 1).collect();
            first.sort_unstable();
            self.first = first.into_iter().map(|(_, cell)| cell).collect();
        }
        let around = (centres.collect::<Vec<_>>(), reach + BEYOND);
        if self.around == around {
            return;
        }
        let (centres, far) = &around;
        let centres = centres.iter().map(|centre| key_of(*centre));
        let mut cells: Vec<_> = centres.flat_map(|centre| rings(centre, *far)).collect();
        let near = cells.iter().filter(|(ring, _)| *ring <= 1);
        let behind = near.flat_map(|(_, cell)| ground.behind_doors(world, *cell));
        let behind = behind.flat_map(|cell| rings(cell, 1));
        let last = far.unsigned_abs() + 1;
        let behind: Vec<_> = behind.map(|(ring, cell)| (last + ring, cell)).collect();
        cells.extend(behind);
        cells.sort_unstable();
        // One that counts twice counts where it is nearer.
        let mut known = BTreeSet::new();
        let cells = cells.into_iter().map(|(_, cell)| cell);
        self.cells = cells.filter(|cell| known.insert(*cell)).collect();
        self.around = around;
    }
}

/// The cells around this one, each with how many rings it is away. A room has none around it.
fn rings(cell: CellKey, far: i32) -> impl Iterator<Item = (u32, CellKey)> {
    let far = if cell.grid.is_some() { far } else { 0 };
    let ways = (-far..=far).flat_map(move |east| (-far..=far).map(move |north| [east, north]));
    ways.filter_map(move |[east, north]| {
        let ring = east.unsigned_abs().max(north.unsigned_abs());
        let Some([x, y]) = cell.grid else {
            return Some((ring, cell));
        };
        let grid = Some([x.checked_add(east)?, y.checked_add(north)?]);
        Some((ring, CellKey { grid, ..cell }))
    })
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_physics::{Body, Motion, Rules, Wish, seconds_per_tick, step_body};
    use nvsim_testkit::records::{self, WORLD, healthy, joins};
    use nvsim_testkit::{Plugins, id};
    use nvsim_world::Space;
    use nvsim_world::stores::attended::CENTRES;

    use super::*;
    use crate::made_models::{STATIC, blocks, file};
    use crate::testing::{lab, simulation};

    const CRATE: u32 = 7;
    const PERSON: u32 = 8;
    const DOOR: u32 = 9;

    /// A world with one cell: a crate in it, and a person to play.
    fn plugins() -> Plugins {
        let stat = RecordSpec::new(b"STAT", CRATE).sub(b"MODL", b"crate.nif\0");
        let person = healthy(RecordSpec::new(b"NPC_", PERSON), 100);
        let door = RecordSpec::new(b"DOOR", DOOR).sub(b"MODL", b"door.nif\0");
        let mut plugin = PluginFile::new();
        for record in [stat, person, door] {
            plugin = plugin.group(GroupSpec::top(&record.sig).record(record));
        }
        // A crate that is not turned, so that its box stands as it is drawn.
        let data = [8.0f32, 8.0, 0.0, 0.0, 0.0, 0.0].map(f32::to_le_bytes);
        let crate_ = RecordSpec::new(b"REFR", 0x10)
            .sub(b"NAME", &CRATE.to_le_bytes())
            .sub(b"DATA", &data.concat());
        // A door that leads nowhere and is not locked: it is drawn, and it holds nobody.
        let data = [300.0f32, 300.0, 0.0, 0.0, 0.0, 0.0].map(f32::to_le_bytes);
        let door = RecordSpec::new(b"REFR", 0x11)
            .sub(b"NAME", &DOOR.to_le_bytes())
            .sub(b"DATA", &data.concat());
        let plugin = plugin.group(records::world(vec![vec![crate_, door]]));
        Plugins::from_files(&[("Base.esm", plugin)])
    }

    /// Makes everything that is needed soon.
    fn make_all(needed: &mut NeededSoon, game: &Simulation) {
        let mut made = 0;
        while let Some(piece) = needed.next(game) {
            piece.make();
            made += 1;
            assert!(made < 1000, "the same piece comes again after it was made");
        }
    }

    #[test]
    fn a_cell_asked_before_the_models_are_there_is_asked_anew() {
        let mut game = simulation(&plugins());
        // A player comes in, so that the cells around him are asked.
        lab::send(&mut game, 1, joins(0, PERSON, [100.0, 100.0, 40.0]).into());
        game.sim_mut().run(1, |_| ());
        let centres = game.sim().world().stores().get(CENTRES);
        assert_eq!(centres.iter().count(), 1);

        // What is needed soon is asked and made before anybody says where the files are, and so are the walls for the light.
        let mut needed = NeededSoon::default();
        make_all(&mut needed, &game);
        let middle = [300.0, 300.0, 0.0];
        assert!(
            game.walls_around(Space::World(id(0, WORLD)), middle)
                .is_ok()
        );

        // Then the models come, and what is needed soon is asked and made again.
        let bytes = file(&blocks(&[([-5.0; 3], [5.0; 3])], STATIC), None);
        let game = game.with_models(move |_| Ok(bytes.clone()));
        make_all(&mut needed, &game);

        // The crate is solid now, and a body is held by it and not by the land alone.
        let world = game.sim().world();
        game.ground.look(world);
        let cell = CellKey {
            space: id(0, WORLD),
            grid: Some([0, 0]),
        };
        assert_eq!(game.ground.contents(world, cell).things.len(), 1);
        // The door holds nobody, and it stops light all the same.
        let doors = game.ground.doors(world, cell).unwrap();
        assert_eq!(doors.top_of_things([middle[0], middle[1]]), Some(5.0));
        let solids = game.ground.around(world, cell);
        let mut body = Body {
            at: [8.0, 8.0, 40.0],
            motion: Motion::default(),
        };
        for _ in 0..60 {
            body = step_body(
                body,
                Wish::default(),
                &Rules::default(),
                seconds_per_tick(),
                &solids,
            );
        }
        // The top of the crate is at 5, and the land under it is lower.
        assert!((body.at[2] - 5.0).abs() < 0.2, "{body:?}");
    }
}

// SPDX-License-Identifier: GPL-3.0-only

//! A small game that has this domain and two stores of its own: who is where, and doors that somebody moves.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_land::heights::{CellHeights, decode_vhgt};
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Change, CommandEnvelope, CommandSource, DomainSection as _, FormKinds, FormTable,
    Grants, Guarded, HashState, Level, Permission, Precision, Refusal, Schedule, SimLoop,
    SimSystem, SimWorld, Start, StateHash, StoreKey, Stores, TickClock,
};
use nvsim_physics::stores::motion::MOTION;
use nvsim_physics::{
    Around, Body, CellKey, Contents, Move, Moving, PhysicsCommand, PhysicsEvent, PhysicsSection,
    Rules, SolidsCache, Thing, Wish,
};
use nvsim_save::{SaveFile, SaveHeader, SessionKeys};
use nvsim_testkit::{Plugins, id, schema};

/// Everybody who has a body.
pub const PEOPLE: StoreKey<Person> = StoreKey::new("test.people");
/// Where every door is.
pub const DOORS: StoreKey<Door> = StoreKey::new("test.doors");

/// The worldspace.
pub const WORLD: FormId = FormId::MAX;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Person {
    pub at: [f32; 3],
    pub wish: Wish,
}

impl HashState for Person {
    fn hash_state(&self, hash: &mut StateHash) {
        let numbers = self.at.iter().chain(&self.wish.walk);
        numbers.for_each(|number| hash.put(number));
        hash.put(&self.wish.jump);
    }
}

/// Where a door is.
#[derive(Debug, Clone, Copy)]
pub struct Door([f32; 3]);

impl HashState for Door {
    fn hash_state(&self, hash: &mut StateHash) {
        self.0.iter().for_each(|number| hash.put(number));
    }
}

/// What can be told to this game.
#[derive(Debug, Clone)]
pub enum Order {
    /// Somebody wants something from now on.
    Wish(FormId, Wish),
    /// What this domain can do.
    Physics(PhysicsCommand),
    /// A door is somewhere else from now on.
    Door(FormId, [f32; 3]),
}

const TELL: Permission = Permission::new("test.tell", Level::Write);

impl Guarded for Order {
    fn permission(&self) -> Permission {
        match self {
            Self::Wish(..) | Self::Door(..) => TELL,
            Self::Physics(command) => command.permission(),
        }
    }
}

/// What never moves, and the box of a door.
#[derive(Debug, Default)]
pub struct World {
    pub cells: BTreeMap<CellKey, Contents>,
    /// The two corners of every door, seen from where it is.
    pub door: [[f32; 3]; 2],
}

impl World {
    /// What is in a cell when the doors are there.
    pub fn contents<'a>(
        &self,
        cell: CellKey,
        doors: impl Iterator<Item = (FormId, &'a Door)>,
    ) -> Contents {
        let mut contents = self.cells.get(&cell).cloned().unwrap_or_default();
        let here = doors.filter(|(_, door)| CellKey::at(WORLD, false, door.0) == Some(cell));
        let doors: Vec<_> = here
            .map(|(id, Door(at))| {
                let (at, [low, high]) = (*at, self.door);
                let turn = [0.0, 0.0, 0.0, 1.0];
                #[rustfmt::skip]
                let door = Thing { id, at, turn, size: 1.0, low, high, shapes: None };
                door
            })
            .collect();
        if !doors.is_empty() {
            contents.things = contents.things.iter().cloned().chain(doors).collect();
        }
        contents
    }
}

struct Answers(Arc<World>);

impl Around<PhysicsEvent> for Answers {
    fn access(&self, access: Access) -> Access {
        access.writes(PEOPLE).reads(DOORS)
    }

    fn bodies(&self, change: &Change<'_, PhysicsEvent>) -> Option<Vec<Moving>> {
        let people = change.read(PEOPLE).iter();
        let moving = |(id, person): (FormId, &Person)| Moving {
            id,
            space: WORLD,
            room: false,
            at: person.at,
            wish: person.wish,
        };
        Some(people.map(moving).collect())
    }

    fn contents(&self, change: &Change<'_, PhysicsEvent>, cell: CellKey) -> Contents {
        self.0.contents(cell, change.read(DOORS).iter())
    }

    fn moved(&self, change: &mut Change<'_, PhysicsEvent>, body: FormId, to: [f32; 3]) {
        if let Some(person) = change.write(PEOPLE).get_mut(body) {
            person.at = to;
        }
    }
}

/// The game.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    pub world: Arc<World>,
    pub cache: Arc<SolidsCache>,
    pub sim: SimLoop<Order, PhysicsEvent>,
    sent: u64,
}

impl Game {
    pub fn new(world: &Arc<World>, people: &[[f32; 3]], doors: &[[f32; 3]]) -> Self {
        // Only for its name: the ids of the people and of the doors are of this plugin.
        let plugins = Plugins::new(&[("Hills.esm", &[], &[])]);
        let open = |plugin: &_| plugins.open(plugin);
        let kinds = FormKinds::new();
        let table = FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open);
        let table = Arc::new(table.unwrap().0);
        let cache = Arc::new(SolidsCache::new());
        let around = Answers(Arc::clone(world));
        let mover = Move::new(around, Rules::default(), Arc::clone(&cache));
        let systems: [Box<dyn SimSystem<PhysicsEvent>>; 1] = [Box::new(mover)];
        let apply = |order: &Order, change: &mut Change<'_, PhysicsEvent>| {
            match order {
                Order::Wish(id, wish) => {
                    let mut people = change.write(PEOPLE);
                    people.get_mut(*id).ok_or(Refusal::Impossible {
                        reason: "nobody".to_owned(),
                    })?;
                    people.get_mut(*id).unwrap().wish = *wish;
                }
                Order::Physics(command) => return command.apply(change),
                Order::Door(id, at) => {
                    change.write(DOORS).insert(*id, Door(*at));
                }
            }
            Ok(None)
        };
        let wish = Wish::default();
        let people = people.iter().map(|at| Person { at: *at, wish });
        let stores = stores(
            &table,
            people.zip(1..).map(|(it, number)| (id(0, number), it)),
            doors
                .iter()
                .zip(101..)
                .map(|(at, number)| (id(0, number), Door(*at))),
        );
        let gate = Grants::new()
            .with(CommandSource::Lab, TELL)
            .with(CommandSource::Lab, nvsim_physics::WRITE);
        let sim = SimWorld::new(stores, Schedule::new(systems).unwrap(), apply, gate, 4).unwrap();
        Self {
            sim: SimLoop::new(sim, TickClock::default(), Vec::new()),
            world: Arc::clone(world),
            plugins,
            table,
            cache,
            sent: 0,
        }
    }

    /// Tells the game something for its next tick.
    pub fn tell(&mut self, command: Order) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command,
        };
        self.sim.queue(envelope).unwrap();
    }

    pub fn tick(&mut self) {
        self.sim.run(1, |_| ());
    }

    fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    pub fn person(&self, number: u32) -> Person {
        *self.stores().get(PEOPLE).get(id(0, number)).unwrap()
    }

    /// Somebody's place and motion.
    pub fn body(&self, number: u32) -> Body {
        let motion = self.stores().get(MOTION).get(id(0, number)).copied();
        let motion = motion.unwrap_or_default();
        let at = self.person(number).at;
        Body { at, motion }
    }

    /// What is in a cell now.
    pub fn contents(&self, cell: CellKey) -> Contents {
        let doors = self.stores().get(DOORS).iter();
        self.world.contents(cell, doors)
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    /// A new game that goes on from a save of this one. The motion goes through the bytes of a save, and the two stores of
    /// the test are copied.
    pub fn saved_and_loaded(&self) -> Self {
        let keys = SessionKeys::new(self.plugins.order());
        let mut save = SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: self.plugins.order().iter().cloned().collect(),
            tick: self.sim.world().tick().0,
        });
        let section = PhysicsSection::of(self.stores(), &keys, PhysicsSection::default()).unwrap();
        save.put::<PhysicsSection>(&section, &keys).unwrap();
        let read = save.get::<PhysicsSection>(&keys).unwrap().unwrap();
        assert_eq!(read, section);

        let mut new = Self::new(&self.world, &[], &[]);
        let people = self.stores().get(PEOPLE).iter();
        let doors = self.stores().get(DOORS).iter();
        let mut stores = stores(
            &new.table,
            people.map(|(id, person)| (id, *person)),
            doors.map(|(id, door)| (id, *door)),
        );
        let asleep = read.restore(&mut stores, &keys);
        assert_eq!(asleep, PhysicsSection::default());
        new.sim.load(self.sim.core(), stores);
        new.sent = self.sent;
        new
    }
}

fn stores(
    table: &Arc<FormTable>,
    people: impl Iterator<Item = (FormId, Person)>,
    doors: impl Iterator<Item = (FormId, Door)>,
) -> Stores {
    let mut start = Start::new(table);
    nvsim_physics::stores::register(&mut start);
    start.store(PEOPLE, people);
    start.store(DOORS, doors);
    start.finish().unwrap()
}

/// Land whose heights a function gives, by the points from the west and from the south. They are rounded to 8 units.
pub fn land(height: impl Fn(u16, u16) -> f32) -> Arc<CellHeights> {
    let point = |number: usize| u16::try_from(number).unwrap();
    let heights = Heights::from_fn(|x, y| height(point(x), point(y)));
    decode_vhgt(&encode_vhgt(&heights)).unwrap().into()
}

/// A box between two corners of the world.
pub fn block(number: u32, low: [f32; 3], high: [f32; 3]) -> Thing {
    Thing {
        id: id(0, number),
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        size: 1.0,
        low,
        high,
        shapes: None,
    }
}

pub fn cell(grid: [i32; 2]) -> CellKey {
    let (space, grid) = (WORLD, Some(grid));
    CellKey { space, grid }
}

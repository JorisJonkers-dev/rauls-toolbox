// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: made-up records of weathers, climates, regions, cells and worldspaces, and a game
//! of them that has this domain, the clock and nothing that moves.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Access, Change, CommandEnvelope, CommandSource, DomainSection, FormKinds, FormProblem,
    FormTable, Grants, Guarded, Permission, Precision, Schedule, SimLoop, SimSystem, SimWorld,
    Start, Stores, Tick, TickClock,
};
use nvsim_save::{SaveFile, SaveHeader, SessionKeys};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, object, placed, schema, worldspace};
use nvsim_time::TimeEvent;
use nvsim_time::stores::clock::{CLOCK, pass};
use nvsim_world::CellPlace;
use nvsim_world::stores::attended::CENTRES;

use crate::stores::shown::{SHOWN, Shown};
use crate::{Around, WeatherEvent, WeatherSection, Weathers};

/// The form of the first plugin with this number.
pub fn of(local: u32) -> FormId {
    id(0, local)
}

/// A weather for so many times of the day. The colour of a kind at a time has the kind for red, the time for green and 7 for blue. Its wind is its class
/// times 10.
pub fn weather(local: u32, times: u8, class: u8) -> RecordSpec {
    let colors = |rows: u8| -> Vec<u8> {
        let all = (0..rows).flat_map(|row| (0..times).map(move |time| [row, time, 7, 0]));
        all.flatten().collect()
    };
    let fog = [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0].map(f32::to_le_bytes);
    let data = [
        class * 10,
        0,
        0,
        30,
        40,
        50,
        60,
        70,
        80,
        90,
        100,
        class,
        1,
        2,
        3,
    ];
    RecordSpec::new(b"WTHR", local)
        .sub(b"NAM0", &colors(10))
        .sub(b"PNAM", &colors(4))
        .sub(b"FNAM", &fog.concat())
        .sub(b"DATA", &data)
}

/// A list of weathers, each with its chance and its global, or 0 for none.
pub fn listed(all: &[(u32, i32, u32)]) -> Vec<u8> {
    let bytes = all.iter().map(|(weather, chance, global)| {
        [
            weather.to_le_bytes(),
            chance.to_le_bytes(),
            global.to_le_bytes(),
        ]
        .concat()
    });
    bytes.flatten().collect()
}

/// A climate with these weathers and the six numbers of its times.
pub fn climate(local: u32, all: &[(u32, i32, u32)], times: [u8; 6]) -> RecordSpec {
    RecordSpec::new(b"CLMT", local)
        .sub(b"WLST", &listed(all))
        .sub(b"TNAM", &times)
}

/// A region with these weathers.
pub fn region(local: u32, priority: u8, overrides: bool, all: &[(u32, i32, u32)]) -> RecordSpec {
    let head = [3, 0, 0, 0, u8::from(overrides), priority, 0, 0];
    RecordSpec::new(b"REGN", local)
        .sub(b"RDAT", &head)
        .sub(b"RDWT", &listed(all))
}

/// The table of these plugins, and what is wrong with them.
pub fn table(plugins: &Plugins) -> (FormTable, Vec<FormProblem>) {
    let mut kinds = FormKinds::new();
    crate::forms::register(&mut kinds);
    nvsim_world::forms::register(&mut kinds);
    nvsim_script::forms::register(&mut kinds);
    nvsim_time::forms::register(&mut kinds);
    let open = |plugin: &_| plugins.open(plugin);
    FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap()
}

/// What is on when somebody is in one of these.
pub const FINE: u32 = 0x10;
pub const RAIN: u32 = 0x11;
pub const SNOW: u32 = 0x12;
pub const DUST: u32 = 0x13;
/// A global that the first climate asks for its rain.
pub const NIGHT: u32 = 0x30;
/// The climate of the first worldspace, and that of the second one.
pub const MILD: u32 = 0x40;
pub const COLD: u32 = 0x41;
/// A climate of no place, with a weather and a global that no plugin has.
pub const TORN: u32 = 0x44;
/// Two regions of the first worldspace. The cell to the east of the middle is in both, and the one after it in the first
/// alone.
pub const NORTH: u32 = 0x42;
pub const EAST: u32 = 0x43;
/// Three worldspaces. The third takes the climate of the first.
pub const WORLD: u32 = 1;
pub const OTHER: u32 = 2;
pub const CHILD: u32 = 3;
/// A room, and one that behaves like the outside and has the second climate.
pub const ROOM: u32 = 0x70;
pub const YARD: u32 = 0x71;
/// A lamp in the last cell of the first worldspace, and one in the room.
pub const LAMP: u32 = 0x90;
pub const CANDLE: u32 = 0x91;
/// What a lamp and a candle are.
const THING: u32 = 0x92;
/// The bodies of two players.
pub const ANN: u32 = 0x800;
pub const BOB: u32 = 0x801;

/// The plugin of the places above.
pub fn places() -> PluginFile {
    let global = |local: u32, number: f32| {
        RecordSpec::new(b"GLOB", local)
            .sub(b"FNAM", b"f")
            .sub(b"FLTV", &number.to_le_bytes())
    };
    let regions = |record: RecordSpec, regions: &[u32]| {
        let all = regions.iter().flat_map(|region| region.to_le_bytes());
        record.sub(b"XCLR", &all.collect::<Vec<_>>())
    };
    let outside = |local: u32, place: [i32; 2]| cell(local, Some(place));
    let bare = |cell: RecordSpec| CellSpec::new(cell, Vec::new());
    let world = |local: u32, climate: u32, cells: Vec<CellSpec>| {
        let record = RecordSpec::new(b"WRLD", local).sub(b"CNAM", &climate.to_le_bytes());
        let stand_in = CellSpec::new(RecordSpec::new(b"CELL", local + 0x100), Vec::new());
        (record, stand_in, cells)
    };
    let first = vec![
        bare(outside(0x60, [0, 0])),
        bare(regions(outside(0x61, [1, 0]), &[EAST, NORTH])),
        CellSpec::new(
            regions(outside(0x62, [2, 0]), &[NORTH]),
            vec![placed(LAMP, THING, [9000.0, 0.0, 0.0])],
        ),
    ];
    let (record, stand_in, cells) = world(CHILD, COLD, Vec::new());
    let child = record.sub(b"WNAM", &WORLD.to_le_bytes());
    let child = (child.sub(b"PNAM", &0x10_u16.to_le_bytes()), stand_in, cells);
    let yard = RecordSpec::new(b"CELL", YARD)
        .sub(b"DATA", &[0x81])
        .sub(b"XCCM", &COLD.to_le_bytes());
    let candle = placed(CANDLE, THING, [0.0; 3]);
    let rooms = vec![CellSpec::new(cell(ROOM, None), vec![candle]), bare(yard)];
    let sun = [36, 48, 108, 120, 0, 3];
    let records = [
        weather(FINE, 6, 1),
        weather(RAIN, 4, 4),
        weather(SNOW, 6, 8),
        weather(DUST, 6, 2),
        global(NIGHT, 0.0),
        object(THING),
        object(ANN),
        object(BOB),
        climate(MILD, &[(FINE, 30, 0), (RAIN, 10, NIGHT)], sun),
        climate(
            COLD,
            &[(SNOW, 10, 0), (DUST, 10, 0)],
            [30, 40, 90, 100, 255, 0],
        ),
        climate(TORN, &[(0xABD, 10, 0), (FINE, 10, 0xABE)], sun),
        region(NORTH, 10, false, &[(RAIN, 1, 0)]),
        region(EAST, 20, false, &[(DUST, 1, 0)]),
    ];
    let mut file = PluginFile::new();
    for record in records {
        file = file.group(GroupSpec::top(&record.sig).record(record));
    }
    file = file.group(inner_cells(rooms));
    for (record, stand_in, cells) in [
        world(WORLD, MILD, first),
        world(OTHER, COLD, vec![bare(outside(0x68, [0, 0]))]),
        child,
    ] {
        file = file.group(worldspace(record, stand_in, cells));
    }
    file
}

/// What can happen in a game of the tests.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Weather(WeatherEvent),
    Other,
}

impl From<WeatherEvent> for Event {
    fn from(event: WeatherEvent) -> Self {
        Self::Weather(event)
    }
}

impl From<TimeEvent> for Event {
    fn from(_: TimeEvent) -> Self {
        Self::Other
    }
}

type Does = dyn Fn(&mut Change<'_, Event>) + Send + Sync;

/// Something that a test does before the systems of a tick run.
#[derive(Clone)]
pub struct Do(Arc<Does>);

impl Guarded for Do {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The seed of a game of the tests.
pub struct Seed(pub u64);

impl Around<Event> for Seed {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn seed(&self, _: &Change<'_, Event>) -> u64 {
        self.0
    }
}

/// A game with weather, a clock that stands still, and players whom the test puts somewhere.
pub struct Game {
    pub sim: SimLoop<Do, Event>,
    /// What had no place when the game was loaded.
    pub asleep: WeatherSection,
    plugins: Plugins,
    seed: u64,
    sent: u64,
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    nvsim_time::stores::register(&mut start);
    nvsim_world::stores::register(&mut start);
    nvsim_script::stores::register(&mut start);
    crate::stores::register(&mut start);
    start.finish().unwrap()
}

impl Game {
    /// The game of the places above.
    pub fn new(seed: u64) -> Self {
        Self::of(Plugins::from_files(&[("Base.esm", places())]), seed)
    }

    pub fn of(plugins: Plugins, seed: u64) -> Self {
        let (table, problems) = table(&plugins);
        assert_eq!(problems, []);
        let stores = stores(&Arc::new(table));
        let system: Box<dyn SimSystem<Event>> = Box::new(Weathers::new(Seed(seed), stores.forms()));
        let apply = |command: &Do, change: &mut Change<'_, Event>| {
            (command.0)(change);
            Ok(None)
        };
        let gate = Grants::new().with_everything(CommandSource::Lab);
        let schedule = Schedule::new([system]).unwrap();
        let world = SimWorld::new(stores, schedule, apply, gate, 4).unwrap();
        Self {
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            asleep: WeatherSection::default(),
            plugins,
            seed,
            sent: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    /// A save with the section of this domain.
    pub fn save(&self) -> SaveFile {
        let (stores, keys) = (self.sim.world().stores(), self.keys());
        let mut save = SaveFile::new(SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: self.plugins.order().iter().cloned().collect(),
            tick: self.sim.world().tick().0,
        });
        let section = WeatherSection::of(stores, &keys, self.asleep.clone()).unwrap();
        save.put::<WeatherSection>(&section, &keys).unwrap();
        save
    }

    /// The game that goes on from a save of this one with these plugins. The players and the clock are of other domains,
    /// so they are where they were.
    pub fn again(&self, plugins: Plugins) -> Self {
        let save = SaveFile::read(&self.save().to_bytes().unwrap()).unwrap();
        let mut again = Self::of(plugins, self.seed);
        let mut stores = stores(&Arc::new(table(&again.plugins).0));
        let (old, start) = (self.sim.world().stores(), &Start::ORIGIN);
        for (player, place) in old.get(CENTRES).iter() {
            let mut centres = stores.get_mut(CENTRES).at(Tick(0), start);
            centres.insert(player, *place);
        }
        for (home, clock) in old.get(CLOCK).iter() {
            let mut clocks = stores.get_mut(CLOCK).at(Tick(0), start);
            clocks.insert(home, *clock);
        }
        let keys = SessionKeys::new(again.plugins.order());
        let section = save.get::<WeatherSection>(&keys).unwrap().unwrap();
        again.asleep = section.restore(&mut stores, &keys);
        again.sim.load(self.sim.core(), stores);
        again.sent = self.sent;
        again
    }

    /// Does this and makes one tick. Gives what was said in it.
    pub fn after(
        &mut self,
        what: impl Fn(&mut Change<'_, Event>) + Send + Sync + 'static,
    ) -> Vec<WeatherEvent> {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command: Do(Arc::new(what)),
        };
        self.sim.queue(envelope).unwrap();
        self.run(1)
    }

    /// Makes ticks, and gives what was said in them.
    pub fn run(&mut self, ticks: u32) -> Vec<WeatherEvent> {
        let (mut said, mut next) = (Vec::new(), self.sim.world().events().end());
        self.sim.run(ticks, |step| {
            let events = step.world.events();
            for record in events.since(next).unwrap() {
                if let Event::Weather(event) = &record.event {
                    said.push(event.clone());
                }
            }
            next = events.end();
        });
        said
    }

    /// Puts a player into this cell of a worldspace, and makes one tick.
    pub fn stand(&mut self, player: u32, world: u32, x: i32) -> Vec<WeatherEvent> {
        self.put(player, CellPlace::Grid(of(world), [x, 0]))
    }

    /// Puts a player somewhere, and makes one tick.
    pub fn put(&mut self, player: u32, place: CellPlace) -> Vec<WeatherEvent> {
        self.after(move |change| {
            change.write(CENTRES).insert(of(player), place);
        })
    }

    /// Lets hours of the game pass, in one tick.
    pub fn pass(&mut self, hours: f32) -> Vec<WeatherEvent> {
        self.after(move |change| pass(change, hours).unwrap())
    }

    /// What is on where a player is.
    pub fn shown(&self, player: u32) -> Shown {
        *self
            .sim
            .world()
            .stores()
            .get(SHOWN)
            .get(of(player))
            .unwrap()
    }

    /// The weather that is on or comes where a player is.
    pub fn on(&self, player: u32) -> FormId {
        self.shown(player).on.unwrap()
    }

    pub fn hash(&self) -> nvbase_digest::Sha256 {
        self.sim.world().hash(Precision::Exact)
    }
}

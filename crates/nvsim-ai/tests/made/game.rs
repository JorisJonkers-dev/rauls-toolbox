// SPDX-License-Identifier: GPL-3.0-only

//! A small game with this domain, the clock, the wishes of everybody, and the bodies of `nvsim-physics`: what whoever joins
//! the domains does, for rooms without a grid.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_actors::stores::wishes::{Asked, WISHES};
use nvsim_actors::{Look, Wish};
use nvsim_ai::stores::routes::ROUTES;
use nvsim_ai::stores::seats::SEATS;
use nvsim_ai::stores::tasks::{TASKS, forget};
use nvsim_ai::{
    AiEvent, AiSection, Around, Decide, Doing, Grounds, Mark, Person, Route, Seat, SeatsSection,
    Spot,
};
use nvsim_conditions::{Condition, Doubt, Operand, Unanswered};
use nvsim_core::{
    Access, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection, FormTable, Forms,
    Grants, Guarded, HashState, Level, Permission, Precision, Refusal, SaveCommand, Schedule,
    SimLoop, SimSystem, SimWorld, Start, StateHash, StoreKey, Stores, SystemId, TickClock,
};
use nvsim_physics::{CellKey, Contents, Move, Moving, PhysicsEvent, PhysicsSection, Rules, Thing};
use nvsim_save::{SaveError, SaveFile, SaveHeader, SectionReader, SectionWriter, SessionKeys};
use nvsim_testkit::{Plugins, id, placed};
use nvsim_time::stores::clock::set_hour;
use nvsim_time::{Advance, TimeEvent, TimeSection};
use nvsim_world::Space;
use nvsim_world::forms::reference::ReferenceForm;

use super::cells::{Cell, plugins, table};
use super::people::{linked, waits};
use super::{Drawn, teleport};

/// A body in the world. `nvsim-world` cannot put a reference into another space yet, so the tests keep it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub base: FormId,
    pub spot: Spot,
    pub home: Spot,
}

impl HashState for Body {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.base);
        hash.put(&self.spot);
        hash.put(&self.home);
        hash.put(&self.spot.at[..]);
    }
}

/// Everybody.
pub const BODIES: StoreKey<Body> = StoreKey::new("test.bodies");
/// The rooms that nobody attends, and the world itself, as [`FormId::MAX`], when it rests.
const QUIET: StoreKey<bool> = StoreKey::new("test.quiet");

/// What can be told to this game.
#[derive(Debug, Clone)]
pub enum Order {
    /// The clock stands at this hour, today or tomorrow.
    Hour(f32),
    /// Nobody attends this room any more, or somebody does again. Without a room it is about everything.
    Quiet(Option<u32>, bool),
    /// Somebody is somewhere else.
    Put(u32, Spot),
    /// Somebody's way is lost, as after a repair that brought only half of the state.
    Lose(u32),
    /// Somebody leaves the world.
    Forget(u32),
}

const TELL: Permission = Permission::new("test.tell", Level::Write);

impl Guarded for Order {
    fn permission(&self) -> Permission {
        TELL
    }
}

/// No test saves while an order waits.
impl SaveCommand for Order {
    fn write(&self, _: &SessionKeys<'_>, _: &mut SectionWriter) -> Result<(), SaveError> {
        unreachable!("{self:?} waits")
    }

    fn read(_: u32, input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        Err(input.wrong("an order"))
    }
}

/// An event of one of the domains.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Ai(AiEvent),
    Time(TimeEvent),
    Physics(PhysicsEvent),
}

impl From<AiEvent> for Event {
    fn from(event: AiEvent) -> Self {
        Self::Ai(event)
    }
}
impl From<TimeEvent> for Event {
    fn from(event: TimeEvent) -> Self {
        Self::Time(event)
    }
}
impl From<PhysicsEvent> for Event {
    fn from(event: PhysicsEvent) -> Self {
        Self::Physics(event)
    }
}

/// What never changes: the boxes of every room, the doors that hold, and the furniture.
#[derive(Debug, Clone, Default)]
pub struct Fixed {
    pub things: BTreeMap<u32, Vec<Thing>>,
    pub shut: BTreeSet<u32>,
    /// The references that are switched off, by their numbers in the plugin.
    pub off: BTreeSet<u32>,
    pub chairs: Vec<Chair>,
    /// How far an animation goes to the east and to the north, and by how much it turns, by its file.
    pub ways: BTreeMap<String, ([f32; 2], u16)>,
}

/// A piece of furniture in the hall.
#[derive(Debug, Clone, Default)]
pub struct Chair {
    /// The reference and its record.
    pub id: u32,
    pub base: u32,
    /// The marker behind it in a patrol, and for how many seconds one waits here.
    pub patrol: Option<(u32, f32)>,
    /// Where it stands.
    pub at: [f32; 2],
    /// The marks of its model: the kind, where in the hall, and which way one looks there.
    pub marks: Vec<(u8, [f32; 2], u16)>,
}

/// The function that a condition of the tests asks holds for the numbers below 100, and nobody knows the others but those
/// about furniture.
fn holds(seat: Option<&Seat>, conditions: &[Condition]) -> Result<bool, Doubt> {
    for (place, condition) in (1..).zip(conditions) {
        let function = condition.function;
        let why = Unanswered::UnknownFunction;
        let act = |lies| seat.filter(|seat| seat.lies == lies);
        let act = |lies| act(lies).map_or(0, |seat| seat.act.number());
        let number = match function {
            SLEEPING => Some(act(true)),
            SITTING => Some(act(false)),
            KIND_OF_MARK => Some(seat.map_or(0, |seat| seat.kind)),
            _ => None,
        };
        if let Some(number) = number {
            let Operand::Number(wanted) = condition.value else {
                unreachable!("no test has a global");
            };
            if condition.comparison.holds(number.into(), wanted) {
                continue;
            }
            return Ok(false);
        }
        match function {
            0..50 => {}
            50..100 => return Ok(false),
            _ => {
                return Err(Doubt {
                    place,
                    function,
                    why,
                });
            }
        }
    }
    Ok(true)
}

/// `GetSleeping`, `GetSitting` and `GetFurnitureMarkerID`.
pub const SLEEPING: u16 = 49;
/// See [`SLEEPING`].
pub const SITTING: u16 = 159;
/// See [`SLEEPING`].
pub const KIND_OF_MARK: u16 = 160;

#[derive(Debug, Clone)]
struct Answers(Arc<Fixed>);

fn is_quiet<E>(change: &Change<'_, E>, id: FormId) -> bool {
    change.read(QUIET).get(id).is_some_and(|quiet| *quiet)
}

const fn room_of(space: Space) -> FormId {
    match space {
        Space::Inside(id) | Space::World(id) => id,
    }
}

impl Around<Event> for Answers {
    fn access(&self, access: Access) -> Access {
        access.writes(BODIES).reads(QUIET)
    }

    fn people(&self, change: &Change<'_, Event>) -> Option<Vec<Person>> {
        let there = change.read(BODIES).iter();
        let there = there.filter(|(_, body)| !is_quiet(change, room_of(body.spot.space)));
        let person = |(id, body): (_, &Body)| Person {
            id,
            base: body.base,
            spot: body.spot,
            home: body.home,
            look: 0,
        };
        (!is_quiet(change, FormId::MAX)).then(|| there.map(person).collect())
    }

    fn spot(&self, change: &Change<'_, Event>, reference: FormId) -> Option<Spot> {
        if let Some(body) = change.read(BODIES).get(reference) {
            return Some(body.spot);
        }
        let form = change.forms().get::<ReferenceForm>(reference)?;
        let (space, at) = (form.space?, form.position.xyz());
        Some(Spot { space, at })
    }

    fn is_on(&self, _: &Change<'_, Event>, reference: FormId) -> bool {
        !self.0.off.iter().any(|off| id(0, *off) == reference)
    }

    fn holds(
        &self,
        change: &Change<'_, Event>,
        person: FormId,
        conditions: &[Condition],
    ) -> Result<bool, Doubt> {
        holds(change.read(SEATS).get(person), conditions)
    }

    fn through(
        &self,
        change: &mut Change<'_, Event>,
        person: FormId,
        door: FormId,
        to: Spot,
    ) -> bool {
        if self.0.shut.iter().any(|shut| id(0, *shut) == door) {
            return false;
        }
        if let Some(body) = change.write(BODIES).get_mut(person) {
            body.spot = to;
        }
        true
    }

    fn marks(&self, _: &Change<'_, Event>, furniture: FormId) -> Vec<Mark> {
        let mut chairs = self.0.chairs.iter();
        let chair = chairs.find(|chair| id(0, chair.id) == furniture);
        let marks = chair.iter().flat_map(|chair| &chair.marks);
        let mark = |&(kind, [x, y], look): &(u8, [f32; 2], u16)| Mark {
            kind,
            spot: place(HALL, x, y),
            look,
        };
        marks.map(mark).collect()
    }

    fn after(&self, mark: &Mark, comes: &str, _: &str) -> Option<(Spot, u16)> {
        let ([east, north], turn) = *self.0.ways.get(comes)?;
        let [x, y, z] = mark.spot.at;
        let at = [x + east, y + north, z];
        Some((Spot { at, ..mark.spot }, mark.look.wrapping_add(turn)))
    }

    fn put(&self, change: &mut Change<'_, Event>, person: FormId, to: Spot, _: u16) -> bool {
        let mut bodies = change.write(BODIES);
        let body = bodies.get_mut(person);
        body.map(|body| body.spot = to).is_some()
    }
}

impl nvsim_physics::Around<Event> for Answers {
    /// It writes where everybody is, and so does the system of this domain, so one of them has to come first.
    fn access(&self, access: Access) -> Access {
        let access = access.writes(BODIES).reads(WISHES).reads(QUIET);
        let access = access.reads(SEATS);
        access.after(Decide::<Self>::ID)
    }

    fn bodies(&self, change: &Change<'_, Event>) -> Option<Vec<Moving>> {
        let moving = |(id, body): (_, &Body)| {
            let asked = change.read(WISHES).get(id).copied().unwrap_or_default();
            let wish = asked.in_tick(change.tick());
            Moving {
                id,
                space: room_of(body.spot.space),
                room: true,
                at: body.spot.at,
                wish: nvsim_physics::Wish {
                    walk: wish.over_ground(),
                    jump: wish.jump,
                },
            }
        };
        // Nothing holds whoever sits.
        let is_up = |(id, _): &(FormId, _)| change.read(SEATS).get(*id).is_none();
        let bodies = change.read(BODIES).iter().filter(is_up).map(moving);
        (!is_quiet(change, FormId::MAX)).then(|| bodies.collect())
    }

    fn contents(&self, _: &Change<'_, Event>, cell: CellKey) -> Contents {
        let mut things = self.0.things.iter();
        let here = things.find(|(room, _)| id(0, **room) == cell.space);
        let here = here.map(|(_, things)| things.as_slice());
        let floor = block(1, [-900.0, -900.0, -20.0], [4000.0, 4000.0, 0.0]);
        let things = here.unwrap_or_default().iter().cloned().chain([floor]);
        Contents {
            land: None,
            things: things.collect(),
        }
    }

    fn moved(&self, change: &mut Change<'_, Event>, body: FormId, to: [f32; 3]) {
        if let Some(body) = change.write(BODIES).get_mut(body) {
            body.spot.at = to;
        }
    }
}

/// A box between two corners.
pub fn block(number: u32, low: [f32; 3], high: [f32; 3]) -> Thing {
    let (at, turn) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
    Thing {
        id: id(0, number),
        at,
        turn,
        size: 1.0,
        low,
        high,
        shapes: None,
    }
}

/// The system of this domain, with a watch: the bench reads how long each of its ticks took.
struct Timed(Decide<Answers>, Times);

type Times = Arc<Mutex<Vec<Duration>>>;

impl SimSystem<Event> for Timed {
    fn id(&self) -> SystemId {
        self.0.id()
    }

    fn access(&self) -> Access {
        self.0.access()
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let start = Instant::now();
        self.0.run(change);
        self.1.lock().unwrap().push(start.elapsed());
    }
}

/// The game.
pub struct Game {
    /// How long this domain took in every tick.
    pub times: Times,
    plugins: Arc<Plugins>,
    table: Arc<FormTable>,
    fixed: Fixed,
    pub sim: SimLoop<Order, Event>,
    sent: u64,
}

impl Game {
    /// A game with these cells and records, and these people: the reference, the record of the person, and where he is.
    pub fn new(
        cells: Vec<Cell>,
        others: &[RecordSpec],
        people: &[(u32, u32, Spot)],
        fixed: Fixed,
    ) -> Self {
        let plugins = Arc::new(plugins(cells, others));
        let table = Arc::new(table(&plugins, nvsim_ai::forms::register));
        let people = people.iter().map(|&(person, base, spot)| {
            let (base, home) = (id(0, base), spot);
            (id(0, person), Body { base, spot, home })
        });
        let stores = stores(&table, people.collect());
        Self::with(plugins, table, fixed, stores)
    }

    fn with(plugins: Arc<Plugins>, table: Arc<FormTable>, fixed: Fixed, stores: Stores) -> Self {
        let answers = Answers(Arc::new(fixed.clone()));
        let forms = Forms::new(&table);
        let grounds = Arc::new(Grounds::of(forms));
        let times = Times::default();
        let decide = Decide::new(answers.clone(), grounds, forms);
        let decide = Timed(decide, Arc::clone(&times));
        let mover = Move::new(answers, Rules::default(), Arc::default());
        let systems: Vec<Box<dyn SimSystem<Event>>> =
            vec![Box::new(mover), Box::new(decide), Box::new(Advance)];
        let apply = |order: &Order, change: &mut Change<'_, Event>| {
            match *order {
                Order::Hour(hour) => set_hour(change, hour)?,
                Order::Quiet(room, quiet) => {
                    let room = room.map_or(FormId::MAX, |room| id(0, room));
                    change.write(QUIET).insert(room, quiet);
                }
                Order::Put(person, spot) => {
                    let mut bodies = change.write(BODIES);
                    bodies.get_mut(id(0, person)).unwrap().spot = spot;
                }
                Order::Lose(person) => {
                    change.write(ROUTES).remove(id(0, person));
                }
                Order::Forget(person) => {
                    change.write(BODIES).remove(id(0, person));
                    forget(change, id(0, person));
                }
            }
            Ok::<_, Refusal>(None)
        };
        let gate = Grants::new().with(CommandSource::Lab, TELL);
        let sim = SimWorld::new(stores, Schedule::new(systems).unwrap(), apply, gate, 64).unwrap();
        let sim = SimLoop::new(sim, TickClock::default(), Vec::new());
        Self {
            times,
            plugins,
            table,
            fixed,
            sim,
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

    /// Makes a tick, and gives what this domain said in it.
    pub fn tick(&mut self) -> Vec<AiEvent> {
        let next = self.sim.world().events().end();
        self.sim.run(1, |_| ());
        let events = self.sim.world().events().since(next).unwrap();
        let ours = events.filter_map(|record| match &record.event {
            Event::Ai(event) => Some(event.clone()),
            _ => None,
        });
        ours.collect()
    }

    pub fn now(&self) -> u64 {
        self.sim.world().tick().0
    }

    pub fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    pub fn at(&self, person: u32) -> Spot {
        self.stores().get(BODIES).get(id(0, person)).unwrap().spot
    }

    pub fn doing(&self, person: u32) -> Option<Doing> {
        self.stores().get(TASKS).get(id(0, person)).copied()
    }

    pub fn route(&self, person: u32) -> Option<&Route> {
        self.stores().get(ROUTES).get(id(0, person))
    }

    pub fn seat(&self, person: u32) -> Option<Seat> {
        self.stores().get(SEATS).get(id(0, person)).copied()
    }

    /// What somebody wants in the tick that was made last.
    pub fn wish(&self, person: u32) -> Wish {
        let asked = self.stores().get(WISHES).get(id(0, person));
        let asked: Option<&Asked> = asked;
        asked.map_or_else(
            || Wish::stand(Look::default()),
            |asked| asked.in_tick(self.sim.world().tick()),
        )
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    pub fn table(&self) -> &Arc<FormTable> {
        &self.table
    }

    /// The bytes of a save. Where the bodies are is not in it, because no domain of this game owns that.
    pub fn save(&self) -> Vec<u8> {
        let keys = self.keys();
        let mut save = SaveFile::new(SaveHeader::new(
            self.plugins.order().iter().cloned().collect(),
            self.now(),
        ));
        save.put::<CoreSection<Order>>(&self.sim.core(), &keys)
            .unwrap();
        self.put::<TimeSection>(&mut save);
        self.put::<PhysicsSection>(&mut save);
        self.put::<AiSection>(&mut save);
        self.put::<SeatsSection>(&mut save);
        save.to_bytes().unwrap()
    }

    fn put<S: DomainSection + Default>(&self, save: &mut SaveFile) {
        let keys = self.keys();
        let section = S::of(self.stores(), &keys, S::default()).unwrap();
        save.put::<S>(&section, &keys).unwrap();
    }

    /// Another game that goes on from a save of this one.
    pub fn saved_and_loaded(&self) -> Self {
        let mut save = SaveFile::read(&self.save()).unwrap();
        let keys = self.keys();
        let core = save.get::<CoreSection<Order>>(&keys).unwrap().unwrap();
        let bodies = self.stores().get(BODIES).iter();
        let mut stores = stores(&self.table, bodies.map(|(id, body)| (id, *body)).collect());
        for (id, quiet) in self.stores().get(QUIET).iter() {
            let mut store = stores
                .get_mut(QUIET)
                .at(self.sim.world().tick(), &Start::ORIGIN);
            store.insert(id, *quiet);
        }
        take::<TimeSection>(&mut save, &mut stores, keys);
        take::<PhysicsSection>(&mut save, &mut stores, keys);
        take::<AiSection>(&mut save, &mut stores, keys);
        take::<SeatsSection>(&mut save, &mut stores, keys);
        let (plugins, table) = (Arc::clone(&self.plugins), Arc::clone(&self.table));
        let first = self::stores(&table, Vec::new());
        let mut game = Self::with(plugins, table, self.fixed.clone(), first);
        game.sim.load(core, stores);
        game.sent = self.sent;
        game
    }
}

fn take<S: DomainSection>(save: &mut SaveFile, stores: &mut Stores, keys: SessionKeys<'_>) {
    let section = save.get::<S>(&keys).unwrap().unwrap();
    // Nothing sleeps: the plugins are the same.
    let _ = section.restore(stores, &keys);
}

fn stores(table: &Arc<FormTable>, people: Vec<(FormId, Body)>) -> Stores {
    let mut start = Start::new(table);
    nvsim_actors::stores::register(&mut start);
    nvsim_ai::stores::register(&mut start);
    nvsim_physics::stores::register(&mut start);
    nvsim_time::stores::register(&mut start);
    start.store(BODIES, people);
    start.store(QUIET, []);
    start.finish().unwrap()
}

/// The side of a square of the ground.
pub const SIDE: f32 = 128.0;
/// The rooms of [`town`]: a hall with a pillar in its middle, a room behind a door, and a room without one.
pub const HALL: u32 = 0x10;
/// See [`HALL`].
pub const ROOM: u32 = 0x11;
/// See [`HALL`].
pub const CELLAR: u32 = 0x12;
/// The pillar of the hall: from where to where it reaches along X and along Y.
pub const PILLAR: [f32; 2] = [3.0 * SIDE, 5.0 * SIDE];
/// The door of the hall.
pub const DOOR: u32 = 0x30;
/// The markers in the four corners of the hall, one after the other. The second has an idle time of a second.
pub const RING: [u32; 4] = [0x40, 0x41, 0x42, 0x43];
/// A marker behind the pillar for whoever comes from the west, one in the middle of the room, and one in the cellar.
pub const BEHIND: u32 = 0x50;
/// See [`BEHIND`].
pub const INSIDE: u32 = 0x51;
/// See [`BEHIND`].
pub const BELOW: u32 = 0x52;

/// A place in one of the rooms.
pub fn place(room: u32, x: f32, y: f32) -> Spot {
    let space = Space::Inside(id(0, room));
    let at = [x, y, 0.0];
    Spot { space, at }
}

/// The hall with its pillar, the room and the cellar, with these people, tasks and other records.
pub fn town(people: &[(u32, u32, Spot)], records: &[RecordSpec], mut fixed: Fixed) -> Game {
    let hall = [
        "........", "........", "........", "...##...", "...##...", "........", "........",
        "........",
    ];
    let mut hall = Drawn::squares(&hall, SIDE, [0.0; 3]);
    let square = ["....", "....", "....", "...."];
    let mut room = Drawn::squares(&square, SIDE, [0.0; 3]);
    let cellar = Drawn::squares(&square, SIDE, [0.0; 3]);
    hall.doors = vec![(DOOR, hall.at(7, 0)[0])];
    room.doors = vec![(DOOR + 1, room.at(0, 0)[0])];
    let marker = |id, x, y| placed(id, 0x07, [x, y, 0.0]);
    let door = |own, other, at: [f32; 2], to: [f32; 2]| {
        teleport(marker(own, at[0], at[1]), other, [to[0], to[1], 0.0], 0.0)
    };
    let [a, b, c, d] = RING;
    let far = 7.5 * SIDE;
    let mut in_the_hall = vec![
        hall.record(0x100, HALL),
        door(DOOR, DOOR + 1, [1000.0, 40.0], [80.0, 80.0]),
        linked(marker(a, 64.0, 64.0), b),
        linked(waits(marker(b, far, 64.0), 1.0), c),
        linked(marker(c, far, far), d),
        linked(marker(d, 64.0, far), a),
        marker(BEHIND, 900.0, 512.0),
    ];
    let chairs = fixed.chairs.iter();
    in_the_hall.extend(chairs.map(|chair| {
        let [east, north] = chair.at;
        let made = placed(chair.id, chair.base, [east, north, 0.0]);
        match chair.patrol {
            Some((next, seconds)) => linked(waits(made, seconds), next),
            None => made,
        }
    }));
    let in_the_room = vec![
        room.record(0x101, ROOM),
        door(DOOR + 1, DOOR, [20.0, 40.0], [940.0, 80.0]),
        marker(INSIDE, 300.0, 400.0),
    ];
    let below = vec![cellar.record(0x102, CELLAR), marker(BELOW, 256.0, 256.0)];
    let cells = vec![
        (HALL, None, in_the_hall),
        (ROOM, None, in_the_room),
        (CELLAR, None, below),
    ];
    let [low, high] = PILLAR;
    let pillar = block(2, [low, low, 0.0], [high, high, 300.0]);
    fixed.things.entry(HALL).or_default().push(pillar);
    Game::new(cells, records, people, fixed)
}
